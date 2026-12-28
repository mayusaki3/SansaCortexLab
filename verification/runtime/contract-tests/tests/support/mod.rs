//! Test-only stimulus/observation types; not the product API.
//! A future binding must forward raw inputs to the real implementation and
//! extract observations from that implementation and the recording backend.
//! It must never implement validation, calculate IDs or synthesize outcomes.

pub mod target;

/// Identifier namespaces are independent. Raw IDs must not be prevalidated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Namespace { Expert, Model, Backend }

/// Synthetic registration inputs; the binding must preserve every entry,
/// including duplicates and unknown role strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expert {
    pub id: String,
    pub specialty: String,
    pub roles: Vec<String>,
    pub model: String,
    pub instruction: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub backend: String,
    pub fingerprint: String,
    pub available: bool,
    pub allowed: bool,
    pub text: bool,
    pub isolated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    pub experts: Vec<Expert>,
    pub models: Vec<Model>,
    pub backends: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario { S1, S2, S3 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub sender: String,
    pub recipient: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivitySpec {
    pub registry: Registry,
    pub scenario: Scenario,
    pub creator: String,
    pub reviewer: Option<String>,
    pub routes: Vec<Route>,
    pub shared: Vec<u8>,
}

/// Values are mock fingerprints, not the real GGUF hashes.
pub const SHARED: &str = "架空の時代を舞台とする港町。夕方の市場。木造の店と行灯がある。電灯と自動車は存在しない。";
pub const CREATOR: &str = "指定された舞台の短い描写を日本語2～3文で作成する。共有条件を守る。";
pub const REVIEWER: &str = "生成された描写を共有条件と照合し、日本語で整合する点・不整合点を簡潔に指摘する。描写を書き換えない。";
pub const G: &str = "夕暮れの市場に行灯がともる。木造の店に品物が並ぶ。";
pub const E: &str = "木造の店と行灯は条件と整合する。";

/// Base configuration, with two mock physical model identities.
pub fn fixture(scenario: Scenario) -> ActivitySpec {
    let model = |id: &str, fp: &str| Model {
        id: id.into(), backend: "mock".into(), fingerprint: fp.into(),
        available: true, allowed: true, text: true, isolated: true,
    };
    let creator = Expert { id: "creator".into(), specialty: "scene".into(),
        roles: vec!["GENERATE".into()], model: "M1".into(),
        instruction: CREATOR.as_bytes().to_vec() };
    let reviewer = Expert { id: "reviewer".into(), specialty: "history".into(),
        roles: vec!["EVALUATE".into()],
        model: if scenario == Scenario::S3 { "M2" } else { "M1" }.into(),
        instruction: REVIEWER.as_bytes().to_vec() };
    let mut experts = vec![creator];
    let mut routes = Vec::new(); // Root permission comes from the fixed scenario.
    if scenario != Scenario::S1 {
        experts.push(reviewer);
        routes.push(Route { sender: "creator".into(), recipient: "reviewer".into(),
            kind: "EVALUATE".into() });
    }
    ActivitySpec {
        registry: Registry { experts, models: vec![model("M1", "F1"), model("M2", "F2")],
            backends: vec!["mock".into()] },
        scenario, creator: "creator".into(),
        reviewer: (scenario != Scenario::S1).then(|| "reviewer".into()),
        routes, shared: SHARED.as_bytes().to_vec(),
    }
}

/// Construct consistent references to raw identifiers except for the specific
/// namespace being tested. No deduplication or normalization is performed.
pub fn id_fixture(namespace: Namespace, ids: &[String]) -> Registry {
    assert!(!ids.is_empty(), "fixture must contain at least one raw ID");
    let mut registry = fixture(Scenario::S1).registry;
    match namespace {
        Namespace::Expert => {
            let template = registry.experts[0].clone();
            registry.experts = ids.iter().map(|id| Expert { id: id.clone(), ..template.clone() }).collect();
        }
        Namespace::Model => {
            let template = registry.models[0].clone();
            registry.models = ids.iter().enumerate().map(|(i, id)| Model {
                id: id.clone(), fingerprint: format!("F{}", i + 1), ..template.clone()
            }).collect();
            registry.experts[0].model = ids[0].clone();
        }
        Namespace::Backend => {
            registry.backends = ids.to_vec();
            for model in &mut registry.models { model.backend = ids[0].clone(); }
        }
    }
    registry
}

/// Relevant fixed RT-05 error categories; represent real returned codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    InvalidInput, InvalidConfig, NotFound, ModelUnavailable, CapabilityUnsupported,
    LimitExceeded, InvalidOutput, Busy, TerminationUnknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome { Success, Failed, Rejected, Unknown }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Release { Confirmed, NotStarted, Unknown }

/// Captured from the recording backend, not computed from case expectations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation { Load, Infer, Unload }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Begin {
    pub expert: String,
    pub model: String,
    pub operation: Operation,
}

/// Registry/setup observation. Accepted IDs preserve multiplicity and case,
/// and are compared without requiring a registry iteration order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validation {
    pub verdict: Result<(), Fault>,
    pub expert_ids: Vec<String>,
    pub model_ids: Vec<String>,
    pub backend_ids: Vec<String>,
    pub assignments: Vec<(String, String, String)>,
    pub roles: Vec<(String, Vec<String>)>,
    pub begins: Vec<Begin>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdKind { Activity, Request, Artifact, OperationId }

/// Activity numbers are scoped by execution; other IDs by execution/activity.
/// This is a test observation, not a proposed serializable public API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    pub execution: String,
    pub activity: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualifiedId {
    pub kind: IdKind,
    pub scope: Scope,
    pub number: u64,
}
#[derive(Debug, Clone)]
pub enum Allocate {
    /// Test-only injection of last issued counter, never from a public input.
    Seed { scope: Scope, kind: IdKind, last: u64 },
    Next { scope: Scope, kind: IdKind },
}

/// Configuration edits and competing execution attempts at a controlled
/// snapshot barrier; the existing owner's operation history is observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conflict {
    ModifyInstruction { expert: String, replacement: Vec<u8> },
    ModifyModel { expert: String, replacement: String },
    ConcurrentActivity { contender: ActivitySpec },
    BusySlot { contender: ActivitySpec },
    QuarantinedSlot { contender: ActivitySpec },
}
#[derive(Debug)]
pub struct ConflictObservation {
    pub allowed: bool,
    pub prior: ActivitySpec,
    pub after: ActivitySpec,
    pub competing_outcome: Option<Outcome>,
    pub competing_release: Option<Release>,
    pub competing_begins: Vec<Begin>,
    pub owner_events_before: Vec<Begin>,
    pub owner_events_after: Vec<Begin>,
    pub owner_stop_requests_before: usize,
    pub owner_stop_requests_after: usize,
}

/// Input bytes must reach the production validation boundary unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field { Shared, CreatorInstruction, ReviewerInstruction }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind { Generation, Evaluation }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    pub kind: ArtifactKind,
    pub text: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inference {
    pub expert: String,
    pub shared: Vec<u8>,
    pub instruction: Vec<u8>,
}
#[derive(Debug)]
pub struct ActivityObservation {
    pub outcome: Outcome,
    pub release: Release,
    pub cause: Option<Fault>,
    pub begins: Vec<Begin>,
    pub artifacts: Vec<Artifact>,
    pub inference: Vec<Inference>,
}

/// Aggregate-input check uses synthetic already-composed parts, so it is
/// isolated from model-specific tokenization and individual field limits.
#[derive(Debug)]
pub struct CompositionObservation {
    pub result: Result<Vec<Vec<u8>>, Fault>,
    pub begins: Vec<Begin>,
}

/// Exact-length byte fixture. A multi-byte scalar is placed at the end, not
/// sliced, to detect accidental byte truncation at a limit.
pub fn body(size: usize, multibyte: bool) -> Vec<u8> {
    if multibyte {
        let mut result = vec![b'x'; size.checked_sub("港".len()).expect("fixture size")];
        result.extend_from_slice("港".as_bytes());
        result
    } else { vec![b'x'; size] }
}

/// Deliberately malformed UTF-8, not silently converted with replacement.
pub fn invalid_utf8(size: usize) -> Vec<u8> {
    let mut result = vec![b'x'; size - 1];
    result.push(0xff);
    result
}
