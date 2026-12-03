//! The NSM inside a Nitro enclave: evidence, measurement, trusted time and the RNG check.
use crate::document::{self, Root};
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
/// - Evidence: an attestation document with the report data in `user_data`, the RSA key of a
///   KMS request in `public_key` (key and claim documents have none), and no `nonce`.
/// - Measurement: PCR0–2, which must be locked.
/// - Root: the certificate that the chains of its documents start with. The first document is
///   verified under it.
/// - Trusted time: the timestamp of an NSM document, advanced by the monotonic clock and read
///   again every ten minutes. The host clock is never used.
pub struct NsmPlatform {
    /// NSM requests are serialised.
    nsm: Mutex<Nsm>,
    measurement: Measurement,
    root: Root,
    clock: Mutex<(u64, Instant)>,
}

fn error(message: impl Into<String>) -> PlatformError {
    PlatformError(message.into())
}

/// The NSM's device, closed when this goes.
struct Nsm(i32);

impl Nsm {
    fn request(&self, request: Request) -> Result<Response, PlatformError> {
        match driver::nsm_process_request(self.0, request) {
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
}

impl Drop for Nsm {
    fn drop(&mut self) {
        driver::nsm_exit(self.0);
    }
}

impl NsmPlatform {
    /// Open the NSM, read PCR0–2, and take the root and the time from a first document, which
    /// must verify under that root.
    /// # Errors
    /// No NSM, an unlocked PCR, an NSM error, or a first document that does not verify under
    /// the root that it carries.
    pub fn open() -> Result<Self, PlatformError> {
        let fd = driver::nsm_init();
        if fd < 0 {
            return Err(error("cannot open the NSM"));
        }
        let nsm = Nsm(fd);
        let measurement = Measurement::Nitro {
            pcr0: nsm.pcr(0)?,
            pcr1: nsm.pcr(1)?,
            pcr2: nsm.pcr(2)?,
        };
        let invalid = |invalid| error(format!("NSM document: {invalid}"));
        let first = nsm.document(None, None)?;
        // The clock runs from the document's arrival. Running from the end of the verification,
        // it would lag the NSM's by the time that the verification takes.
        let arrived = Instant::now();
        let root = Root::of(&first).map_err(invalid)?;
        let issued_ms = document::verify_under(&first, root.clone())
            .map_err(invalid)?
            .document
            .timestamp_ms;
        Ok(Self {
            nsm: Mutex::new(nsm),
            measurement,
            root,
            clock: Mutex::new((issued_ms, arrived)),
        })
    }

    /// The root of this NSM's documents: the first certificate of their chains. An enclave
    /// verifies its peers' documents under it, and names no root itself. On Nitro it is the AWS
    /// Nitro root, and the host cannot make it another.
    #[must_use]
    pub const fn root(&self) -> &Root {
        &self.root
    }

    fn document(
        &self,
        user_data: Option<Vec<u8>>,
        public_key: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, PlatformError> {
        self.nsm
            .lock()
            .map_err(|_| error("NSM lock poisoned"))?
            .document(user_data, public_key)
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
            Some(report_data.0.clone()),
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
        let current = std::fs::read_to_string(RNG_CURRENT)
            .map_err(|read| error(format!("{RNG_CURRENT}: {read}")))?;
        check_rng(&current)
    }
}

/// Refuses a hardware RNG other than the NSM's, as the kernel names its current one.
fn check_rng(current: &str) -> Result<(), PlatformError> {
    let current = current.trim();
    if current != NSM_RNG {
        return Err(error(format!(
            "the kernel RNG is {current:?}, not {NSM_RNG}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_check_accepts_only_nsm_rng() {
        assert!(check_rng("nsm-hwrng\n").is_ok());
        for other in ["virtio_rng.0\n", "none\n", "", "nsm-hwrng.0\n"] {
            assert!(check_rng(other).is_err(), "{other:?}");
        }
    }
}
