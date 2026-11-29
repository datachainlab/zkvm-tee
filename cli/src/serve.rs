//! `zkvm-tee nitro serve`: the host server in front of one enclave, on axum and tokio.
//!
//! It holds what the enclave leaves to the host: the enclave's identity (the generation document
//! of its `Init`), the programs it runs and the limits of a program it does not vouch for, how
//! many executions run at once, and who may ask. Clients reach it over HTTP; the enclave's port
//! stays private, and `Init` and KMS never reach the API. The host is not trusted: a client
//! checks each receipt against the registry's key, so the server can only fail or refuse.
//!
//! `docs/NITRO.md`, "Host server", describes its routes, their answers and their errors.
use crate::{
    Zkvm,
    nitro::{
        Client, Job, Sp1Client, image_policy, measurement_digest, read, read_sealed, report_risc0,
        report_sp1,
    },
    now_ms,
    output::Output,
    sealing::{Began, KmsOpts},
    verifiers,
};
use anyhow::{Context as _, Result, bail, ensure};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use clap::Args;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing::{info, warn};
use zkvm_tee_host::ClientError;
use zkvm_tee_protocol::{ErrorCode, StatusInfo};
use zkvm_tee_types::{Address, Evidence, MeasurementDigest, PlatformKind};

/// How often the server checks that the enclave answers, for `GET /health`.
const HEALTH_INTERVAL: Duration = Duration::from_secs(5);
/// How long the enclave has to answer a check.
const HEALTH_TIMEOUT: Duration = Duration::from_secs(5);
/// How long an answer counts: a check can hang past its timeout, as a connection that does not
/// complete does, and answers nothing meanwhile.
const HEALTH_STALE: Duration = Duration::from_secs(15);

#[derive(Debug, Args)]
pub struct Serve {
    /// The enclave: HOST:PORT, or vsock:CID:PORT from its parent instance.
    pub address: String,
    /// The enclave's zkVM.
    #[arg(long, value_enum)]
    pub zkvm: Zkvm,
    /// Serve only an enclave whose generation document verifies and names this measurement
    /// digest.
    #[arg(long, value_parser = measurement_digest)]
    pub measurement: MeasurementDigest,
    /// The programs to run, and the limits of a program in a request (JSON; see
    /// `docs/NITRO.md`, "Host server").
    #[arg(long, value_name = "FILE")]
    pub programs: PathBuf,
    /// The enclave's generation document: the server boots a waiting enclave and writes it
    /// here, or reads it here for an enclave that runs already.
    #[arg(long, value_name = "FILE")]
    pub document: PathBuf,
    #[arg(long, default_value = "127.0.0.1:8080")]
    pub listen: SocketAddr,
    /// Executions at once; a request beyond them is answered 503 at once. Size the enclave
    /// for them.
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    pub max_concurrent: u32,
    /// Bearer tokens that a request must present, one per line. Without them, the server
    /// listens on a loopback address only, and takes only requests addressed to a loopback name.
    #[arg(long, value_name = "FILE")]
    pub token_file: Option<PathBuf>,
    /// Bytes of a request body.
    #[arg(long, default_value_t = 64 << 20)]
    pub max_body_bytes: usize,
    /// An origin that browsers may call the API from (CORS); repeat for more.
    #[arg(long, value_name = "ORIGIN")]
    pub cors_allow_origin: Vec<String>,
    /// The enclave is simulated: verify its document under the simulation root.
    #[arg(long)]
    pub simulation: bool,
    #[command(flatten)]
    pub sealing: KmsOpts,
}

impl Serve {
    /// # Errors
    /// The configuration, the enclave's boot or identity, or the listener failed.
    pub fn run(self) -> Result<()> {
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "info".into()),
            )
            .with_writer(std::io::stderr)
            .init();
        let programs = Programs::load(&self.programs)?;
        let tokens = match &self.token_file {
            Some(file) => tokens(file)?,
            None => Vec::new(),
        };
        ensure!(
            !tokens.is_empty() || self.listen.ip().is_loopback(),
            "without --token-file the server listens on a loopback address only, not {}",
            self.listen
        );
        let document = self.boot_or_load()?;
        let identity = self.admit(document)?;
        info!(
            measurement = %identity.measurement, signer = %identity.signer_hex(),
            "the enclave is admitted"
        );
        let cors = cors(&self.cors_allow_origin)?;
        let state = Arc::new(AppState {
            backend: Arc::new(Enclave {
                address: self.address.clone(),
                zkvm: self.zkvm,
                signer: identity.signer,
            }),
            identity,
            programs,
            slots: Arc::new(Semaphore::new(self.max_concurrent as usize)),
            max_concurrent: self.max_concurrent,
            tokens,
            healthy: AtomicBool::new(true),
            answered: Mutex::new(Instant::now()),
        });
        let app = router(state.clone(), self.max_body_bytes, cors);
        let listen = self.listen;
        let serve = async move {
            // The first request finds the enclave's state known.
            state.check_health().await;
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(HEALTH_INTERVAL).await;
                    state.check_health().await;
                }
            });
            let listener = tokio::net::TcpListener::bind(listen).await?;
            info!("listening on {}", listener.local_addr()?);
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = tokio::signal::ctrl_c().await;
                })
                .await?;
            Ok(())
        };
        // With `ethereum`, the CLI runs in a runtime already.
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => tokio::task::block_in_place(|| runtime.block_on(serve)),
            Err(_) => tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()?
                .block_on(serve),
        }
    }

    /// Boot the enclave if it waits for `Init`, and keep its generation document; or, if it runs
    /// already, the document kept from its boot.
    fn boot_or_load(&self) -> Result<Evidence> {
        self.sealing.check_document(&self.document)?;
        // Before the enclave says anything, its status included.
        let began = Began::now()?;
        let mut client = Client::open(&self.address)?;
        match client.status() {
            Ok(_) => self.kept(now_ms()?),
            Err(ClientError::Enclave(report)) if report.message.contains("waits for Init") => {
                let mut out = Output::new(false);
                let document = match &self.sealing.kms {
                    Some(region) => self.sealing.init(
                        &self.address,
                        &mut client,
                        region,
                        self.measurement,
                        began,
                        &mut out,
                    )?,
                    None => client.init()?,
                };
                crate::files::write_replacing(&self.document, &document.document)?
                    .warn("the generation document", &self.document);
                info!(
                    "booted the enclave; its generation document is in {}",
                    self.document.display()
                );
                Ok(document)
            }
            Err(error) => Err(error.into()),
        }
    }

    /// The generation document of a running enclave: `--document`, or the one in `--sealed`.
    fn kept(&self, now_ms: u64) -> Result<Evidence> {
        let kept = self.document.try_exists()?;
        if kept && self.sealing.restore_signer.is_none() {
            return Ok(Evidence {
                kind: PlatformKind::Nitro,
                document: read(&self.document)?,
            });
        }
        let Some(file) = self.sealing.sealed.as_deref() else {
            bail!(
                "the enclave runs, and {} does not exist: give the generation document of its \
                 Init, or restart the enclave",
                self.document.display()
            );
        };
        let document = read_sealed(file)?.document;
        self.sealing
            .check_restore(&document, self.measurement, now_ms)?;
        if kept {
            ensure!(
                read(&self.document)? == document.document,
                "--document differs from the generation document in --sealed"
            );
        } else {
            crate::files::write_replacing(&self.document, &document.document)?
                .warn("the generation document", &self.document);
        }
        Ok(document)
    }

    /// The identity the document attests, if it names `--measurement`. Its age is the
    /// registry's to judge.
    fn admit(&self, document: Evidence) -> Result<Identity> {
        let signer = image_policy(self.measurement)
            .admit(&verifiers(self.simulation), &document, now_ms()?)
            .context("the enclave's generation document is not admitted")?;
        Ok(Identity {
            measurement: signer.measurement.to_string(),
            signer: signer.address,
            kms_sealed: signer.kms_sealed,
            issued_at_ms: signer.issued_at_ms,
            document,
        })
    }
}

/// The admitted enclave, as `GET /v1/identity` gives it.
struct Identity {
    measurement: String,
    signer: Address,
    /// The enclave sealed the key with AWS KMS, as the document says.
    kms_sealed: bool,
    issued_at_ms: u64,
    document: Evidence,
}

impl Identity {
    fn signer_hex(&self) -> String {
        format!("0x{}", hex::encode(self.signer))
    }
}

fn tokens(file: &Path) -> Result<Vec<Vec<u8>>> {
    let tokens: Vec<Vec<u8>> = fs::read_to_string(file)
        .with_context(|| format!("read {}", file.display()))?
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect();
    ensure!(!tokens.is_empty(), "{} holds no token", file.display());
    Ok(tokens)
}

fn cors(origins: &[String]) -> Result<Option<CorsLayer>> {
    if origins.is_empty() {
        return Ok(None);
    }
    let origins = origins
        .iter()
        .map(|origin| HeaderValue::from_str(origin).with_context(|| format!("origin {origin}")))
        .collect::<Result<Vec<_>>>()?;
    Ok(Some(
        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods([Method::GET, Method::POST])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]),
    ))
}

/// The limits the server gives an execution: the worker's data limit and the zkVM's execution
/// limit. `max_cycles` bounds RISC Zero user cycles or SP1 instructions, including unconstrained
/// execution. A client cannot raise them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Limits {
    #[serde(default)]
    pub max_data_bytes: Option<u64>,
    #[serde(default)]
    pub max_cycles: Option<u64>,
}

/// The programs file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProgramsFile {
    programs: Vec<ProgramEntry>,
    /// Present: a request may carry its own ELF, run under these limits, both required.
    #[serde(default)]
    untrusted: Option<UntrustedLimits>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProgramEntry {
    name: String,
    /// The ELF, relative to the programs file.
    elf: PathBuf,
    #[serde(flatten)]
    limits: Limits,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UntrustedLimits {
    max_data_bytes: u64,
    max_cycles: u64,
}

/// The programs the server runs.
pub(crate) struct Programs {
    named: BTreeMap<String, (Arc<[u8]>, Limits)>,
    untrusted: Option<Limits>,
}

impl Programs {
    fn load(file: &Path) -> Result<Self> {
        let parsed: ProgramsFile = serde_json::from_slice(&read(file)?)
            .with_context(|| format!("{} is not a programs file", file.display()))?;
        Self::from_file(parsed, file.parent().unwrap_or(Path::new(".")))
    }

    fn from_file(parsed: ProgramsFile, base: &Path) -> Result<Self> {
        let mut named = BTreeMap::new();
        for entry in parsed.programs {
            let elf: Arc<[u8]> = read(&base.join(&entry.elf))?.into();
            ensure!(
                named
                    .insert(entry.name.clone(), (elf, entry.limits))
                    .is_none(),
                "the program {} is named twice",
                entry.name
            );
        }
        Ok(Self {
            named,
            untrusted: parsed.untrusted.map(|limits| Limits {
                max_data_bytes: Some(limits.max_data_bytes),
                max_cycles: Some(limits.max_cycles),
            }),
        })
    }

    /// The ELF, its label and its limits.
    fn resolve(&self, program: &ProgramRef) -> Result<(String, Arc<[u8]>, Limits), ApiError> {
        match program {
            ProgramRef::Name(name) => self
                .named
                .get(name)
                .map(|(elf, limits)| (name.clone(), elf.clone(), *limits))
                .ok_or_else(|| ApiError::BadRequest(format!("no program named {name}"))),
            ProgramRef::Elf { elf } => {
                let limits = self.untrusted.ok_or_else(|| {
                    ApiError::BadRequest("this server runs only its named programs".into())
                })?;
                Ok(("untrusted".into(), decode(elf, "elf")?.into(), limits))
            }
        }
    }
}

/// A request's program: a name in the programs file, or its own ELF.
#[derive(Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum ProgramRef {
    Name(String),
    Elf { elf: String },
}

/// The body of `POST /v1/attest`. Binary fields are base64.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AttestBody {
    program: ProgramRef,
    /// RISC Zero: at most one standard input; SP1: one buffer per `sp1_zkvm::io::read`.
    #[serde(default)]
    stdin: Vec<String>,
    /// RISC Zero's arguments and environment.
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env: Vec<(String, String)>,
    /// Peer claims, as `nitro attest --peer-claim` writes them.
    #[serde(default)]
    peers: Vec<String>,
    /// Answer with the claim document and the peer claim, for a parent elsewhere.
    #[serde(default)]
    claim_document: bool,
}

/// What answers the server's requests: the enclave, or a test's stand-in.
pub(crate) trait Backend: Send + Sync + 'static {
    /// # Errors
    /// The enclave failed or refused.
    fn status(&self) -> Result<StatusInfo, ApiError>;
    /// Whether the enclave answers its status within [`HEALTH_TIMEOUT`].
    /// # Errors
    /// The enclave does not answer, or refuses.
    fn check_health(&self) -> Result<(), ApiError>;
    /// Run an execution that the server allowed, under the limits the server gives it.
    /// # Errors
    /// The execution is not one the enclave's zkVM takes, the enclave failed or refused, or its
    /// receipt is not its admitted key's.
    fn attest(&self, job: Job) -> Result<Value, ApiError>;
}

/// The enclave, reached anew for each request.
struct Enclave {
    address: String,
    zkvm: Zkvm,
    /// The admitted key: every receipt must be its.
    signer: Address,
}

impl Backend for Enclave {
    fn status(&self) -> Result<StatusInfo, ApiError> {
        Ok(Client::open(&self.address)
            .map_err(|error| ApiError::upstream(&error))?
            .status()?)
    }

    fn check_health(&self) -> Result<(), ApiError> {
        Client::open_with_timeout(&self.address, HEALTH_TIMEOUT)
            .map_err(|error| ApiError::upstream(&error))?
            .status()?;
        Ok(())
    }

    fn attest(&self, job: Job) -> Result<Value, ApiError> {
        let mut out = Output::new(true);
        let (claim_document, peer_claim) = match self.zkvm {
            Zkvm::Risc0 => {
                let request = job.risc0().map_err(|error| ApiError::bad(&error))?;
                let attested = Client::open(&self.address)
                    .map_err(|error| ApiError::upstream(&error))?
                    .attest(request)?;
                report_risc0(&attested, Some(self.signer), &mut out)
                    .map_err(|error| ApiError::key(&error))?;
                let peer = attested
                    .peer_claim()
                    .map(|claim| postcard::to_allocvec(&claim));
                (attested.claim_document, peer)
            }
            Zkvm::Sp1 => {
                let request = job.sp1().map_err(|error| ApiError::bad(&error))?;
                let attested = Sp1Client::open(&self.address)
                    .map_err(|error| ApiError::upstream(&error))?
                    .attest(request)?;
                report_sp1(&attested, Some(self.signer), &mut out)
                    .map_err(|error| ApiError::key(&error))?;
                let peer = attested
                    .peer_claim()
                    .map(|claim| postcard::to_allocvec(&claim));
                (attested.claim_document, peer)
            }
        };
        let mut object = out.into_object().unwrap_or_default();
        if let Some(document) = claim_document {
            object.insert(
                "claim_document".into(),
                STANDARD.encode(&document.document).into(),
            );
        }
        if let Some(peer) = peer_claim {
            let peer = peer.map_err(|error| ApiError::Internal(error.to_string()))?;
            object.insert("peer_claim".into(), STANDARD.encode(peer).into());
        }
        Ok(Value::Object(object))
    }
}

struct AppState {
    backend: Arc<dyn Backend>,
    identity: Identity,
    programs: Programs,
    slots: Arc<Semaphore>,
    max_concurrent: u32,
    tokens: Vec<Vec<u8>>,
    /// Whether the enclave answered the last check. It starts true: the enclave has just answered
    /// the server that admitted it.
    healthy: AtomicBool,
    /// When the enclave last answered a check. The answer counts for [`HEALTH_STALE`].
    answered: Mutex<Instant>,
}

impl AppState {
    /// Ask the enclave whether it answers, for `GET /health`. That route takes no token, so its
    /// requests read this answer and never reach the enclave, whose connections are limited.
    async fn check_health(&self) {
        let backend = self.backend.clone();
        let problem = match tokio::task::spawn_blocking(move || backend.check_health()).await {
            Ok(Ok(())) => None,
            Ok(Err(error)) => Some(format!("{error:?}")),
            Err(error) => Some(error.to_string()),
        };
        let healthy = problem.is_none();
        if healthy {
            *self.answered.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
        }
        if self.healthy.swap(healthy, Ordering::Relaxed) != healthy {
            if let Some(problem) = problem {
                warn!(problem, "the enclave does not answer");
            } else {
                info!("the enclave answers");
            }
        }
    }
}

fn router(state: Arc<AppState>, max_body_bytes: usize, cors: Option<CorsLayer>) -> Router {
    let api = Router::new()
        .route("/v1/identity", get(identity))
        .route("/v1/status", get(status))
        .route("/v1/attest", post(attest))
        .route_layer(middleware::from_fn_with_state(state.clone(), authorize))
        .with_state(state.clone());
    let app = Router::new()
        .route("/health", get(health))
        .with_state(state)
        .merge(api)
        .layer(DefaultBodyLimit::max(max_body_bytes))
        .layer(TraceLayer::new_for_http());
    match cors {
        Some(cors) => app.layer(cors),
        None => app,
    }
}

async fn health(State(state): State<Arc<AppState>>) -> Response {
    let answered = *state
        .answered
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if state.healthy.load(Ordering::Relaxed) && answered.elapsed() <= HEALTH_STALE {
        "ok".into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "the enclave does not answer",
        )
            .into_response()
    }
}

/// Requests need a known bearer token, if the server has any. A server without tokens listens
/// on a loopback address, and takes only requests whose `Host` names a loopback address: a page
/// that a browser on the machine loaded from another name could reach it through DNS rebinding.
async fn authorize(State(state): State<Arc<AppState>>, request: Request, next: Next) -> Response {
    if state.tokens.is_empty() {
        if names_loopback(request.headers()) {
            next.run(request).await
        } else {
            ApiError::Forbidden("a request must name a loopback address in `Host`".into())
                .into_response()
        }
    } else if presents_token(request.headers(), &state.tokens) {
        next.run(request).await
    } else {
        ApiError::Unauthorized.into_response()
    }
}

/// Whether `Host` is `localhost` or a loopback address, with any port.
fn names_loopback(headers: &HeaderMap) -> bool {
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let name = match host.strip_prefix('[') {
        Some(bracketed) => bracketed.split_once(']').map(|(name, _)| name),
        None => Some(host.rsplit_once(':').map_or(host, |(name, _)| name)),
    };
    name.is_some_and(|name| {
        name.eq_ignore_ascii_case("localhost")
            || name.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
    })
}

fn presents_token(headers: &HeaderMap, tokens: &[Vec<u8>]) -> bool {
    let Some(presented) = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
    else {
        return false;
    };
    // Compare with every token, in time that does not depend on where they differ.
    tokens.iter().fold(false, |found, token| {
        let same = token.len() == presented.len()
            && token
                .iter()
                .zip(presented.as_bytes())
                .fold(0, |difference, (a, b)| difference | (a ^ b))
                == 0;
        found | same
    })
}

async fn identity(State(state): State<Arc<AppState>>) -> Json<Value> {
    let identity = &state.identity;
    Json(json!({
        "measurement": identity.measurement,
        "signer": identity.signer_hex(),
        "kms_sealed": identity.kms_sealed,
        "issued_at_ms": identity.issued_at_ms,
        "document": STANDARD.encode(&identity.document.document),
    }))
}

async fn status(State(state): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    let backend = state.backend.clone();
    let enclave = tokio::task::spawn_blocking(move || backend.status())
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))??;
    let running = state.max_concurrent as usize - state.slots.available_permits();
    Ok(Json(json!({
        "enclave": enclave,
        "in_flight": running,
        "max_concurrent": state.max_concurrent,
    })))
}

async fn attest(
    State(state): State<Arc<AppState>>,
    Json(body): Json<AttestBody>,
) -> Result<Json<Value>, ApiError> {
    let (label, elf, limits) = state.programs.resolve(&body.program)?;
    let decode_all = |values: &[String], field: &str| {
        values
            .iter()
            .map(|value| decode(value, field))
            .collect::<Result<Vec<_>, _>>()
    };
    let peers = decode_all(&body.peers, "peers")?
        .into_iter()
        .enumerate()
        .map(|(i, peer)| (format!("peer {i}"), peer))
        .collect();
    let job = Job {
        label,
        elf,
        stdin: decode_all(&body.stdin, "stdin")?,
        args: body.args,
        env: body.env,
        max_data_bytes: limits.max_data_bytes,
        max_cycles: limits.max_cycles,
        peers,
        claim_document: body.claim_document,
    };
    let Ok(slot) = state.slots.clone().try_acquire_owned() else {
        return Err(ApiError::Busy);
    };
    let backend = state.backend.clone();
    let answer = tokio::task::spawn_blocking(move || {
        let _slot = slot;
        backend.attest(job)
    })
    .await
    .map_err(|error| ApiError::Internal(error.to_string()))??;
    Ok(Json(answer))
}

fn decode(value: &str, field: &str) -> Result<Vec<u8>, ApiError> {
    STANDARD
        .decode(value)
        .map_err(|error| ApiError::BadRequest(format!("{field}: not base64: {error}")))
}

/// Why a request failed, as an HTTP status and `{"error": ...}`.
#[derive(Debug)]
pub(crate) enum ApiError {
    /// 400: the request is malformed, or names what the server does not run.
    BadRequest(String),
    /// 401: no known bearer token.
    Unauthorized,
    /// 403: a request that a server without tokens does not take.
    Forbidden(String),
    /// 503: every execution slot of the server or the enclave is busy; retry later.
    Busy,
    /// 422: the enclave refused the request or its execution failed.
    Refused(String),
    /// 502: the enclave could not be reached, or answered with a receipt of another key.
    Upstream(String),
    /// 500.
    Internal(String),
}

impl ApiError {
    fn bad(error: &anyhow::Error) -> Self {
        Self::BadRequest(format!("{error:#}"))
    }

    fn upstream(error: &ClientError) -> Self {
        Self::Upstream(error.to_string())
    }

    fn key(error: &anyhow::Error) -> Self {
        Self::Upstream(format!("the enclave's receipt: {error:#}"))
    }
}

impl From<ClientError> for ApiError {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::Enclave(report) => match report.code {
                ErrorCode::Busy => Self::Busy,
                ErrorCode::Protocol | ErrorCode::Platform | ErrorCode::Internal => {
                    Self::Upstream(report.to_string())
                }
                _ => Self::Refused(report.to_string()),
            },
            other => Self::Upstream(other.to_string()),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "a known bearer token is required".into(),
            ),
            Self::Forbidden(message) => (StatusCode::FORBIDDEN, message),
            Self::Busy => (StatusCode::SERVICE_UNAVAILABLE, "busy: retry later".into()),
            Self::Refused(message) => (StatusCode::UNPROCESSABLE_ENTITY, message),
            Self::Upstream(message) => (StatusCode::BAD_GATEWAY, message),
            Self::Internal(message) => (StatusCode::INTERNAL_SERVER_ERROR, message),
        };
        let mut response = (status, Json(json!({ "error": message }))).into_response();
        if status == StatusCode::SERVICE_UNAVAILABLE {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("1"));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use std::sync::{Mutex, mpsc};
    use tokio::time::timeout;
    use tower::ServiceExt as _;

    /// How long a step of a test may take before it counts as stuck.
    const STUCK: Duration = Duration::from_secs(10);

    #[test]
    fn pinned_restore_requires_sealed_file_even_with_saved_document() {
        use clap::Parser as _;
        let (sealed, signer) = crate::sealing::tests::restore_fixture();
        let line = format!(
            "zkvm-tee nitro serve 127.0.0.1:0 --zkvm risc0 --measurement {} --programs P \
             --document D --kms us-east-1 --sealed F --restore-signer {}",
            signer.measurement,
            hex::encode(signer.address)
        );
        let cli = crate::Cli::try_parse_from(line.split_whitespace()).unwrap();
        let crate::Command::Nitro(crate::nitro::NitroCommand::Serve(mut serve)) = cli.command
        else {
            unreachable!()
        };
        let dir = std::env::temp_dir().join(format!("zkvm-tee-serve-pin-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("sealed.bin");
        serve.sealing.sealed = Some(file.clone());
        serve.document = dir.join("document.cbor");
        let _ = fs::remove_file(&serve.document);
        fs::write(&file, postcard::to_allocvec(&sealed).unwrap()).unwrap();
        let now = signer.issued_at_ms;
        assert_eq!(serve.kept(now).unwrap(), sealed.document);
        assert_eq!(fs::read(&serve.document).unwrap(), sealed.document.document);
        fs::write(&serve.document, b"another document").unwrap();
        assert!(serve.kept(now).is_err());
        fs::write(&serve.document, &sealed.document.document).unwrap();
        fs::remove_file(&file).unwrap();
        assert!(serve.kept(now).is_err());
        fs::remove_file(&serve.document).unwrap();
        fs::write(&file, postcard::to_allocvec(&sealed).unwrap()).unwrap();
        serve.sealing.restore_signer = None;
        serve.measurement = [0; 32].into();
        assert!(serve.kept(now).is_err());
        assert!(!serve.document.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    /// Records each job, and answers it, after `gate` if there is one.
    #[derive(Default)]
    struct Fake {
        jobs: Mutex<Vec<Job>>,
        gate: Option<Mutex<mpsc::Receiver<()>>>,
        /// The enclave does not answer health checks.
        silent: AtomicBool,
    }

    impl Backend for Fake {
        fn status(&self) -> Result<StatusInfo, ApiError> {
            Ok(StatusInfo {
                protocol: 5,
                in_flight: 0,
                capacity: 2,
                attested: 0,
                failed: 0,
                busy: 0,
            })
        }

        fn check_health(&self) -> Result<(), ApiError> {
            if self.silent.load(Ordering::Relaxed) {
                return Err(ApiError::Upstream("silent".into()));
            }
            Ok(())
        }

        fn attest(&self, job: Job) -> Result<Value, ApiError> {
            if let Some(gate) = &self.gate {
                // Until the test opens the gate, by a message or by dropping its sender.
                let _ = gate.lock().unwrap().recv();
            }
            let label = job.label.clone();
            self.jobs.lock().unwrap().push(job);
            Ok(json!({ "claim": label }))
        }
    }

    fn programs(untrusted: bool) -> Programs {
        let mut named = BTreeMap::new();
        let limits = Limits {
            max_data_bytes: Some(1 << 20),
            max_cycles: None,
        };
        named.insert("leaf".to_owned(), (Arc::from(&b"leaf elf"[..]), limits));
        Programs {
            named,
            untrusted: untrusted.then_some(Limits {
                max_data_bytes: Some(2 << 20),
                max_cycles: Some(1000),
            }),
        }
    }

    fn app(backend: Arc<Fake>, untrusted: bool, tokens: &[&str]) -> Router {
        router(state(backend, untrusted, tokens), 1 << 10, None)
    }

    fn state(backend: Arc<Fake>, untrusted: bool, tokens: &[&str]) -> Arc<AppState> {
        Arc::new(app_state(backend, untrusted, tokens))
    }

    fn app_state(backend: Arc<Fake>, untrusted: bool, tokens: &[&str]) -> AppState {
        AppState {
            backend,
            identity: Identity {
                measurement: "ab".repeat(32),
                signer: [7; 20],
                kms_sealed: false,
                issued_at_ms: 1,
                document: Evidence {
                    kind: PlatformKind::Nitro,
                    document: b"document".to_vec(),
                },
            },
            programs: programs(untrusted),
            slots: Arc::new(Semaphore::new(1)),
            max_concurrent: 1,
            tokens: tokens
                .iter()
                .map(|token| token.as_bytes().to_vec())
                .collect(),
            healthy: AtomicBool::new(true),
            answered: Mutex::new(Instant::now()),
        }
    }

    async fn call(app: &Router, request: axum::http::Request<Body>) -> (StatusCode, Value) {
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        (status, value)
    }

    fn post(body: &Value, token: Option<&str>) -> axum::http::Request<Body> {
        let mut request = axum::http::Request::post("/v1/attest")
            .header(header::HOST, "127.0.0.1:8080")
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        request.body(Body::from(body.to_string())).unwrap()
    }

    fn get(path: &str) -> axum::http::Request<Body> {
        get_from(path, "127.0.0.1:8080")
    }

    fn get_from(path: &str, host: &str) -> axum::http::Request<Body> {
        axum::http::Request::get(path)
            .header(header::HOST, host)
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn named_program_uses_configured_execution_limits() {
        let backend = Arc::new(Fake::default());
        let app = app(backend.clone(), false, &[]);
        let body = json!({"program": "leaf", "stdin": [STANDARD.encode(b"in")]});
        let (status, answer) = call(&app, post(&body, None)).await;
        assert_eq!((status, answer), (StatusCode::OK, json!({"claim": "leaf"})));
        let jobs = backend.jobs.lock().unwrap();
        assert_eq!(&*jobs[0].elf, b"leaf elf");
        assert_eq!(jobs[0].stdin, [b"in".to_vec()]);
        assert_eq!(jobs[0].max_data_bytes, Some(1 << 20));
    }

    #[tokio::test]
    async fn other_programs_need_the_untrusted_limits() {
        let elf = json!({"program": {"elf": STANDARD.encode(b"other elf")}});
        let backend = Arc::new(Fake::default());
        let refusing = app(backend.clone(), false, &[]);
        let (status, _) = call(&refusing, post(&json!({"program": "other"}), None)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, answer) = call(&refusing, post(&elf, None)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(answer["error"].as_str().unwrap().contains("named programs"));
        assert!(backend.jobs.lock().unwrap().is_empty());

        let allowing = app(backend.clone(), true, &[]);
        let (status, _) = call(&allowing, post(&elf, None)).await;
        assert_eq!(status, StatusCode::OK);
        let jobs = backend.jobs.lock().unwrap();
        assert_eq!(&*jobs[0].elf, b"other elf");
        assert_eq!(
            (jobs[0].max_data_bytes, jobs[0].max_cycles),
            (Some(2 << 20), Some(1000))
        );
    }

    #[tokio::test]
    async fn requests_need_a_known_token_but_health_does_not() {
        let app = app(Arc::new(Fake::default()), false, &["first", "second"]);
        let body = json!({"program": "leaf"});
        for token in [None, Some("third"), Some("secon"), Some("")] {
            let (status, _) = call(&app, post(&body, token)).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{token:?}");
        }
        let (status, _) = call(&app, post(&body, Some("second"))).await;
        assert_eq!(status, StatusCode::OK);
        let (status, _) = call(&app, get("/v1/identity")).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let response = app.clone().oneshot(get("/health")).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn without_tokens_only_requests_to_a_loopback_name_are_taken() {
        let open = app(Arc::new(Fake::default()), false, &[]);
        for host in [
            "127.0.0.1:8080",
            "localhost:8080",
            "LOCALHOST",
            "[::1]:8080",
            "127.0.0.2",
        ] {
            let (status, _) = call(&open, get_from("/v1/identity", host)).await;
            assert_eq!(status, StatusCode::OK, "{host}");
        }
        for host in [
            "attacker.example:8080",
            "10.0.0.1:8080",
            "[::2]:8080",
            "localhost.example",
        ] {
            let (status, _) = call(&open, get_from("/v1/identity", host)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{host}");
        }
        let without = axum::http::Request::get("/v1/status")
            .body(Body::empty())
            .unwrap();
        assert_eq!(call(&open, without).await.0, StatusCode::FORBIDDEN);
        // With tokens, the token decides, whatever the host.
        let guarded = app(Arc::new(Fake::default()), false, &["first"]);
        let mut request = get_from("/v1/identity", "attacker.example:8080");
        request.headers_mut().insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer first"),
        );
        assert_eq!(call(&guarded, request).await.0, StatusCode::OK);
    }

    #[tokio::test]
    async fn health_follows_the_last_check_of_the_enclave() {
        let backend = Arc::new(Fake::default());
        let state = state(backend.clone(), false, &[]);
        let app = router(state.clone(), 1 << 10, None);
        let health = || async {
            let response = app.clone().oneshot(get("/health")).await.unwrap();
            response.status()
        };
        assert_eq!(health().await, StatusCode::OK);
        // A request reads the last answer: the enclave's silence shows at the next check.
        backend.silent.store(true, Ordering::Relaxed);
        assert_eq!(health().await, StatusCode::OK);
        state.check_health().await;
        assert_eq!(health().await, StatusCode::SERVICE_UNAVAILABLE);
        backend.silent.store(false, Ordering::Relaxed);
        state.check_health().await;
        assert_eq!(health().await, StatusCode::OK);
    }

    #[tokio::test]
    async fn health_fails_once_the_last_answer_is_old() {
        let state = state(Arc::new(Fake::default()), false, &[]);
        let app = router(state.clone(), 1 << 10, None);
        let health = || async { app.clone().oneshot(get("/health")).await.unwrap().status() };
        // A check that hangs, as a connection that does not complete, answers nothing
        // meanwhile: the last answer ages.
        let answered = |ago: Duration| {
            let then = Instant::now()
                .checked_sub(ago)
                .expect("the machine has run for longer than an answer counts");
            *state.answered.lock().unwrap() = then;
        };
        answered(HEALTH_STALE / 2);
        assert_eq!(health().await, StatusCode::OK);
        answered(HEALTH_STALE + Duration::from_secs(1));
        assert_eq!(health().await, StatusCode::SERVICE_UNAVAILABLE);
        state.check_health().await;
        assert_eq!(health().await, StatusCode::OK);
    }

    #[tokio::test]
    async fn full_server_rejects_requests_without_waiting() {
        let (open, gate) = mpsc::channel();
        let backend = Arc::new(Fake {
            gate: Some(Mutex::new(gate)),
            ..Fake::default()
        });
        let app = app(backend, false, &[]);
        let body = json!({"program": "leaf"});
        let first = tokio::spawn({
            let app = app.clone();
            let body = body.clone();
            async move { call(&app, post(&body, None)).await }
        });
        // Wait until the first holds the only slot, then send the second while the gate is
        // shut. Each wait has a limit: a server that made the second wait for the slot would
        // answer it only after the gate opens, which is after its answer here.
        let holds = async {
            loop {
                let (_, status) = call(&app, get("/v1/status")).await;
                if status["in_flight"] == 1 {
                    break status;
                }
                tokio::task::yield_now().await;
            }
        };
        let held = timeout(STUCK, holds).await;
        let second = if held.is_ok() {
            Some(timeout(STUCK, app.clone().oneshot(post(&body, None))).await)
        } else {
            None
        };
        // Open the gate whatever happened, so that the first request ends and a failure below
        // is reported.
        drop(open);
        let first = timeout(STUCK, first).await;
        let status = held.expect("the first request did not take the slot");
        assert_eq!(status["max_concurrent"], 1);
        let second = second
            .expect("sent once the first held the slot")
            .expect("the second request waited for the slot instead of being refused")
            .unwrap();
        assert_eq!(second.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(second.headers()[header::RETRY_AFTER], "1");
        let first = first.expect("the first request did not end").unwrap();
        assert_eq!(first.0, StatusCode::OK);
    }

    #[tokio::test]
    async fn identity_is_the_kept_document() {
        let app = app(Arc::new(Fake::default()), false, &[]);
        let (status, identity) = call(&app, get("/v1/identity")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(identity["document"], STANDARD.encode(b"document"));
        assert_eq!(identity["signer"], format!("0x{}", "07".repeat(20)));
    }

    #[tokio::test]
    async fn malformed_and_oversized_bodies_are_refused() {
        let app = app(Arc::new(Fake::default()), false, &[]);
        let unknown = json!({"program": "leaf", "extra": true});
        let (status, _) = call(&app, post(&unknown, None)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let unknown = json!({"program": {"elf": STANDARD.encode(b"elf"), "extra": true}});
        let (status, _) = call(&app, post(&unknown, None)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let base64 = json!({"program": "leaf", "stdin": ["not base64!"]});
        let (status, _) = call(&app, post(&base64, None)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let large = json!({"program": "leaf", "stdin": [STANDARD.encode(vec![0; 2 << 10])]});
        let response = app.clone().oneshot(post(&large, None)).await.unwrap();
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[test]
    fn programs_file_loads_elfs_and_execution_limits() {
        let dir = std::env::temp_dir().join(format!("zkvm-tee-serve-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("leaf.elf"), b"leaf elf").unwrap();
        let file: ProgramsFile = serde_json::from_value(json!({
            "programs": [{"name": "leaf", "elf": "leaf.elf", "max_data_bytes": 1_048_576}],
            "untrusted": {"max_data_bytes": 2_097_152, "max_cycles": 1000},
        }))
        .unwrap();
        let programs = Programs::from_file(file, &dir).unwrap();
        let (_, elf, limits) = programs.resolve(&ProgramRef::Name("leaf".into())).unwrap();
        assert_eq!(
            (&*elf, limits.max_data_bytes),
            (&b"leaf elf"[..], Some(1 << 20))
        );
        // Both untrusted limits are required.
        assert!(
            serde_json::from_value::<ProgramsFile>(json!({
                "programs": [],
                "untrusted": {"max_data_bytes": 2_097_152},
            }))
            .is_err()
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
