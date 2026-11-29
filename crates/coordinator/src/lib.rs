//! The coordinator process of a zkvm-tee enclave, for any zkVM. A zkVM's coordinator binary is a
//! `main` that gives this crate its engine:
//!
//! - [`nitro::run`]: the enclave on AWS Nitro, the image's entry point: the NSM platform, a
//!   confined worker process per execution, vsock to the parent instance, and KMS sealing through
//!   the parent. [`startup::harden`] comes first.
//! - `sim::run` (feature `sim`): the development simulator, the runtime on a simulated NSM over
//!   TCP. Its documents are under a simulation root whose key is public, so they prove nothing.
//!
//! The engine decides what may be signed; this crate only runs it.
pub mod nitro;
#[cfg(feature = "sim")]
pub mod sim;
pub mod startup;

/// Send the boot result before returning either the running enclave or its original error.
fn answer_boot<T, S: std::io::Read + std::io::Write, Z: zkvm_tee_protocol::Zkvm>(
    pending: zkvm_tee_enclave::PendingInit<S, Z>,
    booted: Result<(T, zkvm_tee_types::Evidence), zkvm_tee_enclave::BootError>,
    sealed: Option<(String, Vec<u8>, Vec<u8>)>,
) -> anyhow::Result<T> {
    use zkvm_tee_protocol::{Booted, ErrorCode, ErrorReport, SealedKey};

    let (enclave, answer) = match booted {
        Ok((enclave, document)) => {
            let sealed = sealed.map(|(key_arn, data_key, key)| SealedKey {
                key_arn,
                data_key,
                key,
                document: document.clone(),
            });
            (Ok(enclave), Ok(Booted { document, sealed }))
        }
        Err(error) => {
            let report = ErrorReport::new(ErrorCode::Platform, None, &error.to_string());
            (Err(error), Err(report))
        }
    };
    pending.answer(answer)?;
    Ok(enclave?)
}

#[cfg(test)]
mod tests;
