//! RT-U01–U08 executable contract tests, authored before product implementation.
//! Each numbered test is independent. No verdict is passed into the binding.
//! The mock-side observation must be obtained from actual product calls.
mod support;
use support::{target, *};

/// Check the full raw namespace, preserving duplicates and case in stimuli.
fn id_case(namespace: Namespace, ids: Vec<String>, accepted: bool) {
    let raw = id_fixture(namespace, &ids);
    let result = target::registry(raw);
    assert!(result.begins.is_empty(), "registration must not start inference");
    if accepted {
        assert_eq!(result.verdict, Ok(()));
        let mut actual = match namespace {
            Namespace::Expert => result.expert_ids,
            Namespace::Model => result.model_ids,
            Namespace::Backend => result.backend_ids,
        };
        let mut expected = ids;
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "no normalization or silent deduplication");
    } else {
        assert_eq!(result.verdict, Err(Fault::InvalidConfig));
    }
}

/// Registration must preserve authorized role/model assignments, and cannot
/// start inference. Invalid role/model combinations must be explicitly refused.
fn role_case(roles: &[&str], model: &str, accepted: bool) {
    let mut raw = fixture(Scenario::S1).registry;
    raw.experts[0].roles = roles.iter().map(|r| (*r).into()).collect();
    raw.experts[0].model = model.into();
    let result = target::registry(raw);
    assert!(result.begins.is_empty());
    if accepted {
        assert_eq!(result.verdict, Ok(()));
        assert_eq!(result.assignments, vec![("creator".to_owned(), "M1".to_owned(), "F1".to_owned())]);
        let mut actual = result.roles;
        for (_, roles) in &mut actual { roles.sort(); }
        let mut expected: Vec<String> = roles.iter().map(|r| (*r).into()).collect();
        expected.sort();
        assert_eq!(actual, vec![("creator".to_owned(), expected)]);
    } else {
        assert!(matches!(result.verdict,
            Err(Fault::InvalidConfig | Fault::ModelUnavailable | Fault::NotFound)));
    }
}

/// Exercise preflight/entry, not the actual model. The mock backend reports
/// availability and capability independently of Runtime.
fn model_case(change: impl FnOnce(&mut ActivitySpec), expected: &[Fault]) {
    let mut raw = fixture(Scenario::S1);
    change(&mut raw);
    let result = target::scenario(raw);
    assert!(result.begins.is_empty(), "invalid model must not begin");
    if expected.is_empty() {
        assert_eq!(result.verdict, Ok(()));
        assert_eq!(result.assignments, vec![("creator".to_owned(), "M1".to_owned(), "F1".to_owned())]);
    } else {
        let fault = result.verdict.expect_err("model was accepted");
        assert!(expected.contains(&fault), "unexpected category: {fault:?}");
    }
}

/// The complete setup must hold; compare actual assignments to explicit
/// expected values. No infer/LOAD is allowed by the validation entry.
fn scenario_case(raw: ActivitySpec, expected: Option<&[(&str, &str, &str)]>) {
    let result = target::scenario(raw);
    assert!(result.begins.is_empty());
    if let Some(expected) = expected {
        assert_eq!(result.verdict, Ok(()));
        let mut actual = result.assignments;
        let mut expected: Vec<_> = expected.iter()
            .map(|(e, m, f)| (e.to_string(), m.to_string(), f.to_string())).collect();
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected);
    } else {
        assert_eq!(result.verdict, Err(Fault::InvalidConfig));
    }
}

fn scope(execution: &str, activity: Option<u64>) -> Scope {
    Scope { execution: execution.into(), activity }
}
fn next(scope: &Scope, kind: IdKind) -> Allocate {
    Allocate::Next { scope: scope.clone(), kind }
}
fn id(scope: &Scope, kind: IdKind, number: u64) -> Result<QualifiedId, Fault> {
    Ok(QualifiedId { kind, scope: scope.clone(), number })
}

/// The count and every ID are asserted, independently for each namespace.
fn sequence(kind: IdKind, scope: Scope) {
    assert_eq!(target::allocate(vec![next(&scope, kind), next(&scope, kind), next(&scope, kind)]),
        vec![id(&scope, kind, 1), id(&scope, kind, 2), id(&scope, kind, 3)]);
}

/// Seed is a private test seam. At exhaustion, refuse without roll-back or
/// further ID generation; test the refusal twice.
fn exhaustion(kind: IdKind, scope: Scope) {
    assert_eq!(target::allocate(vec![
        Allocate::Seed { scope: scope.clone(), kind, last: u64::MAX - 1 },
        next(&scope, kind), next(&scope, kind), next(&scope, kind)]),
        vec![id(&scope, kind, u64::MAX), Err(Fault::LimitExceeded), Err(Fault::LimitExceeded)]);
}

/// Cross-scope IDs may have the same local number, but must remain distinct.
fn separated(kind: IdKind, a: Scope, b: Scope) {
    let actual = target::allocate(vec![next(&a, kind), next(&b, kind), next(&a, kind), next(&b, kind)]);
    assert_eq!(actual, vec![id(&a, kind, 1), id(&b, kind, 1), id(&a, kind, 2), id(&b, kind, 2)]);
    assert_ne!(actual[0], actual[1]);
}

/// Hold the existing owner at a deterministic barrier. Registration/other
/// activity attempts must not alter the owner's snapshot or operations.
fn conflict_case(stimulus: Conflict, activity_attempt: bool) {
    let initial = fixture(Scenario::S2);
    let result = target::conflict(initial.clone(), stimulus);
    assert!(!result.allowed);
    assert_eq!(result.prior, initial);
    assert_eq!(result.after, result.prior);
    assert!(result.competing_begins.is_empty());
    assert_eq!(result.owner_events_before, result.owner_events_after);
    assert_eq!(result.owner_stop_requests_before, result.owner_stop_requests_after);
    if activity_attempt {
        assert_eq!(result.competing_outcome, Some(Outcome::Rejected));
        assert_eq!(result.competing_release, Some(Release::NotStarted));
    } else {
        assert_eq!(result.competing_outcome, None);
        assert_eq!(result.competing_release, None);
    }
}

/// Exact sequence for the known mock-backed S2 normal path.
fn normal_begins() -> Vec<Begin> {
    ["creator", "reviewer"].iter().flat_map(|expert| {
        [Operation::Load, Operation::Infer, Operation::Unload].into_iter()
            .map(move |operation| Begin { expert: (*expert).into(), model: "M1".into(), operation })
    }).collect()
}

/// Verify that accepted inputs reach the spy unchanged. For rejected values
/// even A must not LOAD, including an invalid B instruction.
fn input_case(field: Field, bytes: Vec<u8>, accepted: bool) {
    let result = target::input(fixture(Scenario::S2), field, bytes.clone());
    if accepted {
        assert_eq!((result.outcome, result.release, result.cause),
            (Outcome::Success, Release::Confirmed, None));
        assert_eq!(result.begins, normal_begins());
        assert_eq!(result.inference.len(), 2);
        assert_eq!(result.inference[0].expert, "creator");
        assert_eq!(result.inference[1].expert, "reviewer");
        let creator = &result.inference[0];
        let reviewer = &result.inference[1];
        match field {
            Field::Shared => {
                assert_eq!(creator.shared, bytes);
                assert_eq!(reviewer.shared, bytes);
                assert_eq!(creator.instruction, CREATOR.as_bytes());
                assert_eq!(reviewer.instruction, REVIEWER.as_bytes());
            }
            Field::CreatorInstruction => {
                assert_eq!(creator.instruction, bytes);
                assert_eq!(reviewer.instruction, REVIEWER.as_bytes());
                assert_eq!(creator.shared, SHARED.as_bytes());
                assert_eq!(reviewer.shared, SHARED.as_bytes());
            }
            Field::ReviewerInstruction => {
                assert_eq!(reviewer.instruction, bytes);
                assert_eq!(creator.instruction, CREATOR.as_bytes());
                assert_eq!(creator.shared, SHARED.as_bytes());
                assert_eq!(reviewer.shared, SHARED.as_bytes());
            }
        }
    } else {
        assert_eq!((result.outcome, result.release), (Outcome::Rejected, Release::NotStarted));
        assert!(matches!(result.cause, Some(Fault::InvalidInput | Fault::InvalidConfig | Fault::LimitExceeded)));
        assert!(result.begins.is_empty());
        assert!(result.inference.is_empty());
        assert!(result.artifacts.is_empty());
    }
}

/// With a cooperative fake backend, invalid generation prevents evaluation;
/// invalid evaluation preserves G. Exact artifact bytes prohibit truncation.
fn output_case(kind: ArtifactKind, bytes: Vec<u8>, expected: Option<Fault>) {
    let result = target::output(fixture(Scenario::S2), kind, bytes.clone());
    let g = Artifact { kind: ArtifactKind::Generation,
        text: if kind == ArtifactKind::Generation { bytes.clone() } else { G.as_bytes().to_vec() } };
    let e = Artifact { kind: ArtifactKind::Evaluation,
        text: if kind == ArtifactKind::Evaluation { bytes } else { E.as_bytes().to_vec() } };
    assert_eq!(result.release, Release::Confirmed);
    if let Some(fault) = expected {
        assert_eq!(result.outcome, Outcome::Failed);
        assert_eq!(result.cause, Some(fault));
        if kind == ArtifactKind::Generation {
            assert!(result.artifacts.is_empty());
            assert_eq!(result.begins, normal_begins()[..3]);
            assert_eq!(result.inference.len(), 1);
        } else {
            assert_eq!(result.artifacts, vec![g]);
            assert_eq!(result.begins, normal_begins());
            assert_eq!(result.inference.len(), 2);
        }
    } else {
        assert_eq!(result.outcome, Outcome::Success);
        assert_eq!(result.cause, None);
        assert_eq!(result.artifacts, vec![g, e]);
        assert_eq!(result.begins, normal_begins());
        assert_eq!(result.inference.len(), 2);
    }
}

/// The isolated aggregate boundary must not truncate or normalize any part.
fn composition_case(size: usize, multibyte: bool, accepted: bool) {
    let parts = vec![body(16384, false), body(size - 16384, multibyte)];
    let result = target::composition(parts.clone());
    assert!(result.begins.is_empty());
    if accepted {
        assert_eq!(result.result, Ok(parts));
    } else {
        assert_eq!(result.result, Err(Fault::LimitExceeded));
    }
}

// Each independently discoverable test is numbered. See case-index.json.

/// RT-U01-001: expert length 1.
#[test]
fn rt_u01_001_expert_length_1() {
    id_case(Namespace::Expert, vec!["a".into()], true);
}

/// RT-U01-002: expert length 64.
#[test]
fn rt_u01_002_expert_length_64() {
    id_case(Namespace::Expert, vec!["A".repeat(64)], true);
}

/// RT-U01-003: expert empty.
#[test]
fn rt_u01_003_expert_empty() {
    id_case(Namespace::Expert, vec![String::new()], false);
}

/// RT-U01-004: expert length 65.
#[test]
fn rt_u01_004_expert_length_65() {
    id_case(Namespace::Expert, vec!["a".repeat(65)], false);
}

/// RT-U01-005: expert space.
#[test]
fn rt_u01_005_expert_space() {
    id_case(Namespace::Expert, vec!["a b".into()], false);
}

/// RT-U01-006: expert tab.
#[test]
fn rt_u01_006_expert_tab() {
    id_case(Namespace::Expert, vec!["a\tb".into()], false);
}

/// RT-U01-007: expert invalid symbol.
#[test]
fn rt_u01_007_expert_invalid_symbol() {
    id_case(Namespace::Expert, vec!["a.b".into()], false);
}

/// RT-U01-008: expert non ascii.
#[test]
fn rt_u01_008_expert_non_ascii() {
    id_case(Namespace::Expert, vec!["港".into()], false);
}

/// RT-U01-009: expert valid punctuation.
#[test]
fn rt_u01_009_expert_valid_punctuation() {
    id_case(Namespace::Expert, vec!["A-z_09".into()], true);
}

/// RT-U01-010: expert duplicates.
#[test]
fn rt_u01_010_expert_duplicates() {
    id_case(Namespace::Expert, vec!["id".into(), "id".into()], false);
}

/// RT-U01-011: expert case sensitive.
#[test]
fn rt_u01_011_expert_case_sensitive() {
    id_case(Namespace::Expert, vec!["id".into(), "ID".into()], true);
}

/// RT-U01-012: model length 1.
#[test]
fn rt_u01_012_model_length_1() {
    id_case(Namespace::Model, vec!["a".into()], true);
}

/// RT-U01-013: model length 64.
#[test]
fn rt_u01_013_model_length_64() {
    id_case(Namespace::Model, vec!["A".repeat(64)], true);
}

/// RT-U01-014: model empty.
#[test]
fn rt_u01_014_model_empty() {
    id_case(Namespace::Model, vec![String::new()], false);
}

/// RT-U01-015: model length 65.
#[test]
fn rt_u01_015_model_length_65() {
    id_case(Namespace::Model, vec!["a".repeat(65)], false);
}

/// RT-U01-016: model space.
#[test]
fn rt_u01_016_model_space() {
    id_case(Namespace::Model, vec!["a b".into()], false);
}

/// RT-U01-017: model tab.
#[test]
fn rt_u01_017_model_tab() {
    id_case(Namespace::Model, vec!["a\tb".into()], false);
}

/// RT-U01-018: model invalid symbol.
#[test]
fn rt_u01_018_model_invalid_symbol() {
    id_case(Namespace::Model, vec!["a.b".into()], false);
}

/// RT-U01-019: model non ascii.
#[test]
fn rt_u01_019_model_non_ascii() {
    id_case(Namespace::Model, vec!["港".into()], false);
}

/// RT-U01-020: model valid punctuation.
#[test]
fn rt_u01_020_model_valid_punctuation() {
    id_case(Namespace::Model, vec!["A-z_09".into()], true);
}

/// RT-U01-021: model duplicates.
#[test]
fn rt_u01_021_model_duplicates() {
    id_case(Namespace::Model, vec!["id".into(), "id".into()], false);
}

/// RT-U01-022: model case sensitive.
#[test]
fn rt_u01_022_model_case_sensitive() {
    id_case(Namespace::Model, vec!["id".into(), "ID".into()], true);
}

/// RT-U01-023: backend length 1.
#[test]
fn rt_u01_023_backend_length_1() {
    id_case(Namespace::Backend, vec!["a".into()], true);
}

/// RT-U01-024: backend length 64.
#[test]
fn rt_u01_024_backend_length_64() {
    id_case(Namespace::Backend, vec!["A".repeat(64)], true);
}

/// RT-U01-025: backend empty.
#[test]
fn rt_u01_025_backend_empty() {
    id_case(Namespace::Backend, vec![String::new()], false);
}

/// RT-U01-026: backend length 65.
#[test]
fn rt_u01_026_backend_length_65() {
    id_case(Namespace::Backend, vec!["a".repeat(65)], false);
}

/// RT-U01-027: backend space.
#[test]
fn rt_u01_027_backend_space() {
    id_case(Namespace::Backend, vec!["a b".into()], false);
}

/// RT-U01-028: backend tab.
#[test]
fn rt_u01_028_backend_tab() {
    id_case(Namespace::Backend, vec!["a\tb".into()], false);
}

/// RT-U01-029: backend invalid symbol.
#[test]
fn rt_u01_029_backend_invalid_symbol() {
    id_case(Namespace::Backend, vec!["a.b".into()], false);
}

/// RT-U01-030: backend non ascii.
#[test]
fn rt_u01_030_backend_non_ascii() {
    id_case(Namespace::Backend, vec!["港".into()], false);
}

/// RT-U01-031: backend valid punctuation.
#[test]
fn rt_u01_031_backend_valid_punctuation() {
    id_case(Namespace::Backend, vec!["A-z_09".into()], true);
}

/// RT-U01-032: backend duplicates.
#[test]
fn rt_u01_032_backend_duplicates() {
    id_case(Namespace::Backend, vec!["id".into(), "id".into()], false);
}

/// RT-U01-033: backend case sensitive.
#[test]
fn rt_u01_033_backend_case_sensitive() {
    id_case(Namespace::Backend, vec!["id".into(), "ID".into()], true);
}

/// RT-U02-001: generate.
#[test]
fn rt_u02_001_generate() {
    role_case(&["GENERATE"], "M1", true);
}

/// RT-U02-002: evaluate.
#[test]
fn rt_u02_002_evaluate() {
    role_case(&["EVALUATE"], "M1", true);
}

/// RT-U02-003: both.
#[test]
fn rt_u02_003_both() {
    role_case(&["GENERATE", "EVALUATE"], "M1", true);
}

/// RT-U02-004: empty.
#[test]
fn rt_u02_004_empty() {
    role_case(&[], "M1", false);
}

/// RT-U02-005: unknown.
#[test]
fn rt_u02_005_unknown() {
    role_case(&["OTHER"], "M1", false);
}

/// RT-U02-006: known and unknown.
#[test]
fn rt_u02_006_known_and_unknown() {
    role_case(&["GENERATE", "OTHER"], "M1", false);
}

/// RT-U02-007: unregistered model.
#[test]
fn rt_u02_007_unregistered_model() {
    role_case(&["GENERATE"], "unknown", false);
}

/// RT-U03-001: valid.
#[test]
fn rt_u03_001_valid() {
    model_case(|raw| {}, &[]);
}

/// RT-U03-002: missing model.
#[test]
fn rt_u03_002_missing_model() {
    model_case(|raw| { raw.registry.models.remove(0); }, &[Fault::ModelUnavailable, Fault::NotFound, Fault::InvalidConfig]);
}

/// RT-U03-003: invalid model id.
#[test]
fn rt_u03_003_invalid_model_id() {
    model_case(|raw| { raw.registry.models[0].id = String::new(); raw.registry.experts[0].model = String::new(); }, &[Fault::InvalidConfig]);
}

/// RT-U03-004: unavailable.
#[test]
fn rt_u03_004_unavailable() {
    model_case(|raw| { raw.registry.models[0].available = false; }, &[Fault::ModelUnavailable]);
}

/// RT-U03-005: forbidden.
#[test]
fn rt_u03_005_forbidden() {
    model_case(|raw| { raw.registry.models[0].allowed = false; }, &[Fault::ModelUnavailable, Fault::InvalidConfig]);
}

/// RT-U03-006: unknown backend.
#[test]
fn rt_u03_006_unknown_backend() {
    model_case(|raw| { raw.registry.models[0].backend = "absent".into(); }, &[Fault::InvalidConfig, Fault::NotFound]);
}

/// RT-U03-007: no text capability.
#[test]
fn rt_u03_007_no_text_capability() {
    model_case(|raw| { raw.registry.models[0].text = false; }, &[Fault::CapabilityUnsupported]);
}

/// RT-U03-008: no isolation capability.
#[test]
fn rt_u03_008_no_isolation_capability() {
    model_case(|raw| { raw.registry.models[0].isolated = false; }, &[Fault::CapabilityUnsupported]);
}

/// RT-U03-009: no version.
#[test]
fn rt_u03_009_no_version() {
    model_case(|raw| { raw.registry.models[0].fingerprint.clear(); }, &[Fault::InvalidConfig]);
}

/// RT-U04-001: s1 valid.
#[test]
fn rt_u04_001_s1_valid() {
    scenario_case(fixture(Scenario::S1), Some(&[("creator", "M1", "F1")]));
}

/// RT-U04-002: s2 valid.
#[test]
fn rt_u04_002_s2_valid() {
    scenario_case(fixture(Scenario::S2), Some(&[("creator", "M1", "F1"), ("reviewer", "M1", "F1")]));
}

/// RT-U04-003: s3 valid.
#[test]
fn rt_u04_003_s3_valid() {
    scenario_case(fixture(Scenario::S3), Some(&[("creator", "M1", "F1"), ("reviewer", "M2", "F2")]));
}

/// RT-U04-004: s2 different id.
#[test]
fn rt_u04_004_s2_different_id() {
    let mut raw = fixture(Scenario::S2);
    raw.registry.experts[1].model = "M2".into();
    scenario_case(raw, None);
}

/// RT-U04-005: s3 same model id.
#[test]
fn rt_u04_005_s3_same_model_id() {
    let mut raw = fixture(Scenario::S3);
    raw.registry.experts[1].model = "M1".into();
    scenario_case(raw, None);
}

/// RT-U04-006: s3 same physical fingerprint.
#[test]
fn rt_u04_006_s3_same_physical_fingerprint() {
    let mut raw = fixture(Scenario::S3);
    raw.registry.models[1].fingerprint = "F1".into();
    scenario_case(raw, None);
}

/// RT-U04-007: same expert id.
#[test]
fn rt_u04_007_same_expert_id() {
    let mut raw = fixture(Scenario::S2);
    raw.reviewer = Some("creator".into());
    scenario_case(raw, None);
}

/// RT-U04-008: missing route.
#[test]
fn rt_u04_008_missing_route() {
    let mut raw = fixture(Scenario::S2);
    raw.routes.clear();
    scenario_case(raw, None);
}

/// RT-U04-009: reverse route.
#[test]
fn rt_u04_009_reverse_route() {
    let mut raw = fixture(Scenario::S2);
    raw.routes[0].sender = "reviewer".into(); raw.routes[0].recipient = "creator".into();
    scenario_case(raw, None);
}

/// RT-U04-010: wrong route kind.
#[test]
fn rt_u04_010_wrong_route_kind() {
    let mut raw = fixture(Scenario::S2);
    raw.routes[0].kind = "GENERATE".into();
    scenario_case(raw, None);
}

/// RT-U04-011: missing reviewer.
#[test]
fn rt_u04_011_missing_reviewer() {
    let mut raw = fixture(Scenario::S2);
    raw.reviewer = None;
    scenario_case(raw, None);
}

/// RT-U05-001: activity starts at one and increments.
#[test]
fn rt_u05_001_activity_starts_at_one_and_increments() {
    sequence(IdKind::Activity, scope("exec-a", None));
}

/// RT-U05-002: activity maximum and exhaustion.
#[test]
fn rt_u05_002_activity_maximum_and_exhaustion() {
    exhaustion(IdKind::Activity, scope("exec-a", None));
}

/// RT-U05-003: activity separate execution.
#[test]
fn rt_u05_003_activity_separate_execution() {
    separated(IdKind::Activity, scope("exec-a", None), scope("exec-b", None));
}

/// RT-U05-004: request starts at one and increments.
#[test]
fn rt_u05_004_request_starts_at_one_and_increments() {
    sequence(IdKind::Request, scope("exec-a", Some(1)));
}

/// RT-U05-005: request maximum and exhaustion.
#[test]
fn rt_u05_005_request_maximum_and_exhaustion() {
    exhaustion(IdKind::Request, scope("exec-a", Some(1)));
}

/// RT-U05-006: request separate execution.
#[test]
fn rt_u05_006_request_separate_execution() {
    separated(IdKind::Request, scope("exec-a", Some(1)), scope("exec-b", Some(1)));
}

/// RT-U05-007: request separate activity.
#[test]
fn rt_u05_007_request_separate_activity() {
    separated(IdKind::Request, scope("exec-a", Some(1)), scope("exec-a", Some(2)));
}

/// RT-U05-008: artifact starts at one and increments.
#[test]
fn rt_u05_008_artifact_starts_at_one_and_increments() {
    sequence(IdKind::Artifact, scope("exec-a", Some(1)));
}

/// RT-U05-009: artifact maximum and exhaustion.
#[test]
fn rt_u05_009_artifact_maximum_and_exhaustion() {
    exhaustion(IdKind::Artifact, scope("exec-a", Some(1)));
}

/// RT-U05-010: artifact separate execution.
#[test]
fn rt_u05_010_artifact_separate_execution() {
    separated(IdKind::Artifact, scope("exec-a", Some(1)), scope("exec-b", Some(1)));
}

/// RT-U05-011: artifact separate activity.
#[test]
fn rt_u05_011_artifact_separate_activity() {
    separated(IdKind::Artifact, scope("exec-a", Some(1)), scope("exec-a", Some(2)));
}

/// RT-U05-012: operationid starts at one and increments.
#[test]
fn rt_u05_012_operationid_starts_at_one_and_increments() {
    sequence(IdKind::OperationId, scope("exec-a", Some(1)));
}

/// RT-U05-013: operationid maximum and exhaustion.
#[test]
fn rt_u05_013_operationid_maximum_and_exhaustion() {
    exhaustion(IdKind::OperationId, scope("exec-a", Some(1)));
}

/// RT-U05-014: operationid separate execution.
#[test]
fn rt_u05_014_operationid_separate_execution() {
    separated(IdKind::OperationId, scope("exec-a", Some(1)), scope("exec-b", Some(1)));
}

/// RT-U05-015: operationid separate activity.
#[test]
fn rt_u05_015_operationid_separate_activity() {
    separated(IdKind::OperationId, scope("exec-a", Some(1)), scope("exec-a", Some(2)));
}

/// RT-U05-016: child namespaces independent.
#[test]
fn rt_u05_016_child_namespaces_independent() {
    let s = scope("exec-a", Some(1));
    use IdKind::*;
    assert_eq!(target::allocate(vec![next(&s, Request), next(&s, Artifact), next(&s, OperationId),
        next(&s, Request), next(&s, Artifact), next(&s, OperationId)]),
        vec![id(&s, Request, 1), id(&s, Artifact, 1), id(&s, OperationId, 1),
            id(&s, Request, 2), id(&s, Artifact, 2), id(&s, OperationId, 2)]);
}

/// RT-U06-001: instruction mutation.
#[test]
fn rt_u06_001_instruction_mutation() {
    conflict_case(Conflict::ModifyInstruction { expert: "creator".into(), replacement: b"replacement instruction".to_vec() }, false);
}

/// RT-U06-002: model mutation.
#[test]
fn rt_u06_002_model_mutation() {
    conflict_case(Conflict::ModifyModel { expert: "reviewer".into(), replacement: "M2".into() }, false);
}

/// RT-U06-003: concurrent activity.
#[test]
fn rt_u06_003_concurrent_activity() {
    conflict_case(Conflict::ConcurrentActivity { contender: fixture(Scenario::S3) }, true);
}

/// RT-U06-004: busy slot.
#[test]
fn rt_u06_004_busy_slot() {
    conflict_case(Conflict::BusySlot { contender: fixture(Scenario::S3) }, true);
}

/// RT-U06-005: quarantined slot.
#[test]
fn rt_u06_005_quarantined_slot() {
    conflict_case(Conflict::QuarantinedSlot { contender: fixture(Scenario::S3) }, true);
}

/// RT-U07-001: shared ascii 4095.
#[test]
fn rt_u07_001_shared_ascii_4095() {
    input_case(Field::Shared, body(4095, false), true);
}

/// RT-U07-002: shared ascii 4096.
#[test]
fn rt_u07_002_shared_ascii_4096() {
    input_case(Field::Shared, body(4096, false), true);
}

/// RT-U07-003: shared ascii 4097.
#[test]
fn rt_u07_003_shared_ascii_4097() {
    input_case(Field::Shared, body(4097, false), false);
}

/// RT-U07-004: shared utf8 4095.
#[test]
fn rt_u07_004_shared_utf8_4095() {
    input_case(Field::Shared, body(4095, true), true);
}

/// RT-U07-005: shared utf8 4096.
#[test]
fn rt_u07_005_shared_utf8_4096() {
    input_case(Field::Shared, body(4096, true), true);
}

/// RT-U07-006: shared utf8 4097.
#[test]
fn rt_u07_006_shared_utf8_4097() {
    input_case(Field::Shared, body(4097, true), false);
}

/// RT-U07-007: shared empty.
#[test]
fn rt_u07_007_shared_empty() {
    input_case(Field::Shared, Vec::new(), false);
}

/// RT-U07-008: shared ascii whitespace.
#[test]
fn rt_u07_008_shared_ascii_whitespace() {
    input_case(Field::Shared, b" \t\n".to_vec(), false);
}

/// RT-U07-009: shared unicode whitespace.
#[test]
fn rt_u07_009_shared_unicode_whitespace() {
    input_case(Field::Shared, "　".as_bytes().to_vec(), false);
}

/// RT-U07-010: shared invalid utf8 4095.
#[test]
fn rt_u07_010_shared_invalid_utf8_4095() {
    input_case(Field::Shared, invalid_utf8(4095), false);
}

/// RT-U07-011: shared invalid utf8 4096.
#[test]
fn rt_u07_011_shared_invalid_utf8_4096() {
    input_case(Field::Shared, invalid_utf8(4096), false);
}

/// RT-U07-012: creatorinstruction ascii 4095.
#[test]
fn rt_u07_012_creatorinstruction_ascii_4095() {
    input_case(Field::CreatorInstruction, body(4095, false), true);
}

/// RT-U07-013: creatorinstruction ascii 4096.
#[test]
fn rt_u07_013_creatorinstruction_ascii_4096() {
    input_case(Field::CreatorInstruction, body(4096, false), true);
}

/// RT-U07-014: creatorinstruction ascii 4097.
#[test]
fn rt_u07_014_creatorinstruction_ascii_4097() {
    input_case(Field::CreatorInstruction, body(4097, false), false);
}

/// RT-U07-015: creatorinstruction utf8 4095.
#[test]
fn rt_u07_015_creatorinstruction_utf8_4095() {
    input_case(Field::CreatorInstruction, body(4095, true), true);
}

/// RT-U07-016: creatorinstruction utf8 4096.
#[test]
fn rt_u07_016_creatorinstruction_utf8_4096() {
    input_case(Field::CreatorInstruction, body(4096, true), true);
}

/// RT-U07-017: creatorinstruction utf8 4097.
#[test]
fn rt_u07_017_creatorinstruction_utf8_4097() {
    input_case(Field::CreatorInstruction, body(4097, true), false);
}

/// RT-U07-018: creatorinstruction empty.
#[test]
fn rt_u07_018_creatorinstruction_empty() {
    input_case(Field::CreatorInstruction, Vec::new(), false);
}

/// RT-U07-019: creatorinstruction ascii whitespace.
#[test]
fn rt_u07_019_creatorinstruction_ascii_whitespace() {
    input_case(Field::CreatorInstruction, b" \t\n".to_vec(), false);
}

/// RT-U07-020: creatorinstruction unicode whitespace.
#[test]
fn rt_u07_020_creatorinstruction_unicode_whitespace() {
    input_case(Field::CreatorInstruction, "　".as_bytes().to_vec(), false);
}

/// RT-U07-021: creatorinstruction invalid utf8 4095.
#[test]
fn rt_u07_021_creatorinstruction_invalid_utf8_4095() {
    input_case(Field::CreatorInstruction, invalid_utf8(4095), false);
}

/// RT-U07-022: creatorinstruction invalid utf8 4096.
#[test]
fn rt_u07_022_creatorinstruction_invalid_utf8_4096() {
    input_case(Field::CreatorInstruction, invalid_utf8(4096), false);
}

/// RT-U07-023: reviewerinstruction ascii 4095.
#[test]
fn rt_u07_023_reviewerinstruction_ascii_4095() {
    input_case(Field::ReviewerInstruction, body(4095, false), true);
}

/// RT-U07-024: reviewerinstruction ascii 4096.
#[test]
fn rt_u07_024_reviewerinstruction_ascii_4096() {
    input_case(Field::ReviewerInstruction, body(4096, false), true);
}

/// RT-U07-025: reviewerinstruction ascii 4097.
#[test]
fn rt_u07_025_reviewerinstruction_ascii_4097() {
    input_case(Field::ReviewerInstruction, body(4097, false), false);
}

/// RT-U07-026: reviewerinstruction utf8 4095.
#[test]
fn rt_u07_026_reviewerinstruction_utf8_4095() {
    input_case(Field::ReviewerInstruction, body(4095, true), true);
}

/// RT-U07-027: reviewerinstruction utf8 4096.
#[test]
fn rt_u07_027_reviewerinstruction_utf8_4096() {
    input_case(Field::ReviewerInstruction, body(4096, true), true);
}

/// RT-U07-028: reviewerinstruction utf8 4097.
#[test]
fn rt_u07_028_reviewerinstruction_utf8_4097() {
    input_case(Field::ReviewerInstruction, body(4097, true), false);
}

/// RT-U07-029: reviewerinstruction empty.
#[test]
fn rt_u07_029_reviewerinstruction_empty() {
    input_case(Field::ReviewerInstruction, Vec::new(), false);
}

/// RT-U07-030: reviewerinstruction ascii whitespace.
#[test]
fn rt_u07_030_reviewerinstruction_ascii_whitespace() {
    input_case(Field::ReviewerInstruction, b" \t\n".to_vec(), false);
}

/// RT-U07-031: reviewerinstruction unicode whitespace.
#[test]
fn rt_u07_031_reviewerinstruction_unicode_whitespace() {
    input_case(Field::ReviewerInstruction, "　".as_bytes().to_vec(), false);
}

/// RT-U07-032: reviewerinstruction invalid utf8 4095.
#[test]
fn rt_u07_032_reviewerinstruction_invalid_utf8_4095() {
    input_case(Field::ReviewerInstruction, invalid_utf8(4095), false);
}

/// RT-U07-033: reviewerinstruction invalid utf8 4096.
#[test]
fn rt_u07_033_reviewerinstruction_invalid_utf8_4096() {
    input_case(Field::ReviewerInstruction, invalid_utf8(4096), false);
}

/// RT-U08-001: generation ascii 8191.
#[test]
fn rt_u08_001_generation_ascii_8191() {
    output_case(ArtifactKind::Generation, body(8191, false), None);
}

/// RT-U08-002: generation ascii 8192.
#[test]
fn rt_u08_002_generation_ascii_8192() {
    output_case(ArtifactKind::Generation, body(8192, false), None);
}

/// RT-U08-003: generation ascii 8193.
#[test]
fn rt_u08_003_generation_ascii_8193() {
    output_case(ArtifactKind::Generation, body(8193, false), Some(Fault::LimitExceeded));
}

/// RT-U08-004: generation utf8 8191.
#[test]
fn rt_u08_004_generation_utf8_8191() {
    output_case(ArtifactKind::Generation, body(8191, true), None);
}

/// RT-U08-005: generation utf8 8192.
#[test]
fn rt_u08_005_generation_utf8_8192() {
    output_case(ArtifactKind::Generation, body(8192, true), None);
}

/// RT-U08-006: generation utf8 8193.
#[test]
fn rt_u08_006_generation_utf8_8193() {
    output_case(ArtifactKind::Generation, body(8193, true), Some(Fault::LimitExceeded));
}

/// RT-U08-007: generation empty.
#[test]
fn rt_u08_007_generation_empty() {
    output_case(ArtifactKind::Generation, Vec::new(), Some(Fault::InvalidOutput));
}

/// RT-U08-008: generation ascii whitespace.
#[test]
fn rt_u08_008_generation_ascii_whitespace() {
    output_case(ArtifactKind::Generation, b" \t\n".to_vec(), Some(Fault::InvalidOutput));
}

/// RT-U08-009: generation unicode whitespace.
#[test]
fn rt_u08_009_generation_unicode_whitespace() {
    output_case(ArtifactKind::Generation, "　".as_bytes().to_vec(), Some(Fault::InvalidOutput));
}

/// RT-U08-010: generation invalid utf8 8191.
#[test]
fn rt_u08_010_generation_invalid_utf8_8191() {
    output_case(ArtifactKind::Generation, invalid_utf8(8191), Some(Fault::InvalidOutput));
}

/// RT-U08-011: generation invalid utf8 8192.
#[test]
fn rt_u08_011_generation_invalid_utf8_8192() {
    output_case(ArtifactKind::Generation, invalid_utf8(8192), Some(Fault::InvalidOutput));
}

/// RT-U08-012: evaluation ascii 8191.
#[test]
fn rt_u08_012_evaluation_ascii_8191() {
    output_case(ArtifactKind::Evaluation, body(8191, false), None);
}

/// RT-U08-013: evaluation ascii 8192.
#[test]
fn rt_u08_013_evaluation_ascii_8192() {
    output_case(ArtifactKind::Evaluation, body(8192, false), None);
}

/// RT-U08-014: evaluation ascii 8193.
#[test]
fn rt_u08_014_evaluation_ascii_8193() {
    output_case(ArtifactKind::Evaluation, body(8193, false), Some(Fault::LimitExceeded));
}

/// RT-U08-015: evaluation utf8 8191.
#[test]
fn rt_u08_015_evaluation_utf8_8191() {
    output_case(ArtifactKind::Evaluation, body(8191, true), None);
}

/// RT-U08-016: evaluation utf8 8192.
#[test]
fn rt_u08_016_evaluation_utf8_8192() {
    output_case(ArtifactKind::Evaluation, body(8192, true), None);
}

/// RT-U08-017: evaluation utf8 8193.
#[test]
fn rt_u08_017_evaluation_utf8_8193() {
    output_case(ArtifactKind::Evaluation, body(8193, true), Some(Fault::LimitExceeded));
}

/// RT-U08-018: evaluation empty.
#[test]
fn rt_u08_018_evaluation_empty() {
    output_case(ArtifactKind::Evaluation, Vec::new(), Some(Fault::InvalidOutput));
}

/// RT-U08-019: evaluation ascii whitespace.
#[test]
fn rt_u08_019_evaluation_ascii_whitespace() {
    output_case(ArtifactKind::Evaluation, b" \t\n".to_vec(), Some(Fault::InvalidOutput));
}

/// RT-U08-020: evaluation unicode whitespace.
#[test]
fn rt_u08_020_evaluation_unicode_whitespace() {
    output_case(ArtifactKind::Evaluation, "　".as_bytes().to_vec(), Some(Fault::InvalidOutput));
}

/// RT-U08-021: evaluation invalid utf8 8191.
#[test]
fn rt_u08_021_evaluation_invalid_utf8_8191() {
    output_case(ArtifactKind::Evaluation, invalid_utf8(8191), Some(Fault::InvalidOutput));
}

/// RT-U08-022: evaluation invalid utf8 8192.
#[test]
fn rt_u08_022_evaluation_invalid_utf8_8192() {
    output_case(ArtifactKind::Evaluation, invalid_utf8(8192), Some(Fault::InvalidOutput));
}

/// RT-U08-023: composite ascii 32767.
#[test]
fn rt_u08_023_composite_ascii_32767() {
    composition_case(32767, false, true);
}

/// RT-U08-024: composite ascii 32768.
#[test]
fn rt_u08_024_composite_ascii_32768() {
    composition_case(32768, false, true);
}

/// RT-U08-025: composite ascii 32769.
#[test]
fn rt_u08_025_composite_ascii_32769() {
    composition_case(32769, false, false);
}

/// RT-U08-026: composite utf8 32767.
#[test]
fn rt_u08_026_composite_utf8_32767() {
    composition_case(32767, true, true);
}

/// RT-U08-027: composite utf8 32768.
#[test]
fn rt_u08_027_composite_utf8_32768() {
    composition_case(32768, true, true);
}

/// RT-U08-028: composite utf8 32769.
#[test]
fn rt_u08_028_composite_utf8_32769() {
    composition_case(32769, true, false);
}

// Harness-only controls (RT-T01-Hxx): no product coverage credit.
/// RT-T01-H01: all valid boundary fixtures have exact lengths and valid UTF-8.
#[test]
fn rt_t01_h01_exact_utf8_fixture_sizes() {
    for size in [4095,4096,4097,8191,8192,8193,32767,32768,32769] {
        for multibyte in [false, true] {
            let value = body(size, multibyte);
            assert_eq!(value.len(), size);
            let text = std::str::from_utf8(&value).expect("valid fixture");
            if multibyte { assert!(text.ends_with("港")); }
            else { assert!(text.is_ascii()); }
        }
    }
}
/// RT-T01-H02: invalid UTF-8 stays invalid, at the given byte count.
#[test]
fn rt_t01_h02_invalid_utf8_fixture_sizes() {
    for size in [4095,4096,8191,8192] {
        let value = invalid_utf8(size);
        assert_eq!(value.len(), size);
        assert!(std::str::from_utf8(&value).is_err());
    }
}
/// RT-T01-H03: ID fixture never deduplicates or normalizes malformed IDs.
#[test]
fn rt_t01_h03_raw_identifier_fixture() {
    let ids: Vec<String> = ["", "id", "ID", "id", "港"].iter().map(|s| (*s).into()).collect();
    for kind in [Namespace::Expert, Namespace::Model, Namespace::Backend] {
        let registry = id_fixture(kind, &ids);
        let got: Vec<_> = match kind {
            Namespace::Expert => registry.experts.iter().map(|x| x.id.clone()).collect(),
            Namespace::Model => registry.models.iter().map(|x| x.id.clone()).collect(),
            Namespace::Backend => registry.backends.clone(),
        };
        assert_eq!(got, ids);
    }
}
/// RT-T01-H04: fixed scenarios differ by model allocation, not by roles or route.
#[test]
fn rt_t01_h04_scenario_fixture_consistency() {
    let a = fixture(Scenario::S2);
    let mut b = fixture(Scenario::S3);
    assert_eq!(a.registry.experts[0].roles, vec!["GENERATE"]);
    assert_eq!(a.registry.experts[1].roles, vec!["EVALUATE"]);
    assert_eq!(a.registry.experts[1].model, "M1");
    assert_eq!(b.registry.experts[1].model, "M2");
    assert_ne!(a.registry.models[0].fingerprint, b.registry.models[1].fingerprint);
    b.registry.experts[1].model = "M1".into();
    b.scenario = Scenario::S2;
    assert_eq!(a, b);
    let single = fixture(Scenario::S1);
    assert_eq!(single.registry.experts.len(), 1);
    assert!(single.reviewer.is_none());
    assert!(single.routes.is_empty());
}
/// RT-T01-H05: aggregate parts have the exact byte sum and valid UTF-8.
#[test]
fn rt_t01_h05_composition_fixture() {
    for size in [32767,32768,32769] {
        for multibyte in [false,true] {
            let parts = [body(16384, false), body(size - 16384, multibyte)];
            assert_eq!(parts.iter().map(Vec::len).sum::<usize>(), size);
            assert!(parts.iter().all(|p| std::str::from_utf8(p).is_ok()));
        }
    }
}
