//! KMS sealing from the host: signing the enclave's KMS requests with the host's AWS
//! credentials, for one account and region, here or in a separate signing process. On EC2 the
//! credentials are the instance role's, from IMDS.
use serde_json::Value;
use std::{
    fmt::Write as _,
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, ToSocketAddrs},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zkvm_tee_kms::{
    KeyArn, Location, Operation,
    json::parse_unique,
    policy::{KEY_TAG, data_key_context, described_signer, sealing_policy_pcrs},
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

/// The AWS account of the instance's IAM role, from IMDS (version 2): that of its instance
/// profile. A sealing key's policy names the account, so the host does not ask its user for it.
/// # Errors
/// No IMDS, or no role.
pub fn instance_account() -> Result<String, String> {
    instance_account_from(IMDS)
}

fn instance_account_from(address: SocketAddr) -> Result<String, String> {
    let token = imds(
        address,
        "PUT",
        "/latest/api/token",
        Some(("X-aws-ec2-metadata-token-ttl-seconds", "60")),
    )?;
    let header = Some(("X-aws-ec2-metadata-token", token.trim()));
    let info = imds(address, "GET", "/latest/meta-data/iam/info", header)
        .map_err(|_| "the instance has no IAM role".to_owned())?;
    let info: Value = serde_json::from_str(&info).map_err(|error| error.to_string())?;
    info["InstanceProfileArn"]
        .as_str()
        .and_then(|arn| arn.split(':').nth(4))
        .filter(|account| account.len() == 12 && account.bytes().all(|b| b.is_ascii_digit()))
        .map(str::to_owned)
        .ok_or_else(|| "the instance's role names no account".to_owned())
}

/// The answer of a signing process: the signed headers, or why it refused.
pub type Signature = Result<Vec<(String, String)>, String>;

/// Something that signs an enclave's KMS requests.
pub type Signing = Box<dyn FnMut(&KmsRequest) -> Signature>;

/// Whose enclave a request is for. The credentials sign for that enclave, whoever sent the
/// request: it alone uses the key that is created, or reads the data key that KMS answers with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    /// The creation of a KMS key: the PCR0–2 that the key's sealing policy names, those of the
    /// image whose enclaves alone obtain the key's data keys.
    Image([[u8; 48]; 3]),
    /// A data key: the recipient's attestation document, in base64 as the request carries it.
    /// KMS encrypts its answer to the key in that document, whatever the enclave.
    Recipient(String),
}

/// Sign `request` if it is one an enclave makes in `location`, for an enclave that `allow`
/// allows: `CreateKey`, for a sealing key with an enclave's key policy for that account, or
/// `GenerateDataKey` or `Decrypt`, of a data key for sealing, on a key of that account and
/// region and for a recipient. Any other request is refused, whatever the credentials allow.
///
/// `allow` says whose enclaves the credentials serve, from the [`Subject`] of the request: it
/// is to verify a recipient's document and to allow the images that the holder of the
/// credentials named. Allowing every document would open, for an enclave of the sender's
/// making, the data keys of every KMS key that the credentials may use. The headers come with
/// what `allow` returned.
/// # Errors
/// The request is not one of those, `allow` refuses it, or the clock is before 1970.
pub fn sign<T>(
    credentials: &Credentials,
    location: &Location,
    request: &KmsRequest,
    allow: impl FnOnce(&Subject) -> Result<T, String>,
) -> Result<(Vec<(String, String)>, T), String> {
    let operation = Operation::from_name(&request.operation)
        .ok_or_else(|| format!("{:?} is not an operation of an enclave", request.operation))?;
    if request.region != location.region() {
        return Err(format!("{:?} is not the signer's region", request.region));
    }
    let body = parse_unique(&request.body).map_err(|error| error.to_string())?;
    let allowed = allow(&subject(operation, &body, location)?)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_secs();
    let headers = kms_headers(
        credentials,
        location.region(),
        operation,
        &request.body,
        now,
    );
    Ok((headers, allowed))
}

/// What an enclave fixes in the `CreateKey` of its sealing key, besides the key policy and the
/// description.
fn new_key_fields() -> [(&'static str, Value); 6] {
    [
        ("BypassPolicyLockoutSafetyCheck", Value::Bool(true)),
        ("KeySpec", "SYMMETRIC_DEFAULT".into()),
        ("KeyUsage", "ENCRYPT_DECRYPT".into()),
        ("Origin", "AWS_KMS".into()),
        ("MultiRegion", Value::Bool(false)),
        (
            "Tags",
            serde_json::json!([{"TagKey": KEY_TAG.0, "TagValue": KEY_TAG.1}]),
        ),
    ]
}

/// Whose enclave `body` is for, if it is, field for field, the request that an enclave makes
/// for `operation` in `location`. A key with another policy, a body with another key in a
/// second field, a data key of another use, or one without a recipient, could do on other
/// keys, or in the clear, what the credentials allow.
fn subject(operation: Operation, body: &Value, location: &Location) -> Result<Subject, String> {
    let fields = body.as_object().ok_or("the body is not an object")?;
    let names: &[&str] = match operation {
        Operation::CreateKey => &[
            "Policy",
            "BypassPolicyLockoutSafetyCheck",
            "KeySpec",
            "KeyUsage",
            "Origin",
            "MultiRegion",
            "Description",
            "Tags",
        ],
        Operation::GenerateDataKey => &["KeyId", "KeySpec", "EncryptionContext", "Recipient"],
        Operation::Decrypt => &["KeyId", "CiphertextBlob", "EncryptionContext", "Recipient"],
    };
    if fields.len() != names.len() || !names.iter().all(|name| fields.contains_key(*name)) {
        return Err(format!("{} takes only {names:?}", operation.name()));
    }
    if operation == Operation::CreateKey {
        for (name, value) in new_key_fields() {
            if fields[name] != value {
                return Err(format!("CreateKey takes only {name} {value}"));
            }
        }
        // The description names the signing key that the KMS key is for, to whoever retires it.
        if fields["Description"]
            .as_str()
            .and_then(described_signer)
            .is_none()
        {
            return Err("the description is not a sealing key's".into());
        }
        let policy = fields["Policy"]
            .as_str()
            .ok_or("the key policy is not a string")?;
        return sealing_policy_pcrs(policy, location.account())
            .map(Subject::Image)
            .map_err(|error| error.to_string());
    }
    let key = fields["KeyId"]
        .as_str()
        .and_then(|arn| KeyArn::parse(arn).ok());
    if key.as_ref().map(KeyArn::location) != Some(location) {
        return Err("the request is not for a key of the signer's account and region".into());
    }
    if operation == Operation::GenerateDataKey && fields["KeySpec"] != "AES_256" {
        return Err("GenerateDataKey takes only KeySpec AES_256".into());
    }
    if operation == Operation::Decrypt && !fields["CiphertextBlob"].is_string() {
        return Err("the ciphertext is not a string".into());
    }
    if fields["EncryptionContext"] != data_key_context() {
        return Err("the data key is not one for sealing, by its encryption context".into());
    }
    let recipient = fields["Recipient"]
        .as_object()
        .ok_or("the recipient is not an object")?;
    let algorithm = recipient
        .get("KeyEncryptionAlgorithm")
        .and_then(Value::as_str);
    let document = recipient.get("AttestationDocument").and_then(Value::as_str);
    match (recipient.len(), algorithm, document) {
        (2, Some("RSAES_OAEP_SHA_256"), Some(document)) => {
            Ok(Subject::Recipient(document.to_owned()))
        }
        _ => Err("the recipient is not an attested RSA key".into()),
    }
}

/// Serve `sign` over TCP, which signs for `location` as [`sign`] does: first a frame with the
/// account and the region, then a frame with a [`KmsRequest`] in, a [`Signature`] out. Run it
/// where the credentials are, and reach it from the parent instance through a tunnel.
/// # Errors
/// The listener fails.
pub fn serve_signer(
    listener: &TcpListener,
    location: &Location,
    mut sign: impl FnMut(&KmsRequest) -> Signature,
) -> io::Result<()> {
    let place = (location.account(), location.region());
    for stream in listener.incoming() {
        let mut stream = stream?;
        if write_frame(&mut stream, &place, DEFAULT_MAX_FRAME).is_err() {
            continue;
        }
        while let Ok(Some(request)) = read_frame::<_, KmsRequest>(&mut stream, DEFAULT_MAX_FRAME) {
            let signature = sign(&request);
            if write_frame(&mut stream, &signature, DEFAULT_MAX_FRAME).is_err() {
                break;
            }
        }
    }
    Ok(())
}

/// A signer that asks a [`serve_signer`] process, and the account and region that the process
/// signs for.
/// # Errors
/// It cannot be reached, or does not say where it signs.
pub fn remote_signer(
    address: impl ToSocketAddrs,
) -> io::Result<(Location, impl FnMut(&KmsRequest) -> Signature)> {
    let mut stream = TcpStream::connect(address)?;
    let (account, region) = read_frame::<_, (String, String)>(&mut stream, DEFAULT_MAX_FRAME)
        .map_err(|error| io::Error::other(error.to_string()))?
        .ok_or_else(|| io::Error::other("the signer closed the connection"))?;
    let location =
        Location::new(&account, &region).map_err(|error| io::Error::other(error.to_string()))?;
    Ok((location, move |request: &KmsRequest| {
        write_frame(&mut stream, request, DEFAULT_MAX_FRAME).map_err(|error| error.to_string())?;
        read_frame::<_, Signature>(&mut stream, DEFAULT_MAX_FRAME)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "the signer closed the connection".to_owned())?
    }))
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
    fn reads_the_roles_account_from_imds() {
        let info = |arn: &str| {
            vec![
                ("PUT /latest/api/token ", "token".to_owned()),
                (
                    "GET /latest/meta-data/iam/info ",
                    format!(r#"{{"Code":"Success","InstanceProfileArn":"{arn}"}}"#),
                ),
            ]
        };
        let profile = "arn:aws:iam::123456789012:instance-profile/zkvm-tee-host";
        assert_eq!(
            instance_account_from(fake_imds(info(profile))).as_deref(),
            Ok("123456789012")
        );
        assert!(instance_account_from(fake_imds(info("zkvm-tee-host"))).is_err());
    }

    #[test]
    fn a_signer_says_where_it_signs() {
        let credentials = Credentials {
            access_key_id: "AKIDEXAMPLE".into(),
            secret_access_key: "secret".into(),
            session_token: None,
        };
        let location = Location::new("123456789012", "us-east-1").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let serving = location.clone();
        std::thread::spawn(move || {
            serve_signer(&listener, &serving, |request| {
                sign(&credentials, &serving, request, |_| Ok(())).map(|(headers, ())| headers)
            })
        });
        let (told, mut sign) = remote_signer(address).unwrap();
        assert_eq!(told, location);
        // It refuses what is not an enclave's request, and stays for the next one.
        let other = KmsRequest {
            operation: "ScheduleKeyDeletion".into(),
            region: "us-east-1".into(),
            body: b"{}".to_vec(),
        };
        assert!(sign(&other).is_err());
        assert!(sign(&other).is_err());
    }

    const KEY: &str = "arn:aws:kms:us-east-1:123456789012:key/1234abcd";

    fn raw(operation: &str, region: &str, body: &str) -> KmsRequest {
        KmsRequest {
            operation: operation.into(),
            region: region.into(),
            body: body.as_bytes().to_vec(),
        }
    }

    fn request(operation: &str, body: &Value) -> KmsRequest {
        raw(operation, "us-east-1", &body.to_string())
    }

    fn recipient() -> Value {
        serde_json::json!({
            "KeyEncryptionAlgorithm": "RSAES_OAEP_SHA_256",
            "AttestationDocument": "ZG9j",
        })
    }

    /// What the signer of the account 123456789012 in us-east-1 answers to `request`, for the
    /// enclaves that `allow` allows.
    fn signed<T>(
        request: &KmsRequest,
        allow: impl FnOnce(&Subject) -> Result<T, String>,
    ) -> Result<(Vec<(String, String)>, T), String> {
        let credentials = Credentials {
            access_key_id: "AKIDEXAMPLE".into(),
            secret_access_key: "secret".into(),
            session_token: None,
        };
        let location = Location::new("123456789012", "us-east-1").unwrap();
        sign(&credentials, &location, request, allow)
    }

    /// Whether that signer signs `request`, whatever enclave it is for.
    fn signs(request: &KmsRequest) -> bool {
        signed(request, |_| Ok(())).is_ok()
    }

    /// The context of a data key for sealing.
    fn context() -> Value {
        serde_json::json!({"zkvm-tee": "sealing"})
    }

    /// A host that keeps what an enclave asks it to sign, and signs nothing.
    struct Asked(std::sync::mpsc::Sender<KmsRequest>);

    impl zkvm_tee_kms::Signer for Asked {
        fn sign(
            &mut self,
            operation: Operation,
            region: &str,
            body: &[u8],
        ) -> Result<Vec<(String, String)>, String> {
            let request = raw(operation.name(), region, &String::from_utf8_lossy(body));
            self.0.send(request).map_err(|error| error.to_string())?;
            Err("kept".into())
        }
    }

    /// No way to KMS.
    struct Unreachable;

    impl zkvm_tee_kms::Connect for Unreachable {
        type Stream = TcpStream;

        fn connect(&self) -> io::Result<Self::Stream> {
            Err(io::Error::other("no KMS"))
        }
    }

    #[test]
    fn signs_the_requests_that_an_enclaves_kms_client_writes() {
        use zkvm_tee_kms::{
            Kms, Recipient,
            policy::{key_description, key_policy},
        };
        use zkvm_tee_nitro::sim::{Clock, SimulatedNsm};

        let pcrs = SimulatedNsm::pcrs("zkvm-tee-host enclave");
        let platform = SimulatedNsm::new(pcrs, Clock::System);
        // The three requests as the enclave's client writes them: it is given no signature
        // here, and so sends nothing.
        let (asked, requests) = std::sync::mpsc::channel();
        let location = Location::new("123456789012", "us-east-1").unwrap();
        let mut kms = Kms::new(location, Asked(asked), Unreachable);
        let key = KeyArn::parse(KEY).unwrap();
        let recipient = Recipient::new(&platform).unwrap();
        let now_ms = platform.now_ms();
        let policy = key_policy("123456789012", [&pcrs[0], &pcrs[1], &pcrs[2]]);
        let description = key_description(&[0x11; 20]);
        assert!(kms.create_key(&policy, &description, now_ms).is_err());
        assert!(kms.generate_data_key(&key, &recipient, now_ms).is_err());
        assert!(kms.decrypt(&key, b"wrapped", &recipient, now_ms).is_err());
        let requests: Vec<KmsRequest> = requests.try_iter().collect();
        let operations: Vec<&str> = requests
            .iter()
            .map(|request| request.operation.as_str())
            .collect();
        assert_eq!(operations, ["CreateKey", "GenerateDataKey", "Decrypt"]);
        // Each has the form that is signed: the creation for the image of the policy, and a
        // data key for the recipient of the client's document.
        let subjects: Vec<Subject> = requests
            .iter()
            .map(|request| signed(request, |subject| Ok(subject.clone())).unwrap().1)
            .collect();
        assert_eq!(subjects[0], Subject::Image(pcrs));
        assert!(matches!(&subjects[1], Subject::Recipient(document) if !document.is_empty()));
        assert_eq!(subjects[1], subjects[2]);
    }

    #[test]
    fn signs_only_for_an_enclave_that_its_caller_allows() {
        use serde_json::json;
        use zkvm_tee_kms::policy::key_policy;

        let pcrs = [[1; 48], [2; 48], [3; 48]];
        let policy = key_policy("123456789012", [&pcrs[0], &pcrs[1], &pcrs[2]]);
        let create = request(
            "CreateKey",
            &json!({
                "Policy": policy.to_string(),
                "BypassPolicyLockoutSafetyCheck": true,
                "KeySpec": "SYMMETRIC_DEFAULT",
                "KeyUsage": "ENCRYPT_DECRYPT",
                "Origin": "AWS_KMS",
                "MultiRegion": false,
                "Description": "zkvm-tee sealing key of 0x0101010101010101010101010101010101010101",
                "Tags": [{"TagKey": "zkvm-tee", "TagValue": "sealing"}],
            }),
        );
        let data_key = request(
            "GenerateDataKey",
            &json!({
                "KeyId": KEY,
                "KeySpec": "AES_256",
                "EncryptionContext": context(),
                "Recipient": recipient(),
            }),
        );
        let unwrap = request(
            "Decrypt",
            &json!({
                "KeyId": KEY,
                "CiphertextBlob": "Y3Q=",
                "EncryptionContext": context(),
                "Recipient": recipient(),
            }),
        );
        // The creation of a key is for the image of its policy, and a data key for its
        // recipient: the caller is asked about each, and gets its answer back with the headers.
        for (request, subject) in [
            (&create, Subject::Image(pcrs)),
            (&data_key, Subject::Recipient("ZG9j".into())),
            (&unwrap, Subject::Recipient("ZG9j".into())),
        ] {
            let (headers, asked) = signed(request, |subject| Ok(subject.clone())).unwrap();
            assert_eq!(asked, subject);
            assert!(headers.iter().any(|(name, _)| name == "authorization"));
            // Nothing is signed for an enclave that the caller refuses.
            assert_eq!(
                signed(request, |_| Err::<(), _>("another image".into())),
                Err("another image".into())
            );
        }
        // A request that no enclave makes is refused before the caller is asked.
        let other = request("Decrypt", &json!({"KeyId": KEY, "CiphertextBlob": "Y3Q="}));
        assert!(signed(&other, |_| -> Result<(), String> { panic!("asked") }).is_err());
    }

    #[test]
    fn signs_the_creation_of_a_sealing_key_of_its_account_only() {
        use serde_json::json;
        use zkvm_tee_kms::policy::key_policy;

        let policy = key_policy("123456789012", [&[1; 48], &[2; 48], &[3; 48]]);
        let create = |policy: &Value| {
            json!({
                "Policy": policy.to_string(),
                "BypassPolicyLockoutSafetyCheck": true,
                "KeySpec": "SYMMETRIC_DEFAULT",
                "KeyUsage": "ENCRYPT_DECRYPT",
                "Origin": "AWS_KMS",
                "MultiRegion": false,
                "Description": "zkvm-tee sealing key of 0x0101010101010101010101010101010101010101",
                "Tags": [{"TagKey": "zkvm-tee", "TagValue": "sealing"}],
            })
        };
        assert!(signs(&request("CreateKey", &create(&policy))));
        let mut open = policy.clone();
        open["Statement"].as_array_mut().unwrap().pop();
        let elsewhere = key_policy("210987654321", [&[1; 48], &[2; 48], &[3; 48]]);
        let mut replicated = create(&policy);
        replicated["MultiRegion"] = json!(true);
        let mut untagged = create(&policy);
        untagged["Tags"] = json!([]);
        let mut checked = create(&policy);
        checked["BypassPolicyLockoutSafetyCheck"] = json!(false);
        let mut described = create(&policy);
        described["Description"] = json!(1);
        let mut of_another_form = create(&policy);
        of_another_form["Description"] =
            json!("zkvm-tee sealing key of 0x0101010101010101010101010101010101010101, kept");
        let mut in_capitals = create(&policy);
        in_capitals["Description"] =
            json!("zkvm-tee sealing key of 0xABABABABABABABABABABABABABABABABABABABAB");
        for refused in [
            // A new key with another policy, for another account, of several regions, without
            // the tag, whose policy could be changed, or that names no signing key as an
            // enclave names it.
            request("CreateKey", &create(&open)),
            request("CreateKey", &create(&elsewhere)),
            request("CreateKey", &replicated),
            request("CreateKey", &untagged),
            request("CreateKey", &checked),
            request("CreateKey", &described),
            request("CreateKey", &of_another_form),
            request("CreateKey", &in_capitals),
            raw("CreateKey", "us-east-2", &create(&policy).to_string()),
            // What no enclave asks for.
            request("PutKeyPolicy", &json!({"KeyId": KEY})),
            request("ScheduleKeyDeletion", &json!({"KeyId": KEY})),
            request("DescribeKey", &json!({"KeyId": KEY})),
            request("TagResource", &json!({"KeyId": KEY, "Tags": []})),
        ] {
            assert!(!signs(&refused), "{refused:?}");
        }
    }

    #[test]
    fn signs_a_data_key_only_as_an_enclave_asks_for_it_in_its_account_and_region() {
        use serde_json::json;

        let recipient = recipient();
        let other = "arn:aws:kms:us-east-1:123456789012:key/other";
        let unwrap = |key: &str| {
            json!({
                "KeyId": key,
                "CiphertextBlob": "Y3Q=",
                "EncryptionContext": context(),
                "Recipient": recipient,
            })
        };
        let generate = |context: Value| {
            json!({
                "KeyId": KEY,
                "KeySpec": "AES_256",
                "EncryptionContext": context,
                "Recipient": recipient,
            })
        };
        for made in [
            request("GenerateDataKey", &generate(context())),
            request("Decrypt", &unwrap(KEY)),
            request("Decrypt", &unwrap(other)),
        ] {
            assert!(signs(&made), "{made:?}");
        }
        let decrypt = |body: Value| request("Decrypt", &body);
        for refused in [
            // Another region, and keys of another region or account, or by an alias.
            raw("Decrypt", "us-east-2", &unwrap(KEY).to_string()),
            decrypt(unwrap("arn:aws:kms:us-east-2:123456789012:key/1234abcd")),
            decrypt(unwrap("arn:aws:kms:us-east-1:210987654321:key/1234abcd")),
            decrypt(unwrap("arn:aws:kms:us-east-1:123456789012:alias/sealing")),
            // Another key in a repeated field, which another reader may take.
            raw(
                "Decrypt",
                "us-east-1",
                &format!(
                    r#"{{"KeyId": "{other}", "CiphertextBlob": "Y3Q=", "EncryptionContext": {}, "Recipient": {recipient}, "KeyId": "{KEY}"}}"#,
                    context()
                ),
            ),
            // A data key in the clear, or of another form.
            decrypt(
                json!({"KeyId": KEY, "CiphertextBlob": "Y3Q=", "EncryptionContext": context()}),
            ),
            request(
                "GenerateDataKey",
                &json!({
                    "KeyId": KEY,
                    "KeySpec": "AES_128",
                    "EncryptionContext": context(),
                    "Recipient": recipient,
                }),
            ),
            decrypt(json!({
                "KeyId": KEY,
                "CiphertextBlob": "Y3Q=",
                "EncryptionContext": context(),
                "Recipient": {"KeyEncryptionAlgorithm": "RSAES_OAEP_SHA_1", "AttestationDocument": "ZG9j"},
            })),
            // A data key of another use: with no encryption context, with another, or with
            // more than the one for sealing.
            decrypt(json!({"KeyId": KEY, "CiphertextBlob": "Y3Q=", "Recipient": recipient})),
            request("GenerateDataKey", &generate(json!({}))),
            request("GenerateDataKey", &generate(json!({"zkvm-tee": "other"}))),
            request(
                "GenerateDataKey",
                &generate(json!({"zkvm-tee": "sealing", "purpose": "other"})),
            ),
            // Anything more than the enclave sends.
            decrypt(json!({
                "KeyId": KEY,
                "CiphertextBlob": "Y3Q=",
                "EncryptionContext": context(),
                "Recipient": recipient,
                "GrantTokens": ["t"],
            })),
        ] {
            assert!(!signs(&refused), "{refused:?}");
        }
    }
}
