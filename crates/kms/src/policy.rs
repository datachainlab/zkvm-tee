//! The KMS key an enclave seals with: its policy, and what the enclave requires of the key that
//! it creates.
//!
//! The enclave creates the key itself, with the policy in the creating call. A key that the host
//! named could have had another policy until just before: KMS goes on applying a key's
//! earlier policy for a while after a change, and grants and data keys made under the
//! earlier policy remain, none of which a look at the key shows. A key that is created with the
//! policy has no earlier state.
//!
//! - **Policy** ([`key_policy`]): only the key's own account, with a document of this enclave's
//!   PCR0–2, obtains a data key, any other use is denied to everyone, and the policy itself can
//!   never change.
//! - **Metadata** ([`check_metadata`]): the response to the creation describes an enabled,
//!   customer-managed, single-region symmetric key whose material KMS generated, as the enclave
//!   asked. Imported material or a custom key store could be known outside KMS, and a replica
//!   in another region has a policy of its own.
//! - **Data keys** ([`DATA_KEY_CONTEXT`]): the enclave asks for and unwraps data keys under an
//!   encryption context kept for sealing, so that its requests open nothing that was encrypted
//!   under another context, on whatever KMS key a sealed key names.
//! - `sealing_policy_pcrs` (feature `signer`): whether a policy's text is that policy for an
//!   account, and for which PCRs. The host's signer signs the creation of a key only with such a
//!   policy for its own account; no enclave reads a policy.
use serde::Deserialize;
use serde_json::{Value, json};
use std::fmt;

/// The identifier of the sealing policy, a part of the policy document.
pub const POLICY_ID: &str = "zkvm-tee-sealing-v1";

/// The tag an enclave puts on the sealing key it creates, so that a host role's IAM policy can
/// allow sealing keys by tag. Nobody can change a key's tags later.
pub const KEY_TAG: (&str, &str) = ("zkvm-tee", "sealing");

/// The encryption context of an enclave's data keys. KMS unwraps a data key only with the
/// context that it was made with, so what an enclave has KMS unwrap was made under this one,
/// whatever KMS key a sealed key names: for sealing, where nothing else uses this context.
pub const DATA_KEY_CONTEXT: (&str, &str) = ("zkvm-tee", "sealing");

/// The `EncryptionContext` of an enclave's requests for a data key: [`DATA_KEY_CONTEXT`].
#[must_use]
pub fn data_key_context() -> Value {
    let (name, value) = DATA_KEY_CONTEXT;
    json!({ name: value })
}

/// The description an enclave gives the KMS key that it creates for the signing key of
/// `signer`. The key policy lets nobody change it, so it tells whoever retires a signing key
/// which KMS key was created for it.
#[must_use]
pub fn key_description(signer: &[u8; 20]) -> String {
    format!("zkvm-tee sealing key of 0x{}", hex::encode(signer))
}

/// The signer that `description` names, if it is [`key_description`] of one.
#[cfg(feature = "signer")]
#[must_use]
pub fn described_signer(description: &str) -> Option<[u8; 20]> {
    let mut signer = [0; 20];
    hex::decode_to_slice(description.rsplit_once("0x")?.1, &mut signer).ok()?;
    (key_description(&signer) == description).then_some(signer)
}

/// The KMS actions that obtain a data key.
const USE: [&str; 2] = ["kms:Decrypt", "kms:GenerateDataKey"];

/// The key policy of a sealing key for an enclave image (`pcrs`, PCR0–2), in the key's
/// `account`. The account (`arn:aws:iam::ACCOUNT:root`) is the only principal, so its
/// IAM policies decide which of its roles do what, and no other account can use the key:
/// - it may read the key and its policy, and schedule the key's deletion, which stops the key at
///   once and cannot be cancelled: a lost key costs only new keys and their registration;
/// - it may obtain data keys with a document of these PCRs;
/// - everyone is denied data keys with a document of other PCRs, or with none, as well as
///   `Encrypt`, `ReEncrypt*`, data keys without a recipient, grants, policy changes and
///   replication.
///
/// The policy cannot be changed after the key is created, so creating the key needs KMS's
/// `BypassPolicyLockoutSafetyCheck`.
#[must_use]
pub fn key_policy(account: &str, pcrs: [&[u8; 48]; 3]) -> Value {
    let registers = [
        ("PCR0", hex::encode(pcrs[0])),
        ("PCR1", hex::encode(pcrs[1])),
        ("PCR2", hex::encode(pcrs[2])),
    ];
    let condition = |register: &str| format!("kms:RecipientAttestation:{register}");
    let attested: serde_json::Map<String, Value> = registers
        .iter()
        .map(|(register, value)| (condition(register), json!(value)))
        .collect();
    let root = format!("arn:aws:iam::{account}:root");
    let mut statements = vec![
        json!({
            "Sid": "Administration",
            "Effect": "Allow",
            "Principal": {"AWS": root},
            "Action": [
                "kms:DescribeKey",
                "kms:GetKeyPolicy",
                "kms:ScheduleKeyDeletion",
            ],
            "Resource": "*",
        }),
        json!({
            "Sid": "AttestedUse",
            "Effect": "Allow",
            "Principal": {"AWS": root},
            "Action": USE,
            "Resource": "*",
            "Condition": {"StringEqualsIgnoreCase": attested},
        }),
    ];
    // One statement per register: a statement with several keys denies only when all differ.
    for (register, value) in &registers {
        statements.push(json!({
            "Sid": format!("DenyOther{register}"),
            "Effect": "Deny",
            "Principal": "*",
            "Action": USE,
            "Resource": "*",
            "Condition": {"StringNotEqualsIgnoreCase": {condition(register): value}},
        }));
    }
    statements.push(json!({
        "Sid": "DenyOtherUses",
        "Effect": "Deny",
        "Principal": "*",
        "Action": [
            "kms:Encrypt",
            "kms:ReEncrypt*",
            "kms:GenerateDataKeyWithoutPlaintext",
            "kms:GenerateDataKeyPair*",
            "kms:CreateGrant",
            "kms:PutKeyPolicy",
            "kms:ReplicateKey",
            "kms:UpdatePrimaryRegion",
        ],
        "Resource": "*",
    }));
    json!({"Version": "2012-10-17", "Id": POLICY_ID, "Statement": statements})
}

#[cfg(feature = "signer")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolicyError {
    Json(String),
    /// The policy is not a sealing policy for the account.
    Different,
}

#[cfg(feature = "signer")]
impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(f, "the key policy is not JSON: {error}"),
            Self::Different => {
                f.write_str("the key policy is not a sealing policy for the account")
            }
        }
    }
}

#[cfg(feature = "signer")]
impl std::error::Error for PolicyError {}

/// The PCR0–2 that `policy` (a key policy's JSON text) names, if it is [`key_policy`] for
/// `account` and those PCRs, up to whitespace and the order of object keys (arrays keep their
/// order): the policy that an enclave of that image gives the KMS key it creates in that account.
/// # Errors
/// `policy` is not JSON, or another document.
#[cfg(feature = "signer")]
pub fn sealing_policy_pcrs(policy: &str, account: &str) -> Result<[[u8; 48]; 3], PolicyError> {
    // A repeated key could read as the sealing policy here and as another to KMS.
    let policy = crate::json::parse_unique(policy.as_bytes())
        .map_err(|error| PolicyError::Json(error.to_string()))?;
    let attested = &policy["Statement"][1]["Condition"]["StringEqualsIgnoreCase"];
    let mut pcrs = [[0_u8; 48]; 3];
    for (index, pcr) in pcrs.iter_mut().enumerate() {
        let value = attested[format!("kms:RecipientAttestation:PCR{index}")]
            .as_str()
            .ok_or(PolicyError::Different)?;
        hex::decode_to_slice(value, pcr).map_err(|_| PolicyError::Different)?;
    }
    if policy == key_policy(account, [&pcrs[0], &pcrs[1], &pcrs[2]]) {
        Ok(pcrs)
    } else {
        Err(PolicyError::Different)
    }
}

/// The part of the `KeyMetadata` of a created key that the enclave reads.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct KeyMetadata {
    pub arn: Option<String>,
    pub key_usage: Option<String>,
    pub key_spec: Option<String>,
    pub key_state: Option<String>,
    pub key_manager: Option<String>,
    pub origin: Option<String>,
    pub multi_region: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetadataError {
    pub field: &'static str,
    pub expected: &'static str,
    pub found: String,
}

impl fmt::Display for MetadataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the KMS key's {} is {}, not {}",
            self.field, self.found, self.expected
        )
    }
}

impl std::error::Error for MetadataError {}

/// An enabled, customer-managed, single-region symmetric encryption key with KMS-generated
/// material.
/// # Errors
/// The first field that differs.
pub fn check_metadata(metadata: &KeyMetadata) -> Result<(), MetadataError> {
    let multi_region = metadata.multi_region.map(|multi| multi.to_string());
    for (field, found, expected) in [
        ("KeyUsage", metadata.key_usage.as_deref(), "ENCRYPT_DECRYPT"),
        ("KeySpec", metadata.key_spec.as_deref(), "SYMMETRIC_DEFAULT"),
        ("KeyState", metadata.key_state.as_deref(), "Enabled"),
        ("KeyManager", metadata.key_manager.as_deref(), "CUSTOMER"),
        ("Origin", metadata.origin.as_deref(), "AWS_KMS"),
        ("MultiRegion", multi_region.as_deref(), "false"),
    ] {
        if found != Some(expected) {
            return Err(MetadataError {
                field,
                expected,
                found: found.unwrap_or("missing").to_owned(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCOUNT: &str = "123456789012";

    #[cfg(feature = "signer")]
    #[test]
    fn sealing_policy_matches_exact_contents_ignoring_json_layout() {
        let pcrs = [[0xa1; 48], [0xb2; 48], [0xc3; 48]];
        let expected = key_policy(ACCOUNT, [&pcrs[0], &pcrs[1], &pcrs[2]]);
        let read = |policy: &str| sealing_policy_pcrs(policy, ACCOUNT);
        let pretty = serde_json::to_string_pretty(&expected).unwrap();
        assert_eq!(read(&pretty), Ok(pcrs));
        let reordered = format!(
            r#"{{"Statement": {}, "Id": "{POLICY_ID}", "Version": "2012-10-17"}}"#,
            expected["Statement"]
        );
        assert_eq!(read(&reordered), Ok(pcrs));
        // The same document is no sealing policy for another account.
        assert_eq!(
            sealing_policy_pcrs(&pretty, "210987654321"),
            Err(PolicyError::Different)
        );
        let added = pretty.replacen(
            "\"Version\": \"2012-10-17\"",
            "\"Version\": \"2012-10-17\", \"Z\": 0",
            1,
        );
        assert_eq!(read(&added), Err(PolicyError::Different));
        // A different register in the denial than in the permission, no denial of other uses, and
        // no statement.
        let mut mixed = expected.clone();
        mixed["Statement"][2]["Condition"]["StringNotEqualsIgnoreCase"]["kms:RecipientAttestation:PCR0"] =
            serde_json::json!(hex::encode([9; 48]));
        let mut open = expected.clone();
        open["Statement"].as_array_mut().unwrap().pop();
        for other in [mixed, open, serde_json::json!({"Statement": []})] {
            assert_eq!(read(&other.to_string()), Err(PolicyError::Different));
        }
        // Registers in capitals read as the same bytes, and are another document.
        let text = serde_json::to_string(&expected).unwrap();
        let capitals = text.replace(&hex::encode([0xa1; 48]), &hex::encode_upper([0xa1; 48]));
        assert_eq!(read(&capitals), Err(PolicyError::Different));
        assert!(matches!(read("{"), Err(PolicyError::Json(_))));
        // The sealing policy after a repeated key whose first value differs.
        let statements = &expected["Statement"];
        let any = r#"[{"Effect": "Allow", "Principal": {"AWS": "*"}, "Action": "kms:*", "Resource": "*"}]"#;
        let repeated = format!(
            r#"{{"Version": "2012-10-17", "Id": "{POLICY_ID}", "Statement": {any}, "Statement": {statements}}}"#
        );
        assert!(matches!(
            read(&repeated),
            Err(PolicyError::Json(error)) if error.contains("appears twice")
        ));
        let allowing = text.replacen(
            r#""Effect":"Deny""#,
            r#""Effect":"Allow","Effect":"Deny""#,
            1,
        );
        assert!(matches!(
            read(&allowing),
            Err(PolicyError::Json(error)) if error.contains("appears twice")
        ));
    }

    #[test]
    fn sealing_policy_denies_each_pcr_mismatch() {
        let policy = key_policy(ACCOUNT, [&[1; 48], &[2; 48], &[3; 48]]);
        let statements = policy["Statement"].as_array().unwrap();
        // A deletion is final: nothing cancels it, or enables or disables the key.
        assert_eq!(
            statements[0]["Action"],
            serde_json::json!([
                "kms:DescribeKey",
                "kms:GetKeyPolicy",
                "kms:ScheduleKeyDeletion"
            ])
        );
        let denials: Vec<&Value> = statements
            .iter()
            .filter(|statement| {
                statement["Sid"]
                    .as_str()
                    .unwrap()
                    .starts_with("DenyOtherPCR")
            })
            .collect();
        assert_eq!(denials.len(), 3);
        // The key's account is the only principal allowed anything.
        for allowed in statements
            .iter()
            .filter(|statement| statement["Effect"] == "Allow")
        {
            assert_eq!(
                allowed["Principal"]["AWS"],
                "arn:aws:iam::123456789012:root"
            );
        }
        for denial in denials {
            assert_eq!(denial["Principal"], "*");
            let condition = denial["Condition"]["StringNotEqualsIgnoreCase"]
                .as_object()
                .unwrap();
            assert_eq!(condition.len(), 1);
        }
        assert_eq!(
            policy["Statement"][0]["Principal"]["AWS"],
            "arn:aws:iam::123456789012:root"
        );
        assert_eq!(
            policy["Statement"][1]["Condition"]["StringEqualsIgnoreCase"]["kms:RecipientAttestation:PCR2"],
            hex::encode([3; 48])
        );
    }

    #[test]
    fn only_a_generated_single_region_customer_key_is_used() {
        let good = KeyMetadata {
            arn: None,
            key_usage: Some("ENCRYPT_DECRYPT".into()),
            key_spec: Some("SYMMETRIC_DEFAULT".into()),
            key_state: Some("Enabled".into()),
            key_manager: Some("CUSTOMER".into()),
            origin: Some("AWS_KMS".into()),
            multi_region: Some(false),
        };
        assert_eq!(check_metadata(&good), Ok(()));
        let imported = KeyMetadata {
            origin: Some("EXTERNAL".into()),
            ..good.clone()
        };
        assert_eq!(check_metadata(&imported).unwrap_err().field, "Origin");
        let replicated = KeyMetadata {
            multi_region: Some(true),
            ..good.clone()
        };
        assert_eq!(
            check_metadata(&replicated).unwrap_err().field,
            "MultiRegion"
        );
        let pending = KeyMetadata {
            key_state: Some("PendingDeletion".into()),
            ..good
        };
        assert_eq!(check_metadata(&pending).unwrap_err().field, "KeyState");
        assert_eq!(
            check_metadata(&KeyMetadata::default()).unwrap_err().found,
            "missing"
        );
    }
}
