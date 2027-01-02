//! Test vocabulary: independent trusted settings, raw OS/HTTP stimuli and
//! observations. No product validation, parsing or process management here.
//! Synthetic paths, IDs, hashes, messages and times are fixture values only.
#![allow(dead_code)]

pub const GIB: u64 = 1024 * 1024 * 1024;
pub const BODY_LIMIT: usize = 256 * 1024;
pub const CONTENT_LIMIT: usize = 8192;
pub const MODEL_ROOT: &str = "/trusted/models";
pub const MODEL: &str = "/trusted/models/m1.gguf";
pub const SERVER: &str = "/trusted/bin/llama-server";
pub const SOCKET: &str = "/work/activity-1/op-1.sock";
pub const UNIT: &str = "scl-fixture-1.service";
pub const SLICE: &str = "/fixture/activity-1.slice";
pub const INVOCATION: &str = "fixture-invocation-1";
pub const BUILD: &str = "fixture-1.2.0";
pub const SHA_EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
pub const SHA_ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
pub const SHA_LONG: &str = "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0";
pub const SHA_ABD: &str = "a52d159f262b2c6ddb724a61840befc36eb30c88877a4030b65cbe86298449c9";
pub const USER: &str = "scl-fixture-user";
pub fn s(v: &str) -> String { v.into() }

/// Stable logical error families, not an implementation ABI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { InvalidConfig, ModelMismatch, ModelUnavailable, CapabilityUnsupported,
    ResourceUnavailable, BackendFailure, InvalidOutput, LimitExceeded, Deadline,
    Cancelled, TerminationUnknown }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Api { Health, Props, ApplyTemplate, Tokenize, Completion }
pub const APIS: [Api; 5] = [Api::Health,Api::Props,Api::ApplyTemplate,Api::Tokenize,Api::Completion];
impl Api {
    /// Fixed expected wire path and method for the fixture.
    pub fn path(self) -> &'static str { match self { Self::Health=>"/health", Self::Props=>"/props",
        Self::ApplyTemplate=>"/apply-template",Self::Tokenize=>"/tokenize",Self::Completion=>"/completion" } }
    pub fn method(self) -> &'static str { match self { Self::Health|Self::Props=>"GET",_=>"POST" } }
}

/// Actual recorded side effects, not events inferred from the expected answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    ReadFile(String), HashRead(usize), CreateUnit(String), InspectUnit(String),
    Http(Api), StopUnit(String), InspectCgroup(String), RemoveSocket(String),
    ReleaseReservation(String), Shell(String), Network(String), Retry,
}
#[derive(Clone, Debug)]
pub struct Decision { pub result: Result<(),Error>, pub calls: Vec<Call> }

/// Manifest claims and actual observed file/runtime identity are independent.
#[derive(Clone, Debug)]
pub struct Manifest { pub version: String, pub distribution: String, pub sha: String }
#[derive(Clone, Debug)]
pub struct Identity { pub approved: Manifest, pub actual: Option<Manifest> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Directory, Regular, Symlink, Missing }
#[derive(Clone, Debug)]
pub struct Node { pub path: String, pub kind: NodeKind, pub writable: bool }
#[derive(Clone, Debug)]
pub struct FileStimulus {
    pub trusted_root: String, pub path: String, pub components: Vec<Node>,
    pub in_progress: bool, pub read_ok: bool, pub bytes: Vec<u8>,
    pub expected_sha: String,
}
/// A03 supplies separate read chunks to exercise the real hash implementation.
#[derive(Clone, Debug)]
pub struct HashInput { pub chunks: Vec<Vec<u8>>, pub expected: String, pub read_error: bool }
#[derive(Clone, Debug)]
pub struct HashObserved { pub digest: Option<String>, pub matched: bool, pub read_sizes: Vec<usize> }
#[derive(Clone, Debug)]
pub struct Resources {
    pub cpu_ok: Option<bool>, pub dependencies_ok: Option<bool>, pub gpu: bool,
    pub available_ram: Option<u64>, pub available_disk: Option<u64>, pub required_disk: u64,
}
#[derive(Clone, Debug)]
pub struct Host {
    pub user_manager: bool, pub cgroup_v2: bool, pub memory_controller: bool,
    pub dedicated_slice: bool, pub user: String, pub privileged: bool,
    pub effective_limits: bool, pub credentials: Vec<(String,String)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitStatus { Absent, Existing, Unknown }
#[derive(Clone, Debug)]
pub struct StartInput {
    pub host: Host, pub unit: String, pub existing: UnitStatus, pub model: String,
    pub socket: String, pub external_text: String, pub external_env: Vec<(String,String)>,
    /// Trusted launch settings, separate from any inherited/external values.
    /// Fixture values are not a decision on the real OS allowlist.
    pub trusted_environment: Vec<(String,String)>,
    pub remaining_ms: u64, pub requested_supervisor_ms: u64, pub memory_budget: u64,
}
#[derive(Clone, Debug)]
pub struct UnitLaunch {
    pub unit: String, pub executable: String, pub argv: Vec<String>,
    pub environment: Vec<(String,String)>, pub user: String, pub privileged: bool,
    pub scope: String, pub memory_max: u64, pub swap_max: u64, pub accounting: bool,
    pub runtime_max_ms: u64, pub restart: bool, pub kill_mode: String,
    pub send_sigkill: bool, pub stop_timeout_ms: u64, pub service_type: String,
}
#[derive(Clone, Debug)]
pub struct StartObserved { pub decision: Decision, pub launch: Option<UnitLaunch> }

/// Raw HTTP responses, with independent arrival times (monotonic milliseconds).
#[derive(Clone, Debug)]
pub struct Packet { pub status: u16, pub body: Vec<u8>, pub at_ms: u64 }
#[derive(Clone, Debug)]
pub struct LoadInput {
    pub health: Vec<Packet>, pub props: Option<Packet>, pub deadline_ms: u64,
    pub invocation: Option<String>, pub cgroup: Option<String>, pub job_terminal: bool,
    pub cli_success: bool, pub expected_invocation: String,
}
#[derive(Clone, Debug)]
pub struct LoadObserved {
    pub decision: Decision, pub health_requests: usize, pub load_ready: bool,
    pub finished_ms: u64,
}
#[derive(Clone, Debug)]
pub struct HttpInput {
    pub api: Api, pub socket: String, pub external_url: Option<String>,
    pub external_path: Option<String>, pub proxy_environment: Option<String>,
    pub redirect: Option<String>, pub disconnect: bool, pub remaining_ms: u64,
}
#[derive(Clone, Debug)]
pub struct HttpCall {
    pub api: Api, pub method: String, pub path: String, pub socket: String,
    pub http1: bool, pub proxy: bool, pub redirects: bool, pub retries: bool, pub timeout_ms: u64,
}
#[derive(Clone, Debug)]
pub struct HttpObserved { pub decision: Decision, pub requests: Vec<HttpCall> }

/// Decoded body stream: declared length and chunks are independent. A failed
/// stream is not EOF. Request bodies can use the same bounds test.
#[derive(Clone, Debug)]
pub struct BodyInput {
    pub request: bool, pub status: u16, pub content_length: Option<usize>,
    pub chunks: Vec<Vec<u8>>, pub stream_error: bool,
}
#[derive(Clone, Debug)]
pub struct BodyObserved {
    pub result: Result<Vec<u8>,Error>, pub peak_retained_body_bytes: usize,
    pub bytes_read: usize, pub sent: bool,
}
#[derive(Clone, Debug)]
pub struct JsonInput { pub api: Api, pub raw: Vec<u8> }
#[derive(Clone, Debug)]
pub struct JsonObserved { pub result: Result<(),Error> }

/// Model-specific values are synthetic. The trusted recipe is supplied by the
/// fixture, while raw text and observed template/token API outputs vary.
#[derive(Clone, Debug)]
pub struct Recipe {
    pub template: String, pub reserved: Vec<String>, pub bos: u32, pub eos: u32,
    pub add_special: bool, pub parse_special: bool, pub vocab_size: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message { pub role: String, pub text: String }
#[derive(Clone, Debug)]
pub struct InferInput {
    pub recipe: Recipe, pub actual_template: String, pub system: String, pub user: String,
    pub previous_private: String, pub api_prompt: String, pub tokenize_json: Vec<u8>,
    pub ctx: u32, pub output: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CompletionRequest {
    pub prompt_ids: Vec<u32>, pub n_predict: u32, pub stream: bool,
    pub cache_prompt: bool, pub ignore_eos: bool, pub stop: Vec<String>, pub temperature: f64,
}
#[derive(Clone, Debug)]
pub struct InferObserved {
    pub decision: Decision, pub messages: Vec<Message>, pub tokenize_calls: usize,
    pub tokenize_text: Option<String>, pub add_special: Option<bool>,
    pub parse_special: Option<bool>, pub completion: Option<CompletionRequest>,
    pub actual_completion_count: usize,
}
#[derive(Clone, Debug)]
pub struct CompletionInput {
    pub expected_alias: String, pub expected_tokens: Vec<u32>, pub expected_ctx: u32,
    pub expected_n_predict: u32, pub raw: Vec<u8>,
}
#[derive(Clone, Debug)]
pub struct CompletionObserved { pub result: Result<Vec<u8>,Error>, pub artifact: Option<Vec<u8>> }

/// Operation timing separate from release proof. A delayed success still
/// arrives as an injected event; it must not be adopted after cutoff.
#[derive(Clone, Debug)]
pub struct TimingInput {
    pub api: Api, pub started_ms: u64, pub deadline_ms: u64,
    pub response_ms: Option<u64>, pub cancelled_ms: Option<u64>, pub disconnected: bool,
    pub stop_ack: bool, pub proof: Option<Proof>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Release { Confirmed, Unknown }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot { Ready, Busy, Quarantined }
#[derive(Clone, Debug)]
pub struct TimingObserved {
    pub decision: Decision, pub deadline_response_ms: u64, pub request_timeout_ms: u64,
    pub requests: usize, pub result_adopted: bool, pub stop_requested: bool,
    pub release: Option<Release>, pub slot: Slot,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub model: String, pub unit: String, pub socket: String, pub invocation: String,
    pub pid: u32,
    pub activity_id: u64, pub operation_id: u64, pub scope: String,
}
#[derive(Clone, Debug)]
pub struct SessionInput {
    pub first: Session, pub next: Session, pub first_proof: Option<Proof>,
    pub preexisting_pid: bool, pub preexisting_socket: bool, pub preexisting_invocation: bool,
    pub first_initiated_ms: u64, pub first_grace_ms: u64,
}
#[derive(Clone, Debug)]
pub struct SessionObserved {
    pub decision: Decision, pub next_started: bool, pub launches: Vec<Session>,
    pub reused_context: bool, pub first_release: Release,
    /// Independent start-boundary records for every entry in decision.calls.
    /// The release journal must agree with these, including preflight and next LOAD.
    pub operation_starts: Vec<OperationStart>,
    /// Actual first-UNLOAD observations, with the preceding and next LOAD starts.
    pub release_trace: Vec<ReleaseTrace>,
}
/// The observation source must supply each fact independently; a CLI return or
/// a vanished leaf/parent cannot substitute for ownership and quiescence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    pub scope: Option<String>, pub owner_matches: bool, pub parent_exists: bool,
    pub leaf_exists: bool, pub service_exists: bool, pub start_job_done: bool,
    pub stop_job_done: bool, pub pending_start: bool, pub cgroup_events: Option<Vec<u8>>,
    pub live_children: Vec<u32>, pub clients_done: bool, pub socket_removed: bool,
    pub reservation_released: bool, pub cli_success: bool, pub at_ms: u64,
}
/// Correlation captured at the actual owner/operation boundary. The scope
/// alone does not identify a service invocation or a particular activity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseOwner {
    pub activity_id: u64, pub operation_id: u64,
    pub unit: String, pub scope: String, pub invocation: String, pub socket: String,
}
/// Full actual operation-start observation from an independent boundary spy.
/// id is unique within this observation window (not a product API identifier).
/// The same id is carried by the independently recorded release journal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationStart {
    pub id: u64, pub at_ms: u64, pub owner: ReleaseOwner, pub call: Call,
}
/// Observed terminal disposition of an already-started HTTP client.
/// NoResponse means the client actually terminated without receiving a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpDisposition { Consumed, Discarded, NoResponse }

/// Journal of real observed operations, raw delivered proof, completion
/// observations, and externally visible state changes. Not a generated
/// explanation of the result. Every event is captured in actual order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseEvent {
    /// Actual boundary before cleanup operations; not inferred from report time.
    CleanupStarted,
    /// Operation start, never a delayed result or completion.
    Operation { id: u64, call: Call },
    /// Actual terminal event correlated with the earlier HTTP start.
    HttpFinished { id: u64, api: Api, disposition: HttpDisposition },
    ProofObserved(Proof), LateStartObserved,
    SocketConfirmed(String), ReservationConfirmed(String), ProofAccepted,
    SlotChanged(Slot), Reported(Release, Option<Error>), NextLoadStarted,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseTrace {
    pub at_ms: u64, pub owner: ReleaseOwner, pub event: ReleaseEvent,
}
#[derive(Clone, Debug)]
pub struct CleanupInput {
    pub owned_unit: String, pub owned_scope: String, pub owned_socket: String,
    pub activity_id: u64, pub operation_id: u64, pub invocation: String,
    /// Cause which initiated cleanup, independent of the cleanup error.
    pub initial_cause: Option<Error>,
    pub unrelated_unit: String, pub unrelated_scope: String, pub unrelated_socket: String,
    pub stop_ack: bool, pub supervisor_failed: bool, pub cli_waiting: bool, pub http_waiting: bool,
    pub proof_events: Vec<Proof>, pub initiated_ms: u64, pub grace_ms: u64,
    pub socket_cleanup_ok: bool, pub reservation_cleanup_ok: bool,
    pub late_start_ms: Option<u64>,
}
#[derive(Clone, Debug)]
pub struct CleanupObserved {
    pub release: Release, pub slot: Slot, pub calls: Vec<Call>, pub completed_ms: u64,
    pub next_started: bool, pub grace_allocations: usize, pub error: Option<Error>,
    pub stop_requests: Vec<(String,u64)>,
    pub original_cause: Option<Error>,
    /// Independent start-boundary records for every entry in calls, not a
    /// filtered selection of cleanup operations or a copy of release_trace.
    pub operation_starts: Vec<OperationStart>,
    /// Raw, time-ordered actual observations from independent spies/clock.
    pub release_trace: Vec<ReleaseTrace>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject { Runtime, Backend, Host }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit { Ms, Bytes, Count }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metric { pub key: String, pub subject: Subject, pub unit: Unit, pub value: Option<u64> }
#[derive(Clone, Debug)]
pub struct MeasureInput {
    pub available_ram: Option<u64>, pub swap_max: Option<u64>,
    pub oom_kill_delta: Option<u64>, pub http_failed: bool,
    pub peak_bytes: Option<u64>, pub swap_bytes: Option<u64>, pub elapsed_ms: Option<u64>,
    pub cached_bytes: Option<u64>, pub recording_ok: bool, pub raw_error: String,
}
#[derive(Clone, Debug)]
pub struct MeasureObserved {
    pub decision: Decision, pub metrics: Vec<Metric>, pub oom: Option<bool>,
    pub recording_failed: bool, pub public_text: String,
}
