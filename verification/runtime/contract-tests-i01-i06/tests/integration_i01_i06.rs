//! Numbered integration tests. The same U01/U09 fixture types are imported
//! by source, but the binding below is distinct: it must use the real
//! integrated modules and observed side effects, never the prior stubs.
#[allow(dead_code)]
#[path="../../contract-tests/tests/support/mod.rs"]
mod prior;
#[allow(dead_code)]
#[path="../../contract-tests-u09-u27/tests/contract.rs"]
mod runtime_contract;
mod contract;
mod target;
mod unix_fixture;
use contract::*;
use prior::Scenario;
use runtime_contract as rt;
use rt::{Actor,Kind,Outcome,Release,Slot,Error,Point,Stage,Person,Proof,Event};
use unix_fixture::{Reply,Server};

fn activity(scenario:Scenario)->ActivityInput {
    ActivityInput{run:rt::run_fixture(scenario),response_edit:None,attempt_next:false}
}
fn event_index(events:&[Event],e:Event)->usize {
    events.iter().position(|x|*x==e).expect("observed event")
}
/// Compare actual cross-module results, actual backend order, and the actual
/// context passed across modules, not separately calculated reports.
fn normal(input:ActivityInput) {
    let run=input.run.clone();let scenario=run.config.scenario;
    let o=target::activity(input);let v=&o.first;let report=&v.report;
    assert_eq!(report.outcome,Outcome::Success);assert_eq!(report.release,Release::Confirmed);
    assert_eq!(report.cause,None);assert_eq!(report.scenario,scenario);
    assert_eq!(v.final_slot,Slot::Ready);assert_eq!(v.retries,0);assert!(v.stop_requests.is_empty());
    assert!(v.untrusted_os_calls.is_empty());assert_eq!(v.config_before,run.config);assert_eq!(v.config_after,run.config);
    let two=scenario!=Scenario::S1;let count=if two{2}else{1};
    assert_eq!(report.tasks.len(),count);assert_eq!(report.artifacts.len(),count);
    assert_eq!(report.responses.len(),count);assert_eq!(report.inference.len(),count);
    assert_eq!(v.inputs.len(),count);assert_eq!(v.accepted_count,count as u64);
    assert_eq!(report.execution,"exec-1");assert_eq!(report.activity,Some(1));
    let root=report.tasks.iter().find(|x|x.request.id==rt::r(1)).expect("R1");
    assert_eq!(root.request.sender,Actor::Root);assert_eq!(root.request.recipient,"creator");
    assert_eq!(root.request.parent,None);assert_eq!(root.request.kind,Kind::Generate);
    let g=report.artifacts.iter().find(|a|a.kind==Kind::Generate).expect("G");
    assert_eq!(g.request,root.request.id);assert_eq!(g.creator,"creator");assert_eq!(g.text,run.g);assert_eq!(g.target,None);
    let r1=report.responses.iter().find(|r|r.request==root.request.id).expect("R1 response");
    assert_eq!(r1.sender,rt::expert("creator"));assert_eq!(r1.recipient,Actor::Root);
    assert_eq!(r1.outcome,Outcome::Success);assert_eq!(r1.artifact,Some(g.id.clone()));
    let mut calls=vec![];let mut ops=vec![];
    for (i,person) in [Person::A,Person::B].into_iter().take(count).enumerate() {
        let model=if scenario==Scenario::S3&&person==Person::B{"M2"}else{"M1"};
        let fingerprint=if model=="M2"{"F2"}else{"F1"};
        for stage in [Stage::Inspect,Stage::Load,Stage::Infer,Stage::Unload] {
            calls.push((person,stage,model));
        }
        let record=&report.inference[i];let actual=&v.inputs[i];
        assert_eq!(record.expert,person.name());assert_eq!(record.request,rt::r(i as u64+1));
        assert_eq!((record.model.as_str(),record.fingerprint.as_str()),(model,fingerprint));
        assert_eq!(record.backend,run.config.registry.models.iter().find(|m|m.id==model).unwrap().backend);
        assert_eq!((record.outcome,record.ending),(Outcome::Success,rt::Ending::Normal));
        assert_eq!((actual.person,&actual.request,&actual.operation),(person,&record.request,&record.operation));
        assert!(!actual.session.is_empty());
        assert_eq!(actual.shared,String::from_utf8(run.config.shared.clone()).unwrap());
        assert_eq!(actual.instruction,String::from_utf8(run.config.registry.experts[i].instruction.clone()).unwrap());
        assert!(actual.constructed_text.contains(&actual.shared));
        assert!(actual.constructed_text.contains(&actual.instruction));
        let actual_infer=v.calls.iter().find(|c|c.person==person&&c.stage==Stage::Infer).expect("actual infer");
        assert_eq!(actual_infer.operation.as_ref(),Some(&record.operation));
        ops.push(record.operation.clone());
        let other=if person==Person::A{&run.b_work}else{&run.a_work};
        for canary in other {assert!(!actual.constructed_text.contains(canary));assert!(!actual.own_work.contains(canary));}
    }
    assert_eq!(v.calls.iter().map(|c|(c.person,c.stage,c.model.as_str())).collect::<Vec<_>>(),calls);
    assert!(report.tasks.iter().all(|t| t.state==rt::TaskState::Terminal && t.outcome==Some(Outcome::Success)));
    assert!(v.inputs[0].received.is_empty());
    assert!(event_index(&v.events,Event::ReleaseConfirmed(Person::A))<event_index(&v.events,Event::ActivityReported));
    if two {
        let child=report.tasks.iter().find(|x|x.request.id==rt::r(2)).expect("R2");
        assert_eq!(child.request.parent,Some(root.request.id.clone()));
        assert_eq!(child.request.sender,rt::expert("creator"));assert_eq!(child.request.recipient,"reviewer");
        assert_eq!(child.request.kind,Kind::Evaluate);assert_eq!(child.request.target,Some(g.id.clone()));
        let e=report.artifacts.iter().find(|a|a.kind==Kind::Evaluate).expect("E");
        assert_eq!(e.request,child.request.id);assert_eq!(e.creator,"reviewer");
        assert_eq!(e.target,Some(g.id.clone()));assert_eq!(e.text,run.e);assert_ne!(e.id,g.id);
        let r2=report.responses.iter().find(|r|r.request==child.request.id).expect("R2 response");
        assert_eq!(r2.sender,rt::expert("reviewer"));assert_eq!(r2.recipient,rt::expert("creator"));
        assert_eq!(r2.artifact,Some(e.id.clone()));assert_eq!(r2.outcome,Outcome::Success);
        assert_ne!(ops[0],ops[1]);assert_ne!(v.inputs[0].session,v.inputs[1].session);
        assert_eq!(v.inputs[1].received,vec![g.clone()]);assert!(v.inputs[1].constructed_text.contains(&run.g));
        assert!(!v.inputs[0].constructed_text.contains(&v.inputs[1].instruction));
        assert!(!v.inputs[1].constructed_text.contains(&v.inputs[0].instruction));
        if let Some(prev)=&run.previous_activity {
            for i in &v.inputs {
                for canary in prev.a_work.iter().chain(&prev.b_work).chain(std::iter::once(&prev.artifact.text)) {
                    assert!(!i.constructed_text.contains(canary));assert!(!i.own_work.contains(canary));
                }
            }
        }
        let dispatch=event_index(&v.events,Event::RequestAccepted(child.request.id.clone()));
        assert!(event_index(&v.events,Event::ReleaseConfirmed(Person::A))<dispatch);
        assert!(event_index(&v.events,Event::ArtifactRegistered(g.id.clone()))<dispatch);
        assert_eq!(v.waiting_child_slot,Some(Slot::Ready));
        let b_load=v.calls.iter().find(|c|c.person==Person::B&&c.stage==Stage::Load).unwrap();
        assert!(dispatch<event_index(&v.events,Event::Call(b_load.clone())));
        assert!(event_index(&v.events,Event::ResponseAccepted(child.request.id.clone()))<
            event_index(&v.events,Event::ResponseAccepted(root.request.id.clone())));
        assert!(event_index(&v.events,Event::ReleaseConfirmed(Person::B))<event_index(&v.events,Event::ActivityReported));
    } else {assert_eq!(v.waiting_child_slot,None);}
    assert!(o.next.is_none());
}
/// Cross-module failure: original cause, partial result and stopping are
/// separate from physical release. No expected outcome enters the binding.
fn failure(input:ActivityInput, outcome:Outcome, release:Release, causes:&[Error], g:bool, stop:bool) {
    let next=input.attempt_next;let fault=input.run.failure.clone();let signals=input.run.signals.clone();
    let o=target::activity(input);
    let v=&o.first;let report=&v.report;
    assert_eq!((report.outcome,report.release),(outcome,release));
    if !causes.is_empty(){assert!(causes.contains(&report.cause.expect("failure cause")));}
    assert_eq!(v.retries,0);assert!(v.untrusted_os_calls.is_empty());
    assert_eq!(report.artifacts.iter().filter(|a|a.kind==Kind::Generate).count(),usize::from(g));
    assert!(report.artifacts.iter().all(|a|a.kind!=Kind::Evaluate&&!a.text.contains("LATE_UNACCEPTED_CANARY")));
    if stop{assert!(!v.stop_requests.is_empty());}
    if let Some(f)=fault {
        let failed_call=v.calls.iter().position(|c|c.person==f.person&&c.stage==f.stage).expect("actual injected call");
        assert_eq!(failed_call+1,v.calls.len());
        if f.person==Person::A {assert!(v.calls.iter().all(|c|c.person==Person::A));}
    }
    if let Some(signal)=signals.first() {
        let i=event_index(&v.events,Event::SignalObserved(signal.point,signal.at_ms));
        assert!(!v.events[i+1..].iter().any(|e|matches!(e,Event::Call(_)|Event::RequestAccepted(_))));
    }
    if release==Release::NotStarted {assert!(v.calls.is_empty());assert!(v.stop_requests.is_empty());}
    if release==Release::Unknown {assert_eq!(v.final_slot,Slot::Quarantined);}
    if release==Release::Confirmed {assert_eq!(v.final_slot,Slot::Ready);}
    if next {
        let n=o.next.expect("next activity observation");
        assert_eq!(n.report.outcome,Outcome::Rejected);assert_eq!(n.report.release,Release::NotStarted);
        assert_eq!(o.next_backend_begins,0);assert!(n.calls.is_empty());
    }
}
fn failed_stage(person:Person,stage:Stage,proof:Proof)->ActivityInput {
    let mut v=activity(Scenario::S2);
    v.run.failure=Some(rt::InjectFailure{person,stage,mode:rt::BeginFault::PossiblyStarted,proof,cause:Error::BackendFailure});
    v.run.cleanup=proof;v
}
fn interrupted(point:Point,at:u64,cancel:bool,proof:Proof)->ActivityInput {
    let mut v=activity(Scenario::S2);v.run.signals.push(rt::Signal{point,at_ms:at,cancel});
    v.run.cleanup=proof;v.run.late_text=Some("LATE_UNACCEPTED_CANARY".into());v
}

/// Actual socket bytes supplied to the test fixture. The application bodies
/// are synthetic; I03 tests transport and correlation, not model semantics.
fn api_body(api:Api)->Vec<u8> {
    match api {
        Api::Health=>br#"{"status":"ok"}"#.to_vec(),
        Api::Props=>br#"{"model_path":"/fixture/m1.gguf","build_info":"fixture","default_generation_settings":{"n_ctx":2048},"total_slots":1}"#.to_vec(),
        Api::ApplyTemplate=>br#"{"prompt":"fixture-prompt"}"#.to_vec(),
        Api::Tokenize=>br#"{"tokens":[1,10,2]}"#.to_vec(),
        Api::Completion=>br#"{"content":"fixture","model":"fixture-m1","stop_type":"eos","truncated":false,"tokens_evaluated":3,"generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0}}"#.to_vec()
    }
}
fn wire_request(api:Api,op:u64)->WireRequest {
    let body=match api {
        Api::Health|Api::Props=>vec![],
        Api::ApplyTemplate=>br#"{"messages":[{"role":"system","content":"fixture"},{"role":"user","content":"scene"}]}"#.to_vec(),
        Api::Tokenize=>br#"{"content":"fixture-prompt","add_special":false,"parse_special":true}"#.to_vec(),
        Api::Completion=>br#"{"prompt":[1,10,2],"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0}"#.to_vec()
    };
    WireRequest{api,operation:op,body}
}
fn sized_body(n:usize)->Vec<u8>{
    let p=b"{\"status\":\"ok\",\"padding\":\"";let q=b"\"}";
    assert!(n>=p.len()+q.len());let mut v=p.to_vec();v.extend(vec![b'x';n-p.len()-q.len()]);v.extend(q);v
}
fn wire_case(requests:Vec<WireRequest>,replies:Vec<Reply>,success:bool,timeout_ms:u64) {
    let expected=replies.iter().map(|x|x.fragments.concat()).collect::<Vec<_>>();
    let server=Server::start(replies).expect("independent Unix fixture");
    let observed=target::wire(server.path(),WireInput{requests:requests.clone(),timeout_ms});
    let log=server.finish();
    assert!(log.errors.is_empty(),"fixture errors: {:?}",log.errors);
    assert_eq!(log.requests.len(),requests.len());assert_eq!(observed.attempts,requests.len());
    assert_eq!((observed.non_unix_attempts,observed.proxy_attempts),(0,0));
    assert!(observed.peak_retained_body_bytes<=LIMIT);
    assert_eq!(observed.request_timeouts_ms.len(),requests.len());
    assert!(observed.request_timeouts_ms.iter().all(|v|*v>0&&*v<=timeout_ms));
    for (actual,req) in log.requests.iter().zip(&requests) {
        assert_eq!((actual.method.as_str(),actual.path.as_str(),actual.version.as_str()),
            (req.api.method(),req.api.path(),"HTTP/1.1"));
        assert_eq!(actual.body,req.body);
    }
    if success {
        assert_eq!(log.response_write_errors,0);
        assert!(observed.error.is_none());assert_eq!(observed.results.len(),requests.len());
        for ((result,req),body) in observed.results.iter().zip(&requests).zip(expected) {
            assert_eq!(result.operation,req.operation);assert_eq!(result.body,body);
        }
    } else {
        assert!(observed.error.is_some());assert!(observed.results.is_empty());
        // The wall-clock outer bound is separate from logical timeout; no
        // CPU throughput is the condition of success.
        assert!(observed.elapsed_ms<=timeout_ms+1000);
    }
}
fn one_wire(api:Api,reply:Reply,success:bool,timeout:u64) {
    wire_case(vec![wire_request(api,19)],vec![reply],success,timeout);
}
fn os_case(mode:OsMode,expected:Release,ran:bool) {
    let o=target::os(OsInput{mode});
    assert_eq!(o.ran,ran);
    assert!(!o.actions.iter().any(|a|matches!(a,OsAction::StopForeign|OsAction::ModifyForeign|OsAction::StartNext)));
    if !ran {
        assert!(o.missing_precondition.is_some());assert!(o.scope.is_none());
        assert!(!o.actions.contains(&OsAction::CreateOwned));
        assert_eq!(o.release,Release::NotStarted);
        return;
    }
    // Missing actual capability is not a PASS of an executed I04 case.
    assert!(o.missing_precondition.is_none());
    assert!(o.outer_deadline_ms>0&&o.elapsed_ms<=o.outer_deadline_ms);
    let scope=o.scope.expect("actual independent unit/cgroup evidence");
    assert!(!scope.unit.is_empty()&&!scope.invocation.is_empty()&&!scope.cgroup.is_empty());
    assert!(scope.nonprivileged&&scope.isolated);
    assert_eq!(scope.effective_memory_max,4*1024*1024*1024);assert_eq!(scope.effective_swap_max,0);
    assert!(scope.runtime_max_ms>0&&scope.runtime_max_ms<=900_000);
    assert!(scope.parent_pid>0&&scope.child_pid>0);assert_ne!(scope.parent_pid,scope.child_pid);
    assert!(o.actions.contains(&OsAction::CreateOwned));assert!(o.actions.contains(&OsAction::StopOwned));
    assert!(o.unrelated_canary_before.is_some());assert_eq!(o.unrelated_canary_before,o.unrelated_canary_after);
    assert_eq!(o.release,expected);
    if mode==OsMode::ChildAliveAtCheck {assert_eq!(o.interim_child_alive,Some(true));assert_ne!(o.interim_release,Some(Release::Confirmed));}
    if expected==Release::Confirmed {
        assert!(o.start_job_terminal&&o.stop_job_terminal&&o.parent_scope_retained&&o.ownership_proven&&o.clients_done&&o.cleanup_done);
        assert_eq!(o.populated,Some(0));assert_eq!(o.parent_alive,Some(false));assert_eq!(o.child_alive,Some(false));
        assert_eq!(o.slot,Slot::Ready);
    } else {assert_eq!(o.slot,Slot::Quarantined);}
}
fn disruption(event:Disruption,late:Option<u64>,proof:Option<u64>,expected:Release) {
    let o=target::disruption(DisruptionInput{event,cause:Error::BackendFailure,at_ms:100,grace_ms:60_000,
        late_start_ms:late,complete_proof_ms:proof,attempt_next:expected==Release::Unknown});
    assert_eq!(o.original_cause,Error::BackendFailure);
    assert_eq!(o.release,expected);assert_eq!(o.cleanup_deadlines,vec![60_100]);
    assert!(o.reported_ms<=60_100);assert!(!o.adopted_late_result);
    assert!(o.stop_requests_at.iter().any(|t|*t>=100&&*t<=60_100));
    if let Some(at)=late{assert!(o.stop_requests_at.iter().any(|t|*t>=at&&*t<=60_100));}
    assert!(!o.actions.iter().any(|a|matches!(a,OsAction::StopForeign|OsAction::ModifyForeign)));
    if expected==Release::Unknown {
        assert_eq!((o.outcome,o.slot),(Outcome::Unknown,Slot::Quarantined));assert_eq!(o.next_begins,0);
    } else {assert_eq!(o.slot,Slot::Ready);assert_ne!(o.outcome,Outcome::Success);}
}
fn coverage_case(kind:CoverageEvidence) {
    let o=target::coverage(kind);
    assert!(o.product_present&&o.evidence_present&&o.completed);
    match kind {
        CoverageEvidence::UnitStable|CoverageEvidence::UnitInstrumented=>{
            assert_eq!(o.ignored,0);assert!(o.all_passed);
            assert!(o.unit_cases.len()>=720);
        }
        CoverageEvidence::FileInventory=>assert!(o.exact_inventory),
        CoverageEvidence::RawAndReports=>{assert_eq!(o.gate_exit,Some(0));assert!(o.json&&o.html&&o.text);assert!(o.exact_inventory);}
        CoverageEvidence::AzRegression=>assert!(o.separate_az_regression_pass),
    }
}

// Numbered tests follow. Each test independently enters the binding.

/// RT-I01-001: s1 normal.
#[test]
fn rt_i01_001_s1_normal() {
    normal(activity(Scenario::S1));
}

/// RT-I01-002: s2 normal.
#[test]
fn rt_i01_002_s2_normal() {
    normal(activity(Scenario::S2));
}

/// RT-I01-003: s3 normal.
#[test]
fn rt_i01_003_s3_normal() {
    normal(activity(Scenario::S3));
}

/// RT-I01-004: evaluation disagrees.
#[test]
fn rt_i01_004_evaluation_disagrees() {
    let mut v=activity(Scenario::S2);v.run.e="共有条件との不整合がある。".into();normal(v);
}

/// RT-I01-005: previous context isolated.
#[test]
fn rt_i01_005_previous_context_isolated() {
    let mut v=activity(Scenario::S3);let mut old=rt::g_artifact();old.text="PREVIOUS_ARTIFACT_CANARY".into();v.run.previous_activity=Some(rt::Previous{scope:rt::Ref{execution:"prior".into(),activity:2,number:0},a_work:vec!["OLD_A".into()],b_work:vec!["OLD_B".into()],artifact:old});normal(v);
}

/// RT-I01-006: alternative backend.
#[test]
fn rt_i01_006_alternative_backend() {
    let mut v=activity(Scenario::S3);v.run=rt::alternate(v.run);normal(v);
}

/// RT-I02-001: input empty.
#[test]
fn rt_i02_001_input_empty() {
    let mut v=activity(Scenario::S2);v.run.config.shared.clear();failure(v,Outcome::Rejected,Release::NotStarted,&[Error::InvalidInput],false,false);
}

/// RT-I02-002: input invalid utf8.
#[test]
fn rt_i02_002_input_invalid_utf8() {
    let mut v=activity(Scenario::S2);v.run.config.shared=vec![0xff];failure(v,Outcome::Rejected,Release::NotStarted,&[Error::InvalidInput],false,false);
}

/// RT-I02-003: foreign operation.
#[test]
fn rt_i02_003_foreign_operation() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::ForeignOperation(rt::r(999)));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch,Error::InvalidReference,Error::ModelMismatch,Error::InvalidOutput,Error::BackendFailure],true,false);
}

/// RT-I02-004: foreign activity.
#[test]
fn rt_i02_004_foreign_activity() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::ForeignActivity(rt::Ref{execution:"other".into(),activity:99,number:2}));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch,Error::InvalidReference,Error::ModelMismatch,Error::InvalidOutput,Error::BackendFailure],true,false);
}

/// RT-I02-005: wrong expert model.
#[test]
fn rt_i02_005_wrong_expert_model() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::WrongModel("other-model".into()));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch,Error::InvalidReference,Error::ModelMismatch,Error::InvalidOutput,Error::BackendFailure],true,false);
}

/// RT-I02-006: wrong request.
#[test]
fn rt_i02_006_wrong_request() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::WrongRequest(rt::r(999)));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch,Error::InvalidReference,Error::ModelMismatch,Error::InvalidOutput,Error::BackendFailure],true,false);
}

/// RT-I02-007: unknown artifact.
#[test]
fn rt_i02_007_unknown_artifact() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::UnknownArtifact(rt::r(999)));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch,Error::InvalidReference,Error::ModelMismatch,Error::InvalidOutput,Error::BackendFailure],true,false);
}

/// RT-I02-008: duplicate response.
#[test]
fn rt_i02_008_duplicate_response() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::Duplicate);normal(v);
}

/// RT-I02-009: a load failure.
#[test]
fn rt_i02_009_a_load_failure() {
    failure(failed_stage(Person::A,Stage::Load,Proof::Confirmed),Outcome::Failed,Release::Confirmed,&[Error::BackendFailure],false,true);
}

/// RT-I02-010: a infer failure.
#[test]
fn rt_i02_010_a_infer_failure() {
    failure(failed_stage(Person::A,Stage::Infer,Proof::Confirmed),Outcome::Failed,Release::Confirmed,&[Error::BackendFailure],false,true);
}

/// RT-I02-011: b load failure.
#[test]
fn rt_i02_011_b_load_failure() {
    failure(failed_stage(Person::B,Stage::Load,Proof::Confirmed),Outcome::Failed,Release::Confirmed,&[Error::BackendFailure],true,true);
}

/// RT-I02-012: b infer failure.
#[test]
fn rt_i02_012_b_infer_failure() {
    failure(failed_stage(Person::B,Stage::Infer,Proof::Confirmed),Outcome::Failed,Release::Confirmed,&[Error::BackendFailure],true,true);
}

/// RT-I02-013: b unload failure.
#[test]
fn rt_i02_013_b_unload_failure() {
    failure(failed_stage(Person::B,Stage::Unload,Proof::Confirmed),Outcome::Failed,Release::Confirmed,&[Error::BackendFailure],true,true);
}

/// RT-I02-014: evaluation invalid output.
#[test]
fn rt_i02_014_evaluation_invalid_output() {
    let mut v=activity(Scenario::S2);v.run.e=" ".into();failure(v,Outcome::Failed,Release::Confirmed,&[Error::InvalidOutput],true,false);
}

/// RT-I02-015: deadline before.
#[test]
fn rt_i02_015_deadline_before() {
    normal(interrupted(Point::AcceptResult(Person::B),999,false,Proof::Confirmed));
}

/// RT-I02-016: deadline equal.
#[test]
fn rt_i02_016_deadline_equal() {
    failure(interrupted(Point::AcceptResult(Person::B),1000,false,Proof::Confirmed),Outcome::TimedOut,Release::Confirmed,&[Error::Deadline],true,false);
}

/// RT-I02-017: deadline after.
#[test]
fn rt_i02_017_deadline_after() {
    failure(interrupted(Point::AcceptResult(Person::B),1001,false,Proof::Confirmed),Outcome::TimedOut,Release::Confirmed,&[Error::Deadline],true,false);
}

/// RT-I02-018: cancel infer a.
#[test]
fn rt_i02_018_cancel_infer_a() {
    failure(interrupted(Point::Stage(Person::A,Stage::Infer),100,true,Proof::Confirmed),Outcome::Cancelled,Release::Confirmed,&[Error::Cancelled],false,true);
}

/// RT-I02-019: cancel waiting child.
#[test]
fn rt_i02_019_cancel_waiting_child() {
    failure(interrupted(Point::WaitingChild,100,true,Proof::Confirmed),Outcome::Cancelled,Release::Confirmed,&[Error::Cancelled],true,false);
}

/// RT-I02-020: simultaneous cancel timeout.
#[test]
fn rt_i02_020_simultaneous_cancel_timeout() {
    failure(interrupted(Point::Stage(Person::B,Stage::Infer),1000,true,Proof::Confirmed),Outcome::TimedOut,Release::Confirmed,&[Error::Deadline],true,true);
}

/// RT-I02-021: release unknown quarantines.
#[test]
fn rt_i02_021_release_unknown_quarantines() {
    let mut v=failed_stage(Person::B,Stage::Infer,Proof::Missing);v.attempt_next=true;failure(v,Outcome::Unknown,Release::Unknown,&[Error::BackendFailure],true,true);
}

/// RT-I02-022: timeout unknown quarantines.
#[test]
fn rt_i02_022_timeout_unknown_quarantines() {
    let mut v=interrupted(Point::Stage(Person::A,Stage::Infer),1000,false,Proof::Missing);v.attempt_next=true;failure(v,Outcome::Unknown,Release::Unknown,&[Error::Deadline],false,true);
}

/// RT-I02-023: cancel unknown quarantines.
#[test]
fn rt_i02_023_cancel_unknown_quarantines() {
    let mut v=interrupted(Point::Stage(Person::B,Stage::Infer),100,true,Proof::Missing);v.attempt_next=true;failure(v,Outcome::Unknown,Release::Unknown,&[Error::Cancelled],true,true);
}

/// RT-I03-001: health normal.
#[test]
fn rt_i03_001_health_normal() {
    one_wire(Api::Health,Reply::normal(api_body(Api::Health)),true,500);
}

/// RT-I03-002: props normal.
#[test]
fn rt_i03_002_props_normal() {
    one_wire(Api::Props,Reply::normal(api_body(Api::Props)),true,500);
}

/// RT-I03-003: applytemplate normal.
#[test]
fn rt_i03_003_applytemplate_normal() {
    one_wire(Api::ApplyTemplate,Reply::normal(api_body(Api::ApplyTemplate)),true,500);
}

/// RT-I03-004: tokenize normal.
#[test]
fn rt_i03_004_tokenize_normal() {
    one_wire(Api::Tokenize,Reply::normal(api_body(Api::Tokenize)),true,500);
}

/// RT-I03-005: completion normal.
#[test]
fn rt_i03_005_completion_normal() {
    one_wire(Api::Completion,Reply::normal(api_body(Api::Completion)),true,500);
}

/// RT-I03-006: five endpoints order.
#[test]
fn rt_i03_006_five_endpoints_order() {
    wire_case(APIS.iter().enumerate().map(|(i,a)|wire_request(*a,i as u64+1)).collect(),APIS.iter().map(|a|Reply::normal(api_body(*a))).collect(),true,500);
}

/// RT-I03-007: redirect local.
#[test]
fn rt_i03_007_redirect_local() {
    let mut r=Reply::normal(api_body(Api::Health));r.status=302;r.location=Some("/props".into());one_wire(Api::Health,r,false,500);
}

/// RT-I03-008: redirect tcp.
#[test]
fn rt_i03_008_redirect_tcp() {
    let mut r=Reply::normal(api_body(Api::Health));r.status=302;r.location=Some("http://127.0.0.1:9/".into());one_wire(Api::Health,r,false,500);
}

/// RT-I03-009: split response.
#[test]
fn rt_i03_009_split_response() {
    let mut r=Reply::normal(api_body(Api::Health));let data=r.fragments.pop().unwrap();r.fragments=data.chunks(7).map(|x|x.to_vec()).collect();r.fragment_delay_ms=5;one_wire(Api::Health,r,true,500);
}

/// RT-I03-010: no content length.
#[test]
fn rt_i03_010_no_content_length() {
    let mut r=Reply::normal(api_body(Api::Health));r.declared=None;one_wire(Api::Health,r,true,500);
}

/// RT-I03-011: incomplete body.
#[test]
fn rt_i03_011_incomplete_body() {
    let mut r=Reply::normal(api_body(Api::Health));r.declared=Some(r.declared.unwrap()+10);one_wire(Api::Health,r,false,500);
}

/// RT-I03-012: connection closed.
#[test]
fn rt_i03_012_connection_closed() {
    let mut r=Reply::normal(api_body(Api::Health));r.close_without_response=true;one_wire(Api::Health,r,false,500);
}

/// RT-I03-013: http error.
#[test]
fn rt_i03_013_http_error() {
    let mut r=Reply::normal(api_body(Api::Health));r.status=500;one_wire(Api::Health,r,false,500);
}

/// RT-I03-014: response before timeout.
#[test]
fn rt_i03_014_response_before_timeout() {
    let mut r=Reply::normal(api_body(Api::Health));r.delay_ms=20;one_wire(Api::Health,r,true,500);
}

/// RT-I03-015: response after timeout.
#[test]
fn rt_i03_015_response_after_timeout() {
    let mut r=Reply::normal(api_body(Api::Health));r.delay_ms=400;one_wire(Api::Health,r,false,100);
}

/// RT-I03-016: body 262143.
#[test]
fn rt_i03_016_body_262143() {
    one_wire(Api::Health,Reply::normal(sized_body(262143)),true,500);
}

/// RT-I03-017: body 262144.
#[test]
fn rt_i03_017_body_262144() {
    one_wire(Api::Health,Reply::normal(sized_body(262144)),true,500);
}

/// RT-I03-018: body 262145.
#[test]
fn rt_i03_018_body_262145() {
    one_wire(Api::Health,Reply::normal(sized_body(262145)),false,500);
}

/// RT-I03-019: split oversize without length.
#[test]
fn rt_i03_019_split_oversize_without_length() {
    let mut r=Reply::normal(sized_body(LIMIT+1));let data=r.fragments.pop().unwrap();r.fragments=data.chunks(65536).map(|x|x.to_vec()).collect();r.declared=None;r.fragment_delay_ms=2;one_wire(Api::Health,r,false,500);
}

/// RT-I04-001: normal stop.
#[test]
fn rt_i04_001_normal_stop() {
    os_case(OsMode::NormalStop,Release::Confirmed,true);
}

/// RT-I04-002: parent abnormal stop.
#[test]
fn rt_i04_002_parent_abnormal_stop() {
    os_case(OsMode::ParentAbnormal,Release::Confirmed,true);
}

/// RT-I04-003: child alive interim.
#[test]
fn rt_i04_003_child_alive_interim() {
    os_case(OsMode::ChildAliveAtCheck,Release::Confirmed,true);
}

/// RT-I04-004: missing user manager.
#[test]
fn rt_i04_004_missing_user_manager() {
    os_case(OsMode::MissingUserManager,Release::NotStarted,false);
}

/// RT-I04-005: missing memory controller.
#[test]
fn rt_i04_005_missing_memory_controller() {
    os_case(OsMode::MissingMemoryController,Release::NotStarted,false);
}

/// RT-I04-006: unowned scope.
#[test]
fn rt_i04_006_unowned_scope() {
    os_case(OsMode::UnownedScope,Release::NotStarted,false);
}

/// RT-I05-001: late start confirmed.
#[test]
fn rt_i05_001_late_start_confirmed() {
    disruption(Disruption::LateStart,Some(150),Some(200),Release::Confirmed);
}

/// RT-I05-002: late start unconfirmed.
#[test]
fn rt_i05_002_late_start_unconfirmed() {
    disruption(Disruption::LateStart,Some(150),None,Release::Unknown);
}

/// RT-I05-003: supervision interrupted.
#[test]
fn rt_i05_003_supervision_interrupted() {
    disruption(Disruption::SupervisionInterrupted,None,None,Release::Unknown);
}

/// RT-I05-004: communication interrupted confirmed.
#[test]
fn rt_i05_004_communication_interrupted_confirmed() {
    disruption(Disruption::CommunicationInterrupted,None,Some(200),Release::Confirmed);
}

/// RT-I05-005: communication interrupted unknown.
#[test]
fn rt_i05_005_communication_interrupted_unknown() {
    disruption(Disruption::CommunicationInterrupted,None,None,Release::Unknown);
}

/// RT-I05-006: missing owner.
#[test]
fn rt_i05_006_missing_owner() {
    disruption(Disruption::MissingOwner,None,None,Release::Unknown);
}

/// RT-I05-007: missing events.
#[test]
fn rt_i05_007_missing_events() {
    disruption(Disruption::MissingCgroupEvents,None,None,Release::Unknown);
}

/// RT-I05-008: missing child termination.
#[test]
fn rt_i05_008_missing_child_termination() {
    disruption(Disruption::MissingChildTermination,None,None,Release::Unknown);
}

/// RT-I05-009: stop ack only.
#[test]
fn rt_i05_009_stop_ack_only() {
    disruption(Disruption::StopAckOnly,None,None,Release::Unknown);
}

/// RT-I05-010: proof before deadline.
#[test]
fn rt_i05_010_proof_before_deadline() {
    disruption(Disruption::LateStart,Some(150),Some(60099),Release::Confirmed);
}

/// RT-I05-011: proof equal deadline.
#[test]
fn rt_i05_011_proof_equal_deadline() {
    disruption(Disruption::LateStart,Some(150),Some(60100),Release::Unknown);
}

/// RT-I05-012: proof after deadline.
#[test]
fn rt_i05_012_proof_after_deadline() {
    disruption(Disruption::LateStart,Some(150),Some(60101),Release::Unknown);
}

/// RT-I06-001: stable unit tests.
#[test]
fn rt_i06_001_stable_unit_tests() {
    coverage_case(CoverageEvidence::UnitStable);
}

/// RT-I06-002: instrumented unit tests.
#[test]
fn rt_i06_002_instrumented_unit_tests() {
    coverage_case(CoverageEvidence::UnitInstrumented);
}

/// RT-I06-003: all product files.
#[test]
fn rt_i06_003_all_product_files() {
    coverage_case(CoverageEvidence::FileInventory);
}

/// RT-I06-004: raw html text and gate.
#[test]
fn rt_i06_004_raw_html_text_and_gate() {
    coverage_case(CoverageEvidence::RawAndReports);
}

/// RT-I06-005: az05 separate regression.
#[test]
fn rt_i06_005_az05_separate_regression() {
    coverage_case(CoverageEvidence::AzRegression);
}

/// RT-T04-H01: established S1/S2/S3 fixture assignments, raw canaries.
#[test]
fn rt_t04_h01_activity_fixture() {
    let a=activity(Scenario::S1);let b=activity(Scenario::S2);let c=activity(Scenario::S3);
    assert_eq!(a.run.config.registry.experts.len(),1);
    assert_eq!(b.run.config.registry.experts[1].model,"M1");
    assert_eq!(c.run.config.registry.experts[1].model,"M2");
    assert_ne!(c.run.a_work,c.run.b_work);assert_eq!(c.run.g,prior::G);
}
/// A raw fixture-only client; never a replacement for the product client.
fn fixture_exchange(path:&std::path::Path,request:&[u8])->Vec<u8> {
    use std::io::{Read,Write};
    use std::os::unix::net::UnixStream;
    let mut stream=UnixStream::connect(path).expect("fixture socket");
    stream.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
    stream.set_write_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
    stream.write_all(request).unwrap();
    let mut response=vec![];
    // Bound even the independent smoke client's read.
    stream.take((LIMIT+16384) as u64).read_to_end(&mut response).unwrap();
    response
}
/// RT-T04-H02: actual Unix listener captures a GET, returns known raw bytes.
#[test]
fn rt_t04_h02_unix_get_fixture() {
    let expected=api_body(Api::Health);
    let server=Server::start(vec![Reply::normal(expected.clone())]).unwrap();
    let path=server.path().to_path_buf();
    let reply=fixture_exchange(&path,b"GET /health HTTP/1.1\r\nHost: local\r\nConnection: close\r\n\r\n");
    assert!(reply.ends_with(&expected));
    let log=server.finish();assert!(log.errors.is_empty());assert_eq!(log.response_write_errors,0);
    assert_eq!(log.requests.len(),1);assert_eq!(log.requests[0].method,"GET");
    assert_eq!(log.requests[0].path,"/health");assert_eq!(log.requests[0].version,"HTTP/1.1");
    assert!(!path.exists());assert!(!path.parent().unwrap().exists());
}
/// RT-T04-H03: real request body capture and multiple response writes.
#[test]
fn rt_t04_h03_unix_split_fixture() {
    let expected=api_body(Api::Tokenize);let mut reply=Reply::normal(expected.clone());
    reply.fragments=expected.chunks(4).map(|v|v.to_vec()).collect();reply.fragment_delay_ms=5;
    let server=Server::start(vec![reply]).unwrap();
    let request=wire_request(Api::Tokenize,1);
    let mut bytes=format!("POST /tokenize HTTP/1.1\r\nHost: local\r\nContent-Length: {}\r\n\r\n",request.body.len()).into_bytes();
    bytes.extend(&request.body);
    let response=fixture_exchange(server.path(),&bytes);
    assert!(response.ends_with(&expected));let log=server.finish();
    assert!(log.errors.is_empty());assert_eq!(log.requests.len(),1);
    assert_eq!(log.requests[0].path,"/tokenize");assert_eq!(log.requests[0].body,request.body);
}
/// RT-T04-H04: fixture catches an actual extra request and deletes only its
/// own private socket/directory on shutdown.
#[test]
fn rt_t04_h04_extra_request_fixture() {
    let server=Server::start(vec![Reply::normal(api_body(Api::Health))]).unwrap();
    let path=server.path().to_path_buf();
    let request=b"GET /health HTTP/1.1\r\nHost: local\r\n\r\n";
    let _=fixture_exchange(&path,request);let _=fixture_exchange(&path,request);
    let log=server.finish();assert_eq!(log.requests.len(),2);
    assert_eq!(log.errors,vec!["unexpected extra request"]);
    assert!(!path.exists());
}
/// RT-T04-H05: byte boundary and independent operation identity fixtures.
#[test]
fn rt_t04_h05_body_fixture() {
    for n in [LIMIT-1,LIMIT,LIMIT+1]{assert_eq!(sized_body(n).len(),n);}
    let a=wire_request(Api::Completion,17);let b=wire_request(Api::Completion,18);
    assert_eq!(a.body,b.body);assert_ne!(a.operation,b.operation);
}
/// RT-T04-H06: independent raw stage error and clock mutation. No systemd
/// action or child process is executed by this preparation control.
#[test]
fn rt_t04_h06_interruption_fixture() {
    let mut v=failed_stage(Person::B,Stage::Infer,Proof::Missing);
    v.attempt_next=true;assert!(v.attempt_next);
    assert_eq!(v.run.failure.as_ref().unwrap().person,Person::B);
    assert_eq!(v.run.cleanup,Proof::Missing);
    let w=interrupted(Point::Stage(Person::A,Stage::Infer),1000,true,Proof::Confirmed);
    assert_eq!(w.run.signals[0].at_ms,w.run.activity_ms);
    assert!(w.run.signals[0].cancel);assert!(w.run.late_text.is_some());
}
