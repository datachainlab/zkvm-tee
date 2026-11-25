//! KMS sealing from the host: signing the enclave's KMS requests with the host's AWS
//! credentials, for one KMS key only, here or in a separate signing process. On EC2 the
//! credentials are the instance role's, from IMDS.
use serde_json::Value;
use std::{
    fmt::Write as _,
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, ToSocketAddrs},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zkvm_tee_kms::{
    KeyArn, Operation,
    json::parse_unique,
    sigv4::{Credentials, kms_headers},
};
use zkvm_tee_protocol::{DEFAULT_MAX_FRAME, KmsRequest, read_frame, write_frame};

/// The instance metadata service of EC2.
const IMDS: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(169, 254, 169, 254), 80));
const IMDS_TIMEOUT: Duration = Duration::from_secs(2);

/// One IMDS request; the body of a 200 answer.
fn imds(
    address: SocketAddr,
    method: &str,
    path: &str,
    header: Option<(&str, &str)>,
) -> Result<String, String> {
    let mut stream = TcpStream::connect_timeout(&address, IMDS_TIMEOUT)
        .map_err(|error| format!("IMDS: {error}"))?;
    stream
        .set_read_timeout(Some(IMDS_TIMEOUT))
        .map_err(|error| error.to_string())?;
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: 169.254.169.254\r\nContent-Length: 0\r\nConnection: close\r\n"
    );
    if let Some((name, value)) = header {
        let _ = write!(request, "{name}: {value}\r\n");
    }
    request.push_str("\r\n");
    let mut response = String::new();
    stream
        .write_all(request.as_bytes())
        .and_then(|()| stream.read_to_string(&mut response))
        .map_err(|error| format!("IMDS {path}: {error}"))?;
    let (head, body) = response
        .split_once("\r\n\r\n")
        .ok_or_else(|| format!("IMDS {path}: a malformed answer"))?;
    if !head.starts_with("HTTP/1.1 200 ") {
        return Err(format!(
            "IMDS {path}: {}",
            head.lines().next().unwrap_or_default()
        ));
    }
    Ok(body.to_owned())
}

/// The credentials of the instance's IAM role, from IMDS (version 2): short-lived and rotated
/// by EC2, so none is copied to the instance.
/// # Errors
/// No IMDS, no role, or no credentials.
pub fn instance_credentials() -> Result<Credentials, String> {
    instance_credentials_from(IMDS)
}

fn instance_credentials_from(address: SocketAddr) -> Result<Credentials, String> {
    let token = imds(
        address,
        "PUT",
        "/latest/api/token",
        Some(("X-aws-ec2-metadata-token-ttl-seconds", "60")),
    )?;
    let header = Some(("X-aws-ec2-metadata-token", token.trim()));
    let roles = imds(
        address,
        "GET",
        "/latest/meta-data/iam/security-credentials/",
        header,
    )
    .map_err(|_| "the instance has no IAM role".to_owned())?;
    let role = roles
        .lines()
        .next()
        .filter(|role| {
            !role.is_empty()
                && role
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"+=,.@_-".contains(&byte))
        })
        .ok_or("the instance has no IAM role")?;
    let path = format!("/latest/meta-data/iam/security-credentials/{role}");
    let answer: serde_json::Value = serde_json::from_str(&imds(address, "GET", &path, header)?)
        .map_err(|error| error.to_string())?;
    let field = |name: &str| {
        answer[name]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("the role's credentials have no {name}"))
    };
    if answer["Code"] != "Success" {
        return Err(format!("the role's credentials: {}", answer["Code"]));
    }
    Ok(Credentials {
        access_key_id: field("AccessKeyId")?,
        secret_access_key: field("SecretAccessKey")?,
        session_token: Some(field("Token")?),
    })
}

/// The credentials of this process's environment, or else of the instance's IAM role.
/// # Errors
/// Neither has any.
pub fn credentials() -> Result<Credentials, String> {
    Credentials::from_env().map_or_else(instance_credentials, Ok)
}

/// The answer of a signing process: the signed headers, or why it refused.
pub type Signature = Result<Vec<(String, String)>, String>;

/// Something that signs an enclave's KMS requests.
pub type Signing = Box<dyn FnMut(&KmsRequest) -> Signature>;

/// Sign `request` if it is one an enclave makes for the key `arn`: `DescribeKey`,
/// `GetKeyPolicy`, `GenerateDataKey` or `Decrypt`, in the key's region, on that key. The key
/// policy releases data keys only to an attested enclave, so these signatures give the host
/// nothing more; any other request is refused, whatever the credentials allow.
/// # Errors
/// The request is not one of those, or the clock is before 1970.
pub fn sign(credentials: &Credentials, arn: &KeyArn, request: &KmsRequest) -> Signature {
    let operation = Operation::from_name(&request.operation)
        .ok_or_else(|| format!("{:?} is not an operation of an enclave", request.operation))?;
    if request.region != arn.region() {
        return Err(format!("{} is not the key's region", request.region));
    }
    let body = parse_unique(&request.body).map_err(|error| error.to_string())?;
    check_body(operation, &body, arn)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_secs();
    Ok(kms_headers(
        credentials,
        arn.region(),
        operation,
        &request.body,
        now,
    ))
}

/// Whether `body` is, field for field, the request that an enclave makes for `operation` on
/// `arn`. A body with another key in a second field, or without a recipient, could do on another
/// key, or in the clear, what the credentials allow.
fn check_body(operation: Operation, body: &Value, arn: &KeyArn) -> Result<(), String> {
    let fields = body.as_object().ok_or("the body is not an object")?;
    if fields.get("KeyId").and_then(Value::as_str) != Some(arn.as_str()) {
        return Err("the request is for another key".into());
    }
    let (names, fixed): (&[&str], Option<(&str, &str)>) = match operation {
        Operation::DescribeKey => (&["KeyId"], None),
        Operation::GetKeyPolicy => (&["KeyId", "PolicyName"], Some(("PolicyName", "default"))),
        Operation::GenerateDataKey => (
            &["KeyId", "KeySpec", "Recipient"],
            Some(("KeySpec", "AES_256")),
        ),
        Operation::Decrypt => (&["KeyId", "CiphertextBlob", "Recipient"], None),
    };
    if fields.len() != names.len() || !names.iter().all(|name| fields.contains_key(*name)) {
        return Err(format!("{} takes only {names:?}", operation.name()));
    }
    if let Some((name, value)) = fixed
        && fields[name] != value
    {
        return Err(format!("{} takes only {name} {value}", operation.name()));
    }
    if fields
        .get("CiphertextBlob")
        .is_some_and(|blob| !blob.is_string())
    {
        return Err("the ciphertext is not a string".into());
    }
    if let Some(recipient) = fields.get("Recipient") {
        let recipient = recipient
            .as_object()
            .ok_or("the recipient is not an object")?;
        let algorithm = recipient
            .get("KeyEncryptionAlgorithm")
            .and_then(Value::as_str);
        let document = recipient.get("AttestationDocument");
        if recipient.len() != 2
            || algorithm != Some("RSAES_OAEP_SHA_256")
            || !document.is_some_and(Value::is_string)
        {
            return Err("the recipient is not an attested RSA key".into());
        }
    }
    Ok(())
}

/// Serve [`sign`] over TCP: a frame with a [`KmsRequest`] in, a [`Signature`] out. Run it
/// where the credentials are, and reach it from the parent instance through a tunnel.
/// # Errors
/// The listener fails.
pub fn serve_signer(
    listener: &TcpListener,
    arn: &KeyArn,
    credentials: &Credentials,
) -> io::Result<()> {
    for stream in listener.incoming() {
        let mut stream = stream?;
        while let Ok(Some(request)) = read_frame::<_, KmsRequest>(&mut stream, DEFAULT_MAX_FRAME) {
            let signature = sign(credentials, arn, &request);
            match &signature {
                Ok(_) => eprintln!("signed {} for {arn}", request.operation),
                Err(error) => eprintln!("refused {}: {error}", request.operation),
            }
            if write_frame(&mut stream, &signature, DEFAULT_MAX_FRAME).is_err() {
                break;
            }
        }
    }
    Ok(())
}

/// A signer that asks a [`serve_signer`] process.
/// # Errors
/// It cannot be reached.
pub fn remote_signer(
    address: impl ToSocketAddrs,
) -> io::Result<impl FnMut(&KmsRequest) -> Signature> {
    let mut stream = TcpStream::connect(address)?;
    Ok(move |request: &KmsRequest| {
        write_frame(&mut stream, request, DEFAULT_MAX_FRAME).map_err(|error| error.to_string())?;
        read_frame::<_, Signature>(&mut stream, DEFAULT_MAX_FRAME)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "the signer closed the connection".to_owned())?
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in for IMDS that answers the token, role and credentials requests in turn.
    fn fake_imds(answers: Vec<(&'static str, String)>) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for (expected, body) in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = [0_u8; 1024];
                let length = stream.read(&mut request).unwrap();
                let request = String::from_utf8_lossy(&request[..length]).into_owned();
                assert!(request.starts_with(expected), "{request}");
                if !expected.starts_with("PUT") {
                    assert!(request.contains("X-aws-ec2-metadata-token: token\r\n"));
                }
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        address
    }

    #[test]
    fn reads_the_role_credentials_from_imds_with_a_token() {
        let address = fake_imds(vec![
            ("PUT /latest/api/token ", "token".into()),
            ("GET /latest/meta-data/iam/security-credentials/ ", "zkvm-tee-host\n".into()),
            (
                "GET /latest/meta-data/iam/security-credentials/zkvm-tee-host ",
                r#"{"Code":"Success","AccessKeyId":"ASIA","SecretAccessKey":"secret","Token":"session"}"#
                    .into(),
            ),
        ]);
        let credentials = instance_credentials_from(address).unwrap();
        assert_eq!(
            (
                credentials.access_key_id.as_str(),
                credentials.secret_access_key.as_str(),
                credentials.session_token.as_deref()
            ),
            ("ASIA", "secret", Some("session"))
        );
    }

    #[test]
    fn signs_only_the_enclave_requests_on_its_key() {
        let credentials = Credentials {
            access_key_id: "AKIDEXAMPLE".into(),
            secret_access_key: "secret".into(),
            session_token: None,
        };
        let arn = KeyArn::parse("arn:aws:kms:us-east-1:123456789012:key/1234abcd").unwrap();
        let other = "arn:aws:kms:us-east-1:123456789012:key/other";
        let raw = |operation: &str, region: &str, body: &str| KmsRequest {
            operation: operation.into(),
            region: region.into(),
            body: body.as_bytes().to_vec(),
        };
        let request = |operation: &str, body: &serde_json::Value| {
            raw(operation, "us-east-1", &body.to_string())
        };
        let key = arn.as_str();
        let recipient = serde_json::json!({
            "KeyEncryptionAlgorithm": "RSAES_OAEP_SHA_256",
            "AttestationDocument": "ZG9j",
        });
        // The four requests of an enclave, as it makes them.
        let made = [
            request("DescribeKey", &serde_json::json!({"KeyId": key})),
            request(
                "GetKeyPolicy",
                &serde_json::json!({"KeyId": key, "PolicyName": "default"}),
            ),
            request(
                "GenerateDataKey",
                &serde_json::json!({"KeyId": key, "KeySpec": "AES_256", "Recipient": recipient}),
            ),
            request(
                "Decrypt",
                &serde_json::json!({"KeyId": key, "CiphertextBlob": "Y3Q=", "Recipient": recipient}),
            ),
        ];
        for request in &made {
            assert!(sign(&credentials, &arn, request).is_ok(), "{request:?}");
        }
        let decrypt = |body: serde_json::Value| request("Decrypt", &body);
        for refused in [
            request("PutKeyPolicy", &serde_json::json!({"KeyId": key})),
            request("ScheduleKeyDeletion", &serde_json::json!({"KeyId": key})),
            raw(
                "DescribeKey",
                "us-east-2",
                &format!(r#"{{"KeyId": "{key}"}}"#),
            ),
            request("DescribeKey", &serde_json::json!({"KeyId": other})),
            // Another key in a repeated field, which another reader may take.
            raw(
                "Decrypt",
                "us-east-1",
                &format!(
                    r#"{{"KeyId": "{other}", "CiphertextBlob": "Y3Q=", "Recipient": {recipient}, "KeyId": "{key}"}}"#
                ),
            ),
            // A data key in the clear, or of another form.
            decrypt(serde_json::json!({"KeyId": key, "CiphertextBlob": "Y3Q="})),
            request(
                "GenerateDataKey",
                &serde_json::json!({"KeyId": key, "KeySpec": "AES_128", "Recipient": recipient}),
            ),
            decrypt(serde_json::json!({
                "KeyId": key,
                "CiphertextBlob": "Y3Q=",
                "Recipient": {"KeyEncryptionAlgorithm": "RSAES_OAEP_SHA_1", "AttestationDocument": "ZG9j"},
            })),
            // Anything more than the enclave sends.
            decrypt(serde_json::json!({
                "KeyId": key,
                "CiphertextBlob": "Y3Q=",
                "Recipient": recipient,
                "GrantTokens": ["t"],
            })),
            request(
                "GetKeyPolicy",
                &serde_json::json!({"KeyId": key, "PolicyName": "other"}),
            ),
        ] {
            assert!(sign(&credentials, &arn, &refused).is_err(), "{refused:?}");
        }
    }
}
