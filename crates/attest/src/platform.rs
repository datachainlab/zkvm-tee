use std::{fmt, sync::Arc};
use zkvm_tee_types::{Evidence, Measurement, PlatformKind, ReportData};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlatformError(pub String);

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "platform: {}", self.0)
    }
}

impl std::error::Error for PlatformError {}

/// The TEE as seen from inside an enclave.
///
/// Attestation authenticates caller-supplied report data and, where the platform has one, a key
/// field. Callers define their meaning through the report data's kind and document-specific checks.
pub trait Platform: Send + Sync + 'static {
    fn kind(&self) -> PlatformKind;

    /// This enclave's measurement, as the platform reports it. Used to recognise peers;
    /// never a reason to sign.
    /// # Errors
    /// The platform cannot report it.
    fn measurement(&self) -> Result<Measurement, PlatformError>;

    /// Produce evidence binding `report_data` and `public_key`, the platform's key field: a KMS
    /// request's recipient RSA key, or no bytes in key and claim documents (a key document names
    /// its signer in `report_data`). Callers check the fields that each kind of document requires.
    /// # Errors
    /// The platform cannot produce evidence.
    fn attest(
        &self,
        report_data: &ReportData,
        public_key: &[u8],
    ) -> Result<Evidence, PlatformError>;

    /// Time the platform guarantees (Unix milliseconds). The host clock is never used.
    /// # Errors
    /// The platform cannot read it now.
    fn trusted_time(&self) -> Result<u64, PlatformError>;

    /// Check the random number source before keys are generated.
    /// # Errors
    /// The source is not the platform's.
    fn check_entropy(&self) -> Result<(), PlatformError>;
}

impl<P: Platform> Platform for Arc<P> {
    fn kind(&self) -> PlatformKind {
        (**self).kind()
    }

    fn measurement(&self) -> Result<Measurement, PlatformError> {
        (**self).measurement()
    }

    fn attest(
        &self,
        report_data: &ReportData,
        public_key: &[u8],
    ) -> Result<Evidence, PlatformError> {
        (**self).attest(report_data, public_key)
    }

    fn trusted_time(&self) -> Result<u64, PlatformError> {
        (**self).trusted_time()
    }

    fn check_entropy(&self) -> Result<(), PlatformError> {
        (**self).check_entropy()
    }
}
