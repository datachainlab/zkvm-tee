//! The NSM inside a Nitro enclave: evidence, measurement, trusted time and the RNG check.
use crate::document;
use aws_nitro_enclaves_nsm_api::{
    api::{Request, Response},
    driver,
};
use serde_bytes::ByteBuf;
use std::{
    format,
    string::String,
    sync::Mutex,
    time::{Duration, Instant},
    vec::Vec,
};
use zkvm_tee_attest::{Platform, PlatformError};
use zkvm_tee_types::{Evidence, Measurement, Pcr, PlatformKind, ReportData};

/// Where the kernel names its hardware RNG.
const RNG_CURRENT: &str = "/sys/devices/virtual/misc/hw_random/rng_current";
const NSM_RNG: &str = "nsm-hwrng";
/// How long the clock runs on the monotonic clock before it reads the NSM time again.
const CLOCK_REFRESH: Duration = Duration::from_secs(600);

/// The Nitro Security Module of this enclave.
///
/// - Evidence: an attestation document with the report data in `user_data`, the signer's
///   address of a key document or the RSA key of a KMS request in `public_key` (a claim
///   document has none), and no `nonce`.
/// - Measurement: PCR0–2, which must be locked.
/// - Trusted time: the timestamp of an NSM document, advanced by the monotonic clock and read
///   again every ten minutes. The host clock is never used.
pub struct NsmPlatform {
    /// NSM requests are serialised.
    fd: Mutex<i32>,
    measurement: Measurement,
    clock: Mutex<(u64, Instant)>,
}

fn error(message: impl Into<String>) -> PlatformError {
    PlatformError(message.into())
}

impl NsmPlatform {
    /// Open the NSM, read PCR0–2 and take the time from a first document.
    /// # Errors
    /// No NSM, an unlocked PCR, or an NSM error.
    pub fn open() -> Result<Self, PlatformError> {
        let fd = driver::nsm_init();
        if fd < 0 {
            return Err(error("cannot open the NSM"));
        }
        let mut platform = Self {
            fd: Mutex::new(fd),
            measurement: Measurement::Nitro {
                pcr0: [0; 48],
                pcr1: [0; 48],
                pcr2: [0; 48],
            },
            clock: Mutex::new((0, Instant::now())),
        };
        platform.measurement = Measurement::Nitro {
            pcr0: platform.pcr(0)?,
            pcr1: platform.pcr(1)?,
            pcr2: platform.pcr(2)?,
        };
        platform.clock = Mutex::new((platform.nsm_time()?, Instant::now()));
        Ok(platform)
    }

    fn request(&self, request: Request) -> Result<Response, PlatformError> {
        let fd = self.fd.lock().map_err(|_| error("NSM lock poisoned"))?;
        match driver::nsm_process_request(*fd, request) {
            Response::Error(code) => Err(error(format!("NSM: {code:?}"))),
            response => Ok(response),
        }
    }

    fn pcr(&self, index: u16) -> Result<Pcr, PlatformError> {
        match self.request(Request::DescribePCR { index })? {
            Response::DescribePCR { lock: true, data } => data
                .try_into()
                .map_err(|_| error(format!("PCR{index} is not 48 bytes"))),
            Response::DescribePCR { lock: false, .. } => {
                Err(error(format!("PCR{index} is not locked")))
            }
            _ => Err(error("unexpected NSM response to DescribePCR")),
        }
    }

    fn document(
        &self,
        user_data: Option<Vec<u8>>,
        public_key: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, PlatformError> {
        match self.request(Request::Attestation {
            user_data: user_data.map(ByteBuf::from),
            public_key: public_key.map(ByteBuf::from),
            nonce: None,
        })? {
            Response::Attestation { document } => Ok(document),
            _ => Err(error("unexpected NSM response to Attestation")),
        }
    }

    /// The timestamp of a fresh document. It comes straight from the NSM, so it is read
    /// without verifying the document.
    fn nsm_time(&self) -> Result<u64, PlatformError> {
        let document = self.document(None, None)?;
        document::parse(&document)
            .map(|document| document.timestamp_ms)
            .map_err(|parse| error(format!("NSM document: {parse}")))
    }
}

impl Platform for NsmPlatform {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Nitro
    }

    fn measurement(&self) -> Result<Measurement, PlatformError> {
        Ok(self.measurement.clone())
    }

    fn attest(
        &self,
        report_data: &ReportData,
        public_key: &[u8],
    ) -> Result<Evidence, PlatformError> {
        let document = self.document(
            Some(report_data.0.to_vec()),
            (!public_key.is_empty()).then(|| public_key.to_vec()),
        )?;
        Ok(Evidence {
            kind: PlatformKind::Nitro,
            document,
        })
    }

    fn trusted_time(&self) -> Result<u64, PlatformError> {
        let mut clock = self
            .clock
            .lock()
            .map_err(|_| error("clock lock poisoned"))?;
        if clock.1.elapsed() > CLOCK_REFRESH {
            *clock = (self.nsm_time()?, Instant::now());
        }
        let elapsed = u64::try_from(clock.1.elapsed().as_millis()).unwrap_or(u64::MAX);
        Ok(clock.0.saturating_add(elapsed))
    }

    fn check_entropy(&self) -> Result<(), PlatformError> {
        let source = std::fs::read_to_string(RNG_CURRENT)
            .map_err(|read| error(format!("{RNG_CURRENT}: {read}")))?;
        if source.trim() != NSM_RNG {
            return Err(error(format!(
                "the kernel RNG is {:?}, not {NSM_RNG}",
                source.trim()
            )));
        }
        Ok(())
    }
}

impl Drop for NsmPlatform {
    fn drop(&mut self) {
        if let Ok(fd) = self.fd.get_mut() {
            driver::nsm_exit(*fd);
        }
    }
}
