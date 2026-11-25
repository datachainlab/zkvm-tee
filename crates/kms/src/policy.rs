//! The KMS key an enclave seals with, as the enclave requires it before use.
//!
//! The host chooses the KMS key, so the enclave checks it first:
//! otherwise the host could pass a key it can use itself, have the enclave seal its signing key
//! with a data key of that key, and open the sealed key outside.
//!
//! - **Metadata** ([`check_metadata`]): an enabled, customer-managed, single-region symmetric
//!   key whose material KMS generated. Imported material or a custom key store could be known
//!   outside KMS, and a replica in another region has a policy of its own.
//! - **Policy** ([`key_policy`], [`check_policy`]): exactly the document below, up to
//!   whitespace and the order of object keys. Only the key's own account, with a document of
//!   this enclave's PCR0–2, obtains a data key, any other use is denied to everyone,
//!   and the policy itself can never change, so what the enclave checked at boot holds for every
//!   later `Decrypt`. The account follows from the key's ARN.
use serde::Deserialize;
use serde_json::{Value, json};
use std::fmt;

/// Identifier of the required KMS policy. [`check_policy`] compares the entire policy document,
/// including this identifier.
pub const POLICY_ID: &str = "zkvm-tee-sealing-v1";

/// The tag `zkvm-tee nitro sealing create-kms-key` puts on a sealing key, so that a host role's IAM
/// policy can allow sealing keys by tag rather than one ARN each. Nobody can change a key's tags
/// later.
pub const KEY_TAG: (&str, &str) = ("zkvm-tee", "sealing");

/// What a data key is for.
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolicyError {
    Json(String),
    /// The key's policy is not the expected one.
    Different,
}

impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(f, "the key policy is not JSON: {error}"),
            Self::Different => f.write_str("the key policy is not the expected one"),
        }
    }
}

impl std::error::Error for PolicyError {}

/// Whether `policy`, as `GetKeyPolicy` returns it, is `expected`, up to whitespace and the order
/// of object keys. Arrays keep their order.
/// # Errors
/// `policy` is not JSON, or another document.
pub fn check_policy(policy: &str, expected: &Value) -> Result<(), PolicyError> {
    // A repeated key could read as the expected document here and as another to KMS.
    let policy = crate::json::parse_unique(policy.as_bytes())
        .map_err(|error| PolicyError::Json(error.to_string()))?;
    if &policy == expected {
        Ok(())
    } else {
        Err(PolicyError::Different)
    }
}

/// The part of `DescribeKey`'s `KeyMetadata` that the enclave requires.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct KeyMetadata {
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

    #[test]
    fn the_policy_matches_up_to_layout_only() {
        let expected = key_policy(ACCOUNT, [&[1; 48], &[2; 48], &[3; 48]]);
        let pretty = serde_json::to_string_pretty(&expected).unwrap();
        assert_eq!(check_policy(&pretty, &expected), Ok(()));
        let reordered = format!(
            r#"{{"Statement": {}, "Id": "{POLICY_ID}", "Version": "2012-10-17"}}"#,
            expected["Statement"]
        );
        assert_eq!(check_policy(&reordered, &expected), Ok(()));
        let added = pretty.replacen(
            "\"Version\": \"2012-10-17\"",
            "\"Version\": \"2012-10-17\", \"Z\": 0",
            1,
        );
        assert_eq!(check_policy(&added, &expected), Err(PolicyError::Different));
        for other in [
            key_policy(ACCOUNT, [&[1; 48], &[2; 48], &[4; 48]]),
            key_policy("210987654321", [&[1; 48], &[2; 48], &[3; 48]]),
        ] {
            let json = serde_json::to_string(&other).unwrap();
            assert_eq!(check_policy(&json, &expected), Err(PolicyError::Different));
        }
        let mut without_deny = expected.clone();
        without_deny["Statement"].as_array_mut().unwrap().pop();
        let json = serde_json::to_string(&without_deny).unwrap();
        assert_eq!(check_policy(&json, &expected), Err(PolicyError::Different));
        assert!(matches!(
            check_policy("{", &expected),
            Err(PolicyError::Json(_))
        ));
        // The expected document after a repeated key whose first value differs.
        let statements = &expected["Statement"];
        let open = r#"[{"Effect": "Allow", "Principal": {"AWS": "*"}, "Action": "kms:*", "Resource": "*"}]"#;
        let repeated = format!(
            r#"{{"Version": "2012-10-17", "Id": "{POLICY_ID}", "Statement": {open}, "Statement": {statements}}}"#
        );
        assert!(matches!(
            check_policy(&repeated, &expected),
            Err(PolicyError::Json(error)) if error.contains("appears twice")
        ));
        let allowing = serde_json::to_string(&expected).unwrap().replacen(
            r#""Effect":"Deny""#,
            r#""Effect":"Allow","Effect":"Deny""#,
            1,
        );
        assert!(matches!(
            check_policy(&allowing, &expected),
            Err(PolicyError::Json(error)) if error.contains("appears twice")
        ));
    }

    #[test]
    fn the_policy_conditions_every_register_alone() {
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
