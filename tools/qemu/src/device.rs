//! The NSM as a vhost-user device, which QEMU gives the enclave as a virtio device with the NSM's
//! device ID. The device has one queue, where the enclave's NSM driver puts each request and the
//! buffer for its response.
use crate::nsm::{MAX_REQUEST, Nsm};
use std::{
    io,
    path::Path,
    sync::{Arc, RwLock},
};
use vhost::vhost_user::message::{VhostUserProtocolFeatures, VhostUserVirtioFeatures};
use vhost_user_backend::{VhostUserBackendMut, VhostUserDaemon, VringRwLock, VringT};
use virtio_bindings::bindings::{
    virtio_config::{VIRTIO_F_NOTIFY_ON_EMPTY, VIRTIO_F_VERSION_1},
    virtio_ring::{VIRTIO_RING_F_EVENT_IDX, VIRTIO_RING_F_INDIRECT_DESC},
};
use virtio_queue::{DescriptorChain, QueueOwnedT};
use vm_memory::{
    Bytes, GuestAddressSpace, GuestMemoryAtomic, GuestMemoryLoadGuard, GuestMemoryMmap,
};
use vmm_sys_util::{
    epoll::EventSet,
    event::{EventConsumer, EventFlag, EventNotifier, new_event_consumer_and_notifier},
};

/// The NSM's virtio device ID, by which the enclave's kernel finds its NSM driver.
pub const VIRTIO_ID: u16 = 33;
const QUEUE_SIZE: usize = 1024;

type Memory = GuestMemoryLoadGuard<GuestMemoryMmap>;
type Chain = DescriptorChain<Memory>;

struct Device {
    nsm: Nsm,
    event_idx: bool,
    exit: (EventConsumer, EventNotifier),
    memory: Option<Memory>,
    /// A request whose chain has no buffer for the response: the head of its chain, and its
    /// bytes. The queue's next chain is that buffer.
    pending: Option<(u16, Vec<u8>)>,
}

/// Serve the NSM to the one virtual machine that connects to `socket`, until it disconnects.
/// # Errors
/// The socket cannot be made, or the connection fails.
pub fn serve(socket: &Path, nsm: Nsm) -> Result<(), String> {
    let exit = new_event_consumer_and_notifier(EventFlag::NONBLOCK)
        .map_err(|error| format!("an event descriptor: {error:?}"))?;
    let device = Arc::new(RwLock::new(Device {
        nsm,
        event_idx: false,
        exit,
        memory: None,
        pending: None,
    }));
    let mut daemon = VhostUserDaemon::new(
        "zkvm-tee-qemu-nsm".to_owned(),
        device,
        GuestMemoryAtomic::new(GuestMemoryMmap::new()),
    )
    .map_err(|error| format!("the vhost-user daemon: {error:?}"))?;
    daemon
        .serve(socket)
        .map_err(|error| format!("{}: {error:?}", socket.display()))
}

fn failed(what: &str, error: &dyn std::fmt::Debug) -> io::Error {
    io::Error::other(format!("{what}: {error:?}"))
}

fn used(vring: &VringRwLock, head: u16, length: usize) -> io::Result<()> {
    let length = u32::try_from(length).map_err(io::Error::other)?;
    vring
        .add_used(head, length)
        .map_err(|error| failed("the used ring", &error))
}

impl Device {
    /// Answer every request that waits in the queue, then tell the enclave.
    fn process(&mut self, vring: &VringRwLock) -> io::Result<()> {
        let memory = self
            .memory
            .clone()
            .ok_or_else(|| io::Error::other("no guest memory yet"))?;
        let chains: Vec<Chain> = vring
            .get_mut()
            .get_queue_mut()
            .iter(memory)
            .map_err(|error| failed("the queue", &error))?
            .collect();
        if chains.is_empty() {
            return Ok(());
        }
        for chain in chains {
            self.take(&chain, vring)?;
        }
        vring
            .signal_used_queue()
            .map_err(|error| failed("the notification", &error))
    }

    /// One chain of the queue. The NSM driver of the enclave's kernel gives a request and the
    /// buffer for its response as two chains, and takes them back in that order; a driver may
    /// also give both in one chain.
    fn take(&mut self, chain: &Chain, vring: &VringRwLock) -> io::Result<()> {
        let head = chain.head_index();
        let (mut request, mut buffers) = (Vec::new(), Vec::new());
        for descriptor in chain.clone() {
            let length = usize::try_from(descriptor.len()).map_err(io::Error::other)?;
            if descriptor.is_write_only() {
                buffers.push((descriptor.addr(), length));
            } else {
                // One byte more than the NSM takes shows that the request is too large.
                let start = request.len();
                let taken = length.min(MAX_REQUEST + 1 - start);
                request.resize(start + taken, 0);
                chain
                    .memory()
                    .read_slice(&mut request[start..], descriptor.addr())
                    .map_err(|error| failed("the request", &error))?;
            }
        }
        let (request_head, request) = if buffers.is_empty() {
            if let Some((stale, _)) = self.pending.replace((head, request)) {
                used(vring, stale, 0)?;
            }
            return Ok(());
        } else if request.is_empty() {
            match self.pending.take() {
                Some((request_head, request)) => (Some(request_head), request),
                None => return used(vring, head, 0),
            }
        } else {
            (None, request)
        };
        let capacity = buffers.iter().map(|(_, length)| length).sum();
        let response = self.nsm.answer(&request, capacity);
        let mut rest = response.as_slice();
        for (address, length) in buffers {
            let (part, after) = rest.split_at(rest.len().min(length));
            chain
                .memory()
                .write_slice(part, address)
                .map_err(|error| failed("the response", &error))?;
            rest = after;
        }
        if let Some(request_head) = request_head {
            used(vring, request_head, 0)?;
        }
        used(vring, head, response.len())
    }
}

impl VhostUserBackendMut for Device {
    type Vring = VringRwLock;
    type Bitmap = ();

    fn num_queues(&self) -> usize {
        1
    }

    fn max_queue_size(&self) -> usize {
        QUEUE_SIZE
    }

    fn features(&self) -> u64 {
        (1 << VIRTIO_F_VERSION_1)
            | (1 << VIRTIO_F_NOTIFY_ON_EMPTY)
            | (1 << VIRTIO_RING_F_INDIRECT_DESC)
            | (1 << VIRTIO_RING_F_EVENT_IDX)
            | VhostUserVirtioFeatures::PROTOCOL_FEATURES.bits()
    }

    fn protocol_features(&self) -> VhostUserProtocolFeatures {
        VhostUserProtocolFeatures::MQ
    }

    fn set_event_idx(&mut self, enabled: bool) {
        self.event_idx = enabled;
    }

    fn update_memory(&mut self, memory: GuestMemoryAtomic<GuestMemoryMmap>) -> io::Result<()> {
        self.memory = Some(memory.memory());
        Ok(())
    }

    fn handle_event(
        &mut self,
        device_event: u16,
        events: EventSet,
        vrings: &[VringRwLock],
        _thread: usize,
    ) -> io::Result<()> {
        let [vring] = vrings else {
            return Err(io::Error::other("not the NSM's one queue"));
        };
        if device_event != 0 || events != EventSet::IN {
            return Err(io::Error::other("not an event of the NSM's queue"));
        }
        if !self.event_idx {
            return self.process(vring);
        }
        // The queue reads the available index once, so with event indices the device looks
        // again until it has enabled notifications and found nothing new.
        loop {
            vring
                .disable_notification()
                .map_err(|error| failed("the queue", &error))?;
            self.process(vring)?;
            if !vring
                .enable_notification()
                .map_err(|error| failed("the queue", &error))?
            {
                return Ok(());
            }
        }
    }

    fn exit_event(&self, _thread: usize) -> Option<(EventConsumer, EventNotifier)> {
        Some((self.exit.0.try_clone().ok()?, self.exit.1.try_clone().ok()?))
    }
}
