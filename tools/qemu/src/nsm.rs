//! The NSM of an enclave that runs outside Nitro. It answers the enclave's requests in the NSM's
//! encoding, with the measurement of the image that booted and with documents under the
//! simulation root, whose key is public: they prove nothing.
use aws_nitro_enclaves_nsm_api::api::{Digest, ErrorCode, Request, Response};
use serde_bytes::ByteBuf;
use std::{fs::File, io::Read as _};
use zkvm_tee_attest::Platform as _;
use zkvm_tee_nitro::sim::{Clock, SimulatedNsm};
use zkvm_tee_types::{Pcr, ReportData};

/// The most that the enclave's NSM driver sends as one request.
pub const MAX_REQUEST: usize = 0x1000;
const MODULE_ID: &str = "i-00000000000000000-enc0000000000000000";
/// The NSM has 32 PCRs, and has locked the first 16 when the enclave's code starts.
const PCRS: u16 = 32;
const LOCKED: u16 = 16;
/// How many bytes one `GetRandom` gives.
const RANDOM: usize = 256;

/// How an NSM fails, to test how an enclave reacts. An enclave trusts its NSM's
/// answers, and has no defense against wrong ones; when its NSM fails, it must stop, and answer
/// nothing that its NSM has not given it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// It answers each request that it reads with `InvalidArgument`: an error that the NSM's
    /// driver never gives on its own and a working NSM does not give for an enclave's requests,
    /// so that an enclave's report of it tells that the NSM answered.
    Errors,
    /// It has locked no PCR.
    UnlockedPcrs,
    /// Its documents do not verify under the root that they carry: their signatures are broken.
    BrokenSignatures,
}

pub struct Nsm {
    pcrs: [Pcr; 3],
    documents: SimulatedNsm,
    fault: Option<Fault>,
}

impl Nsm {
    /// The NSM of an enclave whose image has these PCR0 to PCR2.
    #[must_use]
    pub const fn new(pcrs: [Pcr; 3]) -> Self {
        Self {
            pcrs,
            documents: SimulatedNsm::new(pcrs, Clock::System),
            fault: None,
        }
    }

    /// This NSM, failing with `fault`.
    #[must_use]
    pub fn failing(mut self, fault: Fault) -> Self {
        self.fault = Some(fault);
        self
    }

    /// The PCRs that it has locked: the first 16, or none.
    fn locked(&self) -> u16 {
        if self.fault == Some(Fault::UnlockedPcrs) {
            0
        } else {
            LOCKED
        }
    }

    /// `document`, with its signature broken if this NSM breaks them: a document ends with its
    /// signature, the last field of its COSE structure.
    fn given(&self, mut document: Vec<u8>) -> Vec<u8> {
        if self.fault == Some(Fault::BrokenSignatures)
            && let Some(last) = document.last_mut()
        {
            *last ^= 1;
        }
        document
    }

    /// The answer to `request`, in CBOR as the request is, for a buffer of `capacity` bytes.
    #[must_use]
    pub fn answer(&self, request: &[u8], capacity: usize) -> Vec<u8> {
        let response = if request.len() > MAX_REQUEST {
            Response::Error(ErrorCode::InputTooLarge)
        } else {
            let mut rest = request;
            match ciborium::de::from_reader::<Request, _>(&mut rest) {
                Ok(request) if rest.is_empty() => self.respond(request),
                _ => Response::Error(ErrorCode::InvalidOperation),
            }
        };
        let answer = encoded(&response);
        if answer.len() > capacity {
            encoded(&Response::Error(ErrorCode::BufferTooSmall))
        } else {
            answer
        }
    }

    fn respond(&self, request: Request) -> Response {
        if self.fault == Some(Fault::Errors) {
            return Response::Error(ErrorCode::InvalidArgument);
        }
        match request {
            Request::DescribePCR { index } if index < PCRS => Response::DescribePCR {
                lock: index < self.locked(),
                data: self
                    .pcrs
                    .get(usize::from(index))
                    .map_or_else(|| vec![0; 48], |pcr| pcr.to_vec()),
            },
            Request::DescribePCR { .. } => Response::Error(ErrorCode::InvalidIndex),
            Request::DescribeNSM => Response::DescribeNSM {
                version_major: 1,
                version_minor: 0,
                version_patch: 0,
                module_id: MODULE_ID.to_owned(),
                max_pcrs: PCRS,
                locked_pcrs: (0..self.locked()).collect(),
                digest: Digest::SHA384,
            },
            Request::Attestation {
                user_data,
                nonce: None,
                public_key,
            } => {
                // The simulated NSM writes null for what the request leaves out.
                let report_data = ReportData(user_data.map(ByteBuf::into_vec).unwrap_or_default());
                let public_key = public_key.map(ByteBuf::into_vec).unwrap_or_default();
                match self.documents.attest(&report_data, &public_key) {
                    Ok(evidence) => Response::Attestation {
                        document: self.given(evidence.document),
                    },
                    Err(_) => Response::Error(ErrorCode::InternalError),
                }
            }
            Request::GetRandom => random()
                .map_or(Response::Error(ErrorCode::InternalError), |random| {
                    Response::GetRandom { random }
                }),
            // The simulated NSM writes no nonce into a document, and its PCRs do not change.
            _ => Response::Error(ErrorCode::InvalidOperation),
        }
    }
}

fn random() -> std::io::Result<Vec<u8>> {
    let mut random = vec![0; RANDOM];
    File::open("/dev/urandom")?.read_exact(&mut random)?;
    Ok(random)
}

fn encoded(response: &Response) -> Vec<u8> {
    let mut encoded = Vec::new();
    ciborium::ser::into_writer(response, &mut encoded).expect("a response encodes into memory");
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use zkvm_tee_nitro::document::{self, DocumentError, Root};

    const IMAGE: [Pcr; 3] = [[1; 48], [2; 48], [3; 48]];
    /// The buffer that the enclave's NSM driver gives for a response.
    const BUFFER: usize = 0x3000;

    fn answered(nsm: &Nsm, request: &Request) -> Response {
        let mut encoded = Vec::new();
        ciborium::ser::into_writer(request, &mut encoded).unwrap();
        let answer = nsm.answer(&encoded, BUFFER);
        ciborium::de::from_reader(answer.as_slice()).unwrap()
    }

    fn answer(request: &Request) -> Response {
        answered(&Nsm::new(IMAGE), request)
    }

    /// The request for a document of nothing, with which an enclave reads its NSM's time and
    /// root.
    const NOTHING: Request = Request::Attestation {
        user_data: None,
        nonce: None,
        public_key: None,
    };

    fn document_of(nsm: &Nsm) -> Vec<u8> {
        match answered(nsm, &NOTHING) {
            Response::Attestation { document } => document,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn faults_give_errors_unlocked_pcrs_or_broken_signatures() {
        let errors = Nsm::new(IMAGE).failing(Fault::Errors);
        for request in [
            Request::DescribePCR { index: 0 },
            Request::DescribeNSM,
            Request::GetRandom,
            NOTHING,
        ] {
            assert!(matches!(
                answered(&errors, &request),
                Response::Error(ErrorCode::InvalidArgument)
            ));
        }

        let unlocked = Nsm::new(IMAGE).failing(Fault::UnlockedPcrs);
        assert!(matches!(
            answered(&unlocked, &Request::DescribePCR { index: 0 }),
            Response::DescribePCR { lock: false, data } if data == IMAGE[0]
        ));
        assert!(matches!(
            answered(&unlocked, &Request::DescribeNSM),
            Response::DescribeNSM { locked_pcrs, .. } if locked_pcrs.is_empty()
        ));

        // The document is whole, and its signature does not verify.
        let broken = document_of(&Nsm::new(IMAGE).failing(Fault::BrokenSignatures));
        assert_eq!(document::parse(&broken).unwrap().pcrs[&0], IMAGE[0]);
        assert!(matches!(
            document::verify_under(&broken, Root::SIMULATION),
            Err(DocumentError::Signature)
        ));
        let whole = document_of(&Nsm::new(IMAGE));
        assert!(document::verify_under(&whole, Root::SIMULATION).is_ok());
    }

    fn refused(request: &[u8], capacity: usize) -> ErrorCode {
        let answer = Nsm::new(IMAGE).answer(request, capacity);
        match ciborium::de::from_reader(answer.as_slice()).unwrap() {
            Response::Error(code) => code,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn pcrs_are_the_images_and_locked() {
        for (index, pcr) in (0_u16..).zip(IMAGE) {
            assert!(matches!(
                answer(&Request::DescribePCR { index }),
                Response::DescribePCR { lock: true, data } if data == pcr
            ));
        }
        assert!(matches!(
            answer(&Request::DescribePCR { index: 15 }),
            Response::DescribePCR { lock: true, data } if data == [0; 48]
        ));
        assert!(matches!(
            answer(&Request::DescribePCR { index: 16 }),
            Response::DescribePCR { lock: false, data } if data == [0; 48]
        ));
        assert!(matches!(
            answer(&Request::DescribePCR { index: 32 }),
            Response::Error(ErrorCode::InvalidIndex)
        ));
    }

    #[test]
    fn documents_carry_what_the_request_gives() {
        let request = Request::Attestation {
            user_data: Some(ByteBuf::from(vec![4; 21])),
            nonce: None,
            public_key: Some(ByteBuf::from(vec![5; 64])),
        };
        let Response::Attestation { document } = answer(&request) else {
            panic!("no document")
        };
        let parsed = document::parse(&document).unwrap();
        assert_eq!(parsed.user_data, Some(vec![4; 21]));
        assert_eq!(parsed.public_key, Some(vec![5; 64]));
        assert_eq!(parsed.nonce, None);

        // The enclave reads the time from a document that it asks for with nothing.
        let request = Request::Attestation {
            user_data: None,
            nonce: None,
            public_key: None,
        };
        let Response::Attestation { document } = answer(&request) else {
            panic!("no document")
        };
        let parsed = document::parse(&document).unwrap();
        assert_eq!((parsed.user_data, parsed.public_key), (None, None));
        assert!(parsed.timestamp_ms > 0);
    }

    #[test]
    fn random_bytes_come_as_the_enclaves_kernel_reads_them() {
        // The kernel's driver sends these bytes, compares the answer's first 19 with a constant,
        // and takes a byte string after them.
        let answer = Nsm::new(IMAGE).answer(b"\x69GetRandom", BUFFER);
        assert!(answer.starts_with(b"\xa1\x69GetRandom\xa1\x66random\x59\x01\x00"));
        assert_eq!(answer.len(), 22 + RANDOM);
        let again = Nsm::new(IMAGE).answer(b"\x69GetRandom", BUFFER);
        assert_ne!(answer, again);
    }

    #[test]
    fn other_requests_are_refused() {
        assert!(matches!(refused(b"", BUFFER), ErrorCode::InvalidOperation));
        assert!(matches!(
            refused(b"\x69GetRandom\x00", BUFFER),
            ErrorCode::InvalidOperation
        ));
        assert!(matches!(
            refused(&[0; MAX_REQUEST + 1], BUFFER),
            ErrorCode::InputTooLarge
        ));
        assert!(matches!(
            refused(b"\x69GetRandom", 64),
            ErrorCode::BufferTooSmall
        ));
        let mut with_nonce = Vec::new();
        let request = Request::Attestation {
            user_data: None,
            nonce: Some(ByteBuf::from(vec![6; 8])),
            public_key: None,
        };
        ciborium::ser::into_writer(&request, &mut with_nonce).unwrap();
        assert!(matches!(
            refused(&with_nonce, BUFFER),
            ErrorCode::InvalidOperation
        ));
        let mut extend = Vec::new();
        let request = Request::ExtendPCR {
            index: 16,
            data: vec![7; 48],
        };
        ciborium::ser::into_writer(&request, &mut extend).unwrap();
        assert!(matches!(
            refused(&extend, BUFFER),
            ErrorCode::InvalidOperation
        ));
    }
}
