use std::fmt;

/// The ARN of a KMS key, `arn:aws:kms:REGION:ACCOUNT:key/ID`. Aliases and other partitions are
/// refused: the key policy and the endpoint follow from the ARN.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyArn {
    arn: String,
    region: String,
    account: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArnError(String);

impl fmt::Display for ArnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "KMS key ARN: {}", self.0)
    }
}

impl std::error::Error for ArnError {}

impl KeyArn {
    /// # Errors
    /// `arn` is not the ARN of a KMS key in the `aws` partition.
    pub fn parse(arn: &str) -> Result<Self, ArnError> {
        let error = |what: &str| ArnError(format!("{what} in {arn:?}"));
        let parts: Vec<&str> = arn.split(':').collect();
        let ["arn", "aws", "kms", region, account, resource] = parts.as_slice() else {
            return Err(error("not arn:aws:kms:REGION:ACCOUNT:key/ID"));
        };
        if !is_region(region) {
            return Err(error("a malformed region"));
        }
        if account.len() != 12 || !account.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(error("a malformed account"));
        }
        let id = resource
            .strip_prefix("key/")
            .ok_or_else(|| error("not a key"))?;
        if id.is_empty()
            || id.len() > 64
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(error("a malformed key ID"));
        }
        Ok(Self {
            arn: arn.to_owned(),
            region: (*region).to_owned(),
            account: (*account).to_owned(),
        })
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.arn
    }

    #[must_use]
    pub fn region(&self) -> &str {
        &self.region
    }

    #[must_use]
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The KMS endpoint of the key's region.
    #[must_use]
    pub fn endpoint(&self) -> String {
        format!("kms.{}.amazonaws.com", self.region)
    }
}

/// Whether `region` has the form of an AWS region, such as `us-east-1` or `us-gov-west-1`: two
/// letters, one or more words, and a number. The endpoint is named after it, and a name of
/// another form could be another service's.
fn is_region(region: &str) -> bool {
    let words: Vec<&str> = region.split('-').collect();
    let lowercase = |word: &&str| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase());
    let [area, middle @ .., number] = words.as_slice() else {
        return false;
    };
    region.len() <= 32
        && area.len() == 2
        && lowercase(area)
        && !middle.is_empty()
        && middle.iter().all(lowercase)
        && (1..=2).contains(&number.len())
        && number.bytes().all(|b| b.is_ascii_digit())
}

impl fmt::Display for KeyArn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.arn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_key_arns_of_the_aws_partition_parse() {
        let arn = KeyArn::parse(
            "arn:aws:kms:us-east-1:123456789012:key/1234abcd-12ab-34cd-56ef-1234567890ab",
        )
        .unwrap();
        assert_eq!(
            (arn.region(), arn.account(), arn.endpoint().as_str()),
            ("us-east-1", "123456789012", "kms.us-east-1.amazonaws.com")
        );
        for bad in [
            "arn:aws:kms:us-east-1:123456789012:alias/sealing",
            "arn:aws-cn:kms:cn-north-1:123456789012:key/1234",
            "arn:aws:kms:us-east-1:12345:key/1234",
            "arn:aws:kms:us-east-1.evil.com:123456789012:key/1234",
            "arn:aws:kms:us-east-1:123456789012:key/",
            "arn:aws:kms:us-east-1:123456789012:key/12/34",
            "arn:aws:kms:us-east-1:123456789012:key/1234:extra",
            "arn:aws:kms:s3:123456789012:key/1234",
            "arn:aws:kms:us-east:123456789012:key/1234",
            "arn:aws:kms:us--east-1:123456789012:key/1234",
            "arn:aws:kms:use-east-1:123456789012:key/1234",
            "arn:aws:kms:us-east-123:123456789012:key/1234",
            "arn:aws:kms:us-east-1-:123456789012:key/1234",
        ] {
            assert!(KeyArn::parse(bad).is_err(), "{bad}");
        }
        for region in [
            "eu-central-2",
            "ap-southeast-1",
            "us-gov-west-1",
            "il-central-1",
        ] {
            let arn = format!("arn:aws:kms:{region}:123456789012:key/1234");
            assert_eq!(KeyArn::parse(&arn).unwrap().region(), region);
        }
    }
}
