//! RT-U09–U27 test-only stimuli and observations.
//! No validation or product state machine is implemented in this module.
//! All identifiers, time values and injected backend facts are raw test data.
//! The future binding must read real product results and spy events, never
//! construct an observation from expectations or branch on the test number.
use crate::prior::{self, ActivitySpec, Scenario};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ref {
    pub execution: String,
    pub activity: u64,
    pub number: u64,
}
/// Independent fixture reference in the fixed test execution/activity.
pub fn r(number: u64) -> Ref { Ref { execution: "exec-1".into(), activity: 1, number } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor { Root, Expert(String) }
pub fn expert(name: &str) -> Actor { Actor::Expert(name.into()) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Generate, Evaluate }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState { Accepted, Executing, WaitingChild, Terminal, Rejected, Skipped }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Success, Failed, Rejected, TimedOut, Cancelled, NotExecuted, Unknown }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Release { Confirmed, Unknown, NotStarted }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot { Ready, Busy, Quarantined }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput, InvalidConfig, Busy, NotFound, RoleDenied, RouteDenied, InvalidReference,
    ResponseMismatch, CycleDenied, LimitExceeded, ModelUnavailable, CapabilityUnsupported,
    ModelMismatch, ResourceUnavailable, BackendFailure, InvalidOutput, Deadline,
    Cancelled, TerminationUnknown,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: Ref, pub parent: Option<Ref>, pub sender: Actor, pub recipient: String,
    pub kind: Kind, pub target: Option<Ref>, pub deadline: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub request: Request, pub state: TaskState, pub outcome: Option<Outcome>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
    pub id: Ref, pub request: Ref, pub creator: String, pub kind: Kind,
    pub text: String, pub target: Option<Ref>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    pub request: Ref, pub sender: Actor, pub recipient: Actor,
    pub outcome: Outcome, pub artifact: Option<Ref>, pub cause: Option<Error>,
}
pub fn root_request() -> Request {
    Request { id: r(1), parent: None, sender: Actor::Root, recipient: "creator".into(),
        kind: Kind::Generate, target: None, deadline: 1000 }
}
pub fn child_request() -> Request {
    Request { id: r(2), parent: Some(r(1)), sender: expert("creator"), recipient: "reviewer".into(),
        kind: Kind::Evaluate, target: Some(r(1)), deadline: 1000 }
}
pub fn g_artifact() -> Artifact {
    Artifact { id: r(1), request: r(1), creator: "creator".into(), kind: Kind::Generate,
        text: prior::G.into(), target: None }
}
pub fn e_artifact() -> Artifact {
    Artifact { id: r(2), request: r(2), creator: "reviewer".into(), kind: Kind::Evaluate,
        text: prior::E.into(), target: Some(r(1)) }
}
pub fn child_response() -> Response {
    Response { request: r(2), sender: expert("reviewer"), recipient: expert("creator"),
        outcome: Outcome::Success, artifact: Some(r(2)), cause: None }
}
pub fn root_response() -> Response {
    Response { request: r(1), sender: expert("creator"), recipient: Actor::Root,
        outcome: Outcome::Success, artifact: Some(r(1)), cause: None }
}

/// Raw router fixture: the trusted actor/parent are supplied separately from
/// any untrusted claimant. Sharing is explicit, not inferred from the text.
#[derive(Clone, Debug)]
pub struct Dispatch {
    pub config: ActivitySpec, pub scope: Ref, pub active: bool, pub now: u64,
    pub deadline: u64, pub cancelled: bool, pub actor: Actor, pub claimed_sender: Option<Actor>,
    pub active_parent: Option<Ref>, pub supplied_parent: Option<Ref>,
    pub recipient: String, pub kind: Kind, pub target: Option<Ref>,
    pub tasks: Vec<Task>, pub artifacts: Vec<Artifact>, pub sharing: Vec<(Ref, String)>,
    pub used: u64, pub last_id: u64, pub max_calls: u64, pub max_depth: u64,
}
pub fn root_dispatch(scenario: Scenario) -> Dispatch {
    Dispatch { config: prior::fixture(scenario), scope: r(0), active: true, now: 100,
        deadline: 1000, cancelled: false, actor: Actor::Root, claimed_sender: None,
        active_parent: None, supplied_parent: None, recipient: "creator".into(),
        kind: Kind::Generate, target: None, tasks: vec![], artifacts: vec![],
        sharing: vec![], used: 0, last_id: 0,
        max_calls: if scenario == Scenario::S1 { 1 } else { 2 },
        max_depth: if scenario == Scenario::S1 { 1 } else { 2 } }
}
pub fn child_dispatch(scenario: Scenario) -> Dispatch {
    let mut v = root_dispatch(scenario);
    v.actor = expert("creator");
    v.active_parent = Some(r(1));
    v.recipient = "reviewer".into();
    v.kind = Kind::Evaluate;
    v.target = Some(r(1));
    v.tasks.push(Task { request: root_request(), state: TaskState::WaitingChild, outcome: None });
    v.artifacts.push(g_artifact());
    v.sharing.push((r(1), "reviewer".into()));
    v.used = 1; v.last_id = 1;
    v
}
/// A synthetic three-level router fixture: both roles allowed, B owns G2,
/// B→A authorized, budget/depth available. Only the ancestor cycle is wrong.
pub fn cyclic_dispatch() -> Dispatch {
    let mut v = child_dispatch(Scenario::S2);
    for e in &mut v.config.registry.experts {
        e.roles = vec!["GENERATE".into(), "EVALUATE".into()];
    }
    v.config.routes.push(prior::Route {
        sender: "reviewer".into(), recipient: "creator".into(), kind: "EVALUATE".into()
    });
    v.config.routes.push(prior::Route { sender: "creator".into(), recipient: "reviewer".into(), kind: "GENERATE".into() });
    v.actor = expert("reviewer");
    v.active_parent = Some(r(2));
    v.recipient = "creator".into();
    let mut parent = child_request(); parent.kind = Kind::Generate; parent.target = None;
    v.tasks.push(Task { request: parent, state: TaskState::WaitingChild, outcome: None });
    let mut g = g_artifact();
    g.id = r(2); g.request = r(2); g.creator = "reviewer".into();
    v.artifacts.push(g); v.target = Some(r(2)); v.sharing.push((r(2), "creator".into()));
    v.used = 2; v.last_id = 2; v.max_calls = 3; v.max_depth = 3;
    v
}
#[derive(Debug)]
pub struct DispatchObserved {
    pub result: Result<Request, Error>, pub used_before: u64, pub used_after: u64,
    pub last_before: u64, pub last_after: u64, pub deliveries: Vec<Request>,
    pub backend_begins: usize, pub automatic_retries: usize,
}

/// Response correlation fixture. The former response, if any, is stored
/// independently of the new candidate and must not be overwritten.
#[derive(Clone, Debug)]
pub struct Respond {
    pub scope: Ref, pub actor: Actor, pub candidate: Response,
    pub tasks: Vec<Task>, pub artifacts: Vec<Artifact>, pub recorded: Vec<Response>, pub used: u64,
}
pub fn respond_fixture() -> Respond {
    Respond { scope: r(0), actor: expert("reviewer"), candidate: child_response(),
        tasks: vec![Task { request: root_request(), state: TaskState::WaitingChild, outcome: None },
            Task { request: child_request(), state: TaskState::Executing, outcome: None }],
        artifacts: vec![g_artifact(), e_artifact()], recorded: vec![], used: 2 }
}
#[derive(Debug)]
pub struct RespondObserved {
    pub result: Result<(), Error>, pub responses: Vec<Response>, pub before_responses: Vec<Response>,
    pub parent_before: TaskState, pub parent_after: TaskState, pub parent_wakeups: usize,
    pub used_before: u64, pub used_after: u64, pub new_dispatches: usize, pub backend_begins: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage { Inspect, Load, Infer, Unload }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Person { A, B }
impl Person {
    pub fn name(self) -> &'static str { match self { Self::A => "creator", Self::B => "reviewer" } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub person: Person, pub stage: Stage, pub model: String, pub backend: String,
    /// The actual operation ID is absent for inspect, present for begin.
    pub operation: Option<Ref>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InferenceRecord {
    pub operation: Ref, pub request: Ref, pub expert: String, pub model: String,
    pub fingerprint: String, pub backend: String, pub outcome: Outcome,
    pub ending: Ending,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending { Normal, Limit, Abnormal, Unknown }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputRecord {
    pub person: Person, pub request: Ref, pub operation: Ref, pub session: String,
    pub shared: String, pub instruction: String, pub own_work: Vec<String>,
    pub received: Vec<Artifact>, pub constructed_text: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Entry, Accepted, Stage(Person, Stage), AcceptResult(Person),
    WaitingChild, BeforeReport, AfterReport,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeginFault { Refused, PossiblyStarted, TerminalError }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof { Confirmed, Missing }
#[derive(Clone, Debug)]
pub struct InjectFailure {
    pub person: Person, pub stage: Stage, pub mode: BeginFault, pub proof: Proof,
    pub cause: Error,
}
#[derive(Clone, Debug)]
pub struct Signal { pub point: Point, pub at_ms: u64, pub cancel: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendChoice { Primary, Alternate }
#[derive(Clone, Debug)]
pub struct Run {
    pub config: ActivitySpec, pub backend: BackendChoice,
    pub g: String, pub e: String, pub a_work: Vec<String>, pub b_work: Vec<String>,
    pub previous_activity: Option<Previous>, pub failure: Option<InjectFailure>,
    pub signals: Vec<Signal>, pub activity_ms: u64, pub operation_ms: u64, pub grace_ms: u64,
    pub cleanup: Proof, pub late_text: Option<String>,
}
#[derive(Clone, Debug)]
pub struct Previous {
    pub scope: Ref, pub a_work: Vec<String>, pub b_work: Vec<String>, pub artifact: Artifact,
}
pub fn run_fixture(scenario: Scenario) -> Run {
    Run { config: prior::fixture(scenario), backend: BackendChoice::Primary,
        g: prior::G.into(), e: prior::E.into(),
        a_work: vec!["A_PRIVATE_CANARY".into()], b_work: vec!["B_PRIVATE_CANARY".into()],
        previous_activity: None, failure: None, signals: vec![],
        activity_ms: 1000, operation_ms: 1000, grace_ms: 100,
        cleanup: Proof::Confirmed, late_text: None }
}
/// Select a distinct test backend via the same registry and API contract.
pub fn alternate(mut run: Run) -> Run {
    run.backend = BackendChoice::Alternate;
    run.config.registry.backends = vec!["alternate".into()];
    for m in &mut run.config.registry.models { m.backend = "alternate".into(); }
    run
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub execution: String, pub activity: Option<u64>, pub scenario: Scenario, pub outcome: Outcome, pub release: Release,
    pub cause: Option<Error>, pub tasks: Vec<Task>, pub responses: Vec<Response>,
    pub artifacts: Vec<Artifact>, pub inference: Vec<InferenceRecord>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    RequestAccepted(Ref), TaskChanged(Ref, TaskState), Call(Call), SlotChanged(Slot),
    ArtifactRegistered(Ref), ResponseAccepted(Ref), ReleaseConfirmed(Person),
    /// Actual acceptance after the Runtime checks the inference result.
    /// Fields are person, request and operation (not the arrival of a reply).
    InferAccepted(Person, Ref, Ref),
    /// Record any committed mutation of a previously registered artifact.
    ArtifactUpdated(Ref), ArtifactRemoved(Ref),
    StopRequested(Ref), SignalObserved(Point, u64), ActivityReported,
}
#[derive(Debug)]
pub struct RunObserved {
    pub report: Report, pub before_post_report_signal: Option<Report>,
    pub inputs: Vec<InputRecord>, pub calls: Vec<Call>, pub events: Vec<Event>,
    /// Full snapshots captured at each actual committed registration, in the
    /// same order as ArtifactRegistered events. Never reconstruct from Report.
    pub artifact_registrations: Vec<Artifact>,
    /// Requests actually delivered at the router boundary, in delivery order;
    /// a planned SKIPPED task is not a delivery. Do not derive from task state.
    pub delivered_requests: Vec<Request>,
    pub final_slot: Slot, pub stop_requests: Vec<Ref>, pub retries: usize,
    pub config_before: ActivitySpec, pub config_after: ActivitySpec,
    pub untrusted_os_calls: Vec<String>, pub accepted_count: u64,
    pub waiting_child_slot: Option<Slot>, pub cleanup_deadlines: Vec<u64>,
}

/// Timing configuration/boundary fixture, with test-only monotonic clock.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub activity_ms: u64, pub operation_ms: u64, pub grace_ms: u64,
    pub start_ms: u64, pub now_ms: u64,
}
pub fn timing_fixture() -> Timing {
    Timing { activity_ms: 1000, operation_ms: 300, grace_ms: 100, start_ms: 10, now_ms: 10 }
}
#[derive(Debug)]
pub struct TimingObserved {
    pub result: Result<(u64, u64), Error>, // activity and operation absolute deadlines
    pub begins: usize, pub configured_grace_ms: Option<u64>,
}

/// Explicit independent supervisor stimuli. Proof is evidence, never an
/// expected Runtime result. A late start is a fact emitted by the fake.
#[derive(Clone, Debug)]
pub struct StopPlan {
    pub cancel_at: u64, pub grace_ms: u64, pub pending: Ref,
    pub stop_accepted: bool, pub late_start_at: Option<u64>,
    pub proof_at: Option<u64>, pub poll_pending: bool,
}
pub fn stop_fixture() -> StopPlan {
    StopPlan { cancel_at: 100, grace_ms: 50, pending: r(2), stop_accepted: true,
        late_start_at: None, proof_at: Some(149), poll_pending: true }
}
#[derive(Debug)]
pub struct StopObserved {
    pub outcome: Outcome, pub release: Release, pub cause: Option<Error>,
    pub final_slot: Slot, pub stop_requests: Vec<(Ref, u64)>, pub new_normal_begins: usize,
    pub cleanup_deadlines: Vec<u64>, pub report_at: u64, pub adopted_late_text: bool,
}
#[derive(Clone, Copy, Debug)]
pub enum RecoveryAction { NextActivity, RestartThenNext, IncompleteProofThenNext }
#[derive(Debug)]
pub struct RecoveryObserved {
    pub prior: Release, pub rejected: Outcome, pub release: Release, pub slot: Slot,
    pub new_begins: usize, pub external_proof_complete: bool,
}

#[derive(Clone, Debug)]
pub struct Aggregate {
    pub tasks: Vec<Task>, pub artifacts: Vec<Artifact>, pub responses: Vec<Response>,
    pub release: Release, pub cause: Option<Error>,
}
pub fn aggregate_fixture() -> Aggregate {
    Aggregate { tasks: vec![
        Task { request: root_request(), state: TaskState::Terminal, outcome: Some(Outcome::Success) },
        Task { request: child_request(), state: TaskState::Terminal, outcome: Some(Outcome::Success) }],
        artifacts: vec![g_artifact(), e_artifact()], responses: vec![child_response(), root_response()],
        release: Release::Confirmed, cause: None }
}
#[derive(Debug)]
pub struct AggregateObserved {
    pub outcome: Outcome, pub release: Release, pub cause: Option<Error>,
    pub artifacts: Vec<Artifact>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject { Runtime, BackendProcess, Host }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit { Milliseconds, Bytes }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metric { pub name: String, pub subject: Subject, pub unit: Unit, pub value: Option<u64> }
#[derive(Clone, Debug)]
pub struct PublicInput {
    pub metrics: Vec<Metric>, pub allowed_text: String,
    pub private_context: String, pub secret: String, pub raw_error: String, pub reasoning: String,
}
#[derive(Debug)]
pub struct PublicObserved { pub metrics: Vec<Metric>, pub visible_text: Vec<String> }
