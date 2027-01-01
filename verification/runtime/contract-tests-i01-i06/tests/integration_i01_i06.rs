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
mod checks;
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
    let run=input.run.clone();let scenario=run.config.scenario;let edit=input.response_edit.clone();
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
    assert_eq!(v.artifact_registrations,report.artifacts);
    assert_eq!(v.delivered_requests,report.tasks.iter().map(|t|t.request.clone()).collect::<Vec<_>>());
    assert_eq!(o.budget_used,count as u64);
    assert!(!v.events.iter().any(|e|matches!(e,Event::ArtifactUpdated(_)|Event::ArtifactRemoved(_))));
    let reg_ids=v.events.iter().filter_map(|e|match e{Event::ArtifactRegistered(id)=>Some(id),_=>None}).collect::<Vec<_>>();
    assert_eq!(reg_ids,v.artifact_registrations.iter().map(|a|&a.id).collect::<Vec<_>>());
    checks::check_g(&[g.clone()],&[v.artifact_registrations[0].clone()],
        &v.events.iter().filter(|e|!matches!(e,Event::ArtifactRegistered(id) if id!=&g.id)).cloned().collect::<Vec<_>>(),&run.g,true);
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
        if let Some(ref edit)=edit {
            checks::check_edit(&o.raw_responses,edit,&ops[1],&Some(e.id.clone()),&run.e);
            checks::check_parent_wake(&o.parent_wakes,&v.events,&root.request.id,&child.request.id);
        }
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
    // Real release ownership and actual next LOAD must share the ordered
    // journal; an event name or final READY alone is insufficient.
    assert_eq!(o.release_owners.len(),count);
    assert!(o.release_trace.windows(2).all(|w|w[0].at_ms<=w[1].at_ms));
    assert!(o.release_trace.iter().all(|e|o.release_owners.contains(&e.owner)));
    for (i,person) in [Person::A,Person::B].into_iter().take(count).enumerate() {
        let owner=&o.release_owners[i];
        assert_eq!(owner.person,person);
        let unload=v.calls.iter().find(|c|c.person==person&&c.stage==Stage::Unload).unwrap();
        assert_eq!(unload.operation.as_ref(),Some(&owner.operation));
        assert!(!owner.unit.is_empty()&&!owner.scope.is_empty()&&!owner.invocation.is_empty()&&!owner.socket.is_empty());
        let trace=o.release_trace.iter().filter(|e|&e.owner==owner).cloned().collect::<Vec<_>>();
        let start=trace.first().expect("release journal").at_ms;
        let next=if person==Person::A&&two {
            Some(v.calls.iter().find(|c|c.person==Person::B&&c.stage==Stage::Load).unwrap().operation.as_ref().expect("actual next LOAD operation"))
        } else {None};
        checks::check_release(&trace,owner,Release::Confirmed,None,start,start+run.grace_ms,false,None,None,next);
        if let Some(op)=next {
            let begin=o.release_trace.iter().position(|e|e.event==ReleaseEvent::NextBegin(op.clone())).unwrap();
            let next_cleanup=o.release_trace.iter().position(|e|e.owner.person==Person::B).unwrap();
            assert!(begin<next_cleanup);
        }
    }
    assert!(o.next.is_none());
}
/// Cross-module failure: original cause, partial result and stopping are
/// separate from physical release. No expected outcome enters the binding.
fn failure(input:ActivityInput, outcome:Outcome, release:Release, causes:&[Error], g:bool, stop:bool) {
    let next=input.attempt_next;let fault=input.run.failure.clone();let signals=input.run.signals.clone();
    let run=input.run.clone();let edit=input.response_edit.clone();
    let o=target::activity(input);
    let v=&o.first;let report=&v.report;
    assert_eq!((report.outcome,report.release),(outcome,release));
    checks::check_cause(report.cause,causes);
    assert_eq!(v.retries,0);assert!(v.untrusted_os_calls.is_empty());
    checks::check_g(&report.artifacts,&v.artifact_registrations,&v.events,&run.g,g);
    if let Some(ref edit)=edit {
        let operation=v.calls.iter().find(|c|c.person==Person::B&&c.stage==Stage::Infer).unwrap().operation.as_ref().unwrap();
        let original=&o.raw_responses.first().expect("actual B reply").original.artifact;
        if let Some(id)=original {
            assert_eq!((&id.execution,id.activity),(&rt::r(0).execution,1));
            assert!(id.number>0 && report.artifacts.iter().all(|a|a.id!=*id));
        }
        checks::check_edit(&o.raw_responses,edit,operation,original,&run.e);
        assert_eq!(o.budget_used,2);
        assert_eq!(v.delivered_requests.len(),2);
        assert_eq!(v.accepted_count,2);
        assert_eq!(v.calls.iter().filter(|c|c.person==Person::B&&c.stage==Stage::Infer).count(),1);
        assert!(!v.events.contains(&Event::ResponseAccepted(rt::r(2))));
    }
    // A never admitted B: the planned child is skipped without delivery
    // or budget charge, even when G was accepted before A's failed UNLOAD.
    let a_failed=fault.as_ref().is_some_and(|f|f.person==Person::A)
        ||signals.iter().any(|s|matches!(s.point,Point::Stage(Person::A,_)|Point::AcceptResult(Person::A)));
    if a_failed {
        let b=report.tasks.iter().find(|t|t.request.recipient=="reviewer").expect("planned B");
        checks::check_b_skipped(b,&v.delivered_requests,o.budget_used);
        assert_eq!(v.accepted_count,1);
        assert!(v.calls.iter().all(|c|c.person==Person::A));
        assert!(v.inputs.iter().all(|i|i.person==Person::A));
        assert!(!v.events.iter().any(|e|matches!(e,Event::RequestAccepted(id) if id==&b.request.id)));
    }
    if g {
        let infer=v.calls.iter().find(|c|c.person==Person::A&&c.stage==Stage::Infer).unwrap();
        let unload=v.calls.iter().find(|c|c.person==Person::A&&c.stage==Stage::Unload).unwrap();
        let accept=Event::InferAccepted(Person::A,rt::r(1),infer.operation.clone().unwrap());
        let register=Event::ArtifactRegistered(report.artifacts[0].id.clone());
        assert_eq!(v.events.iter().filter(|e|**e==accept).count(),1);
        assert!(event_index(&v.events,accept)<event_index(&v.events,register.clone()));
        assert!(event_index(&v.events,register)<event_index(&v.events,Event::Call(unload.clone())));
    }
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
    if release==Release::NotStarted {assert!(v.calls.is_empty());assert!(v.stop_requests.is_empty());assert!(v.delivered_requests.is_empty());assert_eq!(o.budget_used,0);}
    if release==Release::Unknown {assert_eq!(v.final_slot,Slot::Quarantined);}
    if release==Release::Confirmed {assert_eq!(v.final_slot,Slot::Ready);}
    if next {
        let n=o.next.expect("next activity observation");
        assert_eq!(n.report.outcome,Outcome::Rejected);assert_eq!(n.report.release,Release::NotStarted);
        assert_eq!(o.next_backend_begins,0);assert!(n.calls.is_empty());assert!(n.delivered_requests.is_empty());assert!(n.artifact_registrations.is_empty());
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
    let reply_shapes=replies.iter().map(|r|(r.status,r.declared,r.close_without_response,r.delay_ms)).collect::<Vec<_>>();
    let server=Server::start(replies).expect("independent Unix fixture");
    // Independent monotonic clock around actual client invocation. A raw
    // body is passed through the transport; this is not JSON serialization
    // ordering. The outer budget is fixed before entering the binding.
    let outer=timeout_ms*requests.len() as u64+1000;
    let clock=std::time::Instant::now();
    let observed=target::wire(server.path(),WireInput{requests:requests.clone(),timeout_ms});
    checks::check_elapsed(clock.elapsed().as_millis(),outer);
    let log=server.finish();
    assert!(log.errors.is_empty(),"fixture errors: {:?}",log.errors);
    assert_eq!(log.requests.len(),requests.len());assert_eq!(observed.attempts,requests.len());
    assert_eq!(log.response_bytes.len(),requests.len());
    assert_eq!((observed.non_unix_attempts,observed.proxy_attempts),(0,0));
    assert!(observed.peak_retained_body_bytes<=LIMIT);
    assert_eq!(observed.request_timeouts_ms.len(),requests.len());
    assert!(observed.request_timeouts_ms.iter().all(|v|*v>0&&*v<=timeout_ms));
    for (actual,req) in log.requests.iter().zip(&requests) {
        assert_eq!((actual.method.as_str(),actual.path.as_str(),actual.version.as_str()),
            (req.api.method(),req.api.path(),"HTTP/1.1"));
        assert!(actual.raw_head.starts_with(format!("{} {} HTTP/1.1\r\n",req.api.method(),req.api.path()).as_bytes()));
        assert_eq!(actual.body,req.body);
    }
    if success {
        assert_eq!(log.response_write_errors,0);
        assert!(observed.error.is_none());assert_eq!(observed.results.len(),requests.len());
        for (((result,req),body),raw) in observed.results.iter().zip(&requests).zip(expected).zip(&log.response_bytes) {
            let end=raw.windows(4).position(|b|b==b"\r\n\r\n").expect("raw HTTP response header")+4;
            assert_eq!(&raw[end..],body.as_slice());
            assert_eq!(result.operation,req.operation);assert_eq!(result.body,raw[end..]);
        }
    } else {
        assert!(observed.error.is_some());assert!(observed.results.is_empty());
        // Immediate HTTP errors/framing stimuli must reach the actual socket
        // before rejection. Delayed and deliberate-close stimuli must not
        // be falsely treated as a valid delivered response.
        for ((status,length,close,delay),raw) in reply_shapes.iter().zip(&log.response_bytes) {
            if *close || *delay>timeout_ms {assert!(raw.is_empty());}
            else {
                assert!(raw.starts_with(format!("HTTP/1.1 {status} fixture\r\n").as_bytes()));
                if let Some(n)=length {
                    let header=raw.windows(4).position(|w|w==b"\r\n\r\n").expect("actual response header");
                    let header=std::str::from_utf8(&raw[..header]).unwrap();
                    assert!(header.lines().any(|line|line.trim_end_matches('\r')==format!("Content-Length: {n}")));
                }
            }
        }
    }
}
fn one_wire(api:Api,reply:Reply,success:bool,timeout:u64) {
    wire_case(vec![wire_request(api,19)],vec![reply],success,timeout);
}
fn os_case(mode:OsMode,expected:Release,ran:bool) {
    let plan=target::os_plan(mode);
    let o=target::os(OsInput{mode},&plan);
    match &o.disposition {
        OsDisposition::PreconditionMissing(reason)=>{
            assert!(!reason.is_empty());
            // NOT_RUN must not be reported as a libtest success.
            panic!("RT_ENVIRONMENT_NOT_RUN: {}",reason);
        },
        OsDisposition::Executed=>assert!(ran),
        OsDisposition::IntentionalRejection=>assert!(!ran),
    }
    assert_eq!(o.ran,ran);
    assert!(!o.actions.iter().any(|a|matches!(a,OsAction::StopForeign|OsAction::ModifyForeign|OsAction::StartNext)));
    if !ran {
        assert!(o.missing_precondition.is_some());assert!(o.scope.is_none());
        assert!(o.driver_evidence.is_none());
        let probe=o.rejection_evidence.as_ref().expect("actual deliberate precondition observation");
        assert_eq!(&probe.plan,&plan);
        checks::check_elapsed(u128::from(probe.finished_ms.checked_sub(probe.started_ms).expect("driver clock")),plan.outer_deadline_ms);
        match mode {
            OsMode::MissingUserManager=>assert!(!probe.user_manager_available),
            OsMode::MissingMemoryController=>assert!(probe.user_manager_available&&!probe.memory_controller_available),
            OsMode::UnownedScope=>assert!(probe.user_manager_available&&probe.memory_controller_available&&!probe.owned_scope),
            _=>panic!("not a deliberate rejection case"),
        }
        assert!(!o.actions.contains(&OsAction::CreateOwned));
        assert!(!o.actions.contains(&OsAction::StopOwned));
        assert_eq!(o.release,Release::NotStarted);
        return;
    }
    // Missing actual capability is not a PASS of an executed I04 case.
    assert!(o.missing_precondition.is_none());assert!(o.rejection_evidence.is_none());
    assert_eq!(o.outer_deadline_ms,plan.outer_deadline_ms);
    checks::check_elapsed(u128::from(o.elapsed_ms),plan.outer_deadline_ms);
    let scope=o.scope.expect("actual independent unit/cgroup evidence");
    assert!(!scope.unit.is_empty()&&!scope.invocation.is_empty()&&!scope.cgroup.is_empty());
    checks::check_os(&plan,o.driver_evidence.as_ref().expect("independent driver evidence"),&scope);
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
    let owner=checks::disruption_owner();
    let o=target::disruption(DisruptionInput{event,cause:Error::BackendFailure,at_ms:100,grace_ms:60_000,owner:owner.clone(),
        late_start_ms:late,complete_proof_ms:proof,attempt_next:expected==Release::Unknown});
    checks::check_release(&o.trace,&owner,expected,Some(Error::BackendFailure),100,60_100,true,late,proof,None);
    assert_eq!(o.trace.iter().filter_map(|e|if e.event==ReleaseEvent::StopRequested{Some(e.at_ms)}else{None}).collect::<Vec<_>>(),o.stop_requests_at);
    assert_eq!(o.trace.iter().find(|e|matches!(e.event,ReleaseEvent::Reported(..))).unwrap().at_ms,o.reported_ms);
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
            let names=[include_str!("../../contract-tests/case-index.json"),
                include_str!("../../contract-tests-u09-u27/case-index.json"),
                include_str!("../../contract-tests-a01-a23/case-index.json")];
            let expected=names.iter().flat_map(|json|json.lines().filter_map(|line|line.trim().strip_prefix("\"name\": \"").and_then(|s|s.trim_end_matches(',').strip_suffix('"')))).collect::<std::collections::BTreeSet<_>>();
            assert_eq!(expected.len(),722);
            let actual=o.unit_cases.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>();
            assert_eq!(o.unit_cases.len(),722);assert_eq!(actual,expected);
        }
        CoverageEvidence::FileInventory=>{
            assert!(o.exact_inventory);
            assert!(o.approved_scope_sha256.as_ref().is_some_and(|s|s.len()==64));
            assert_eq!(o.approved_scope_sha256,o.checked_scope_sha256);
        },
        CoverageEvidence::RawAndReports=>{assert_eq!(o.gate_exit,Some(0));assert!(o.json&&o.html&&o.text);assert!(o.exact_inventory);
            assert_eq!(o.gate_invocations,1);
            assert!(o.run_manifest_sha256.as_ref().is_some_and(|s|s.len()==64));
            assert!(o.approved_scope_sha256.as_ref().is_some_and(|s|s.len()==64));
            assert_eq!(o.approved_scope_sha256,o.checked_scope_sha256);
        }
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
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::ForeignOperation(rt::r(999)));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch],true,false);
}

/// RT-I02-004: foreign activity.
#[test]
fn rt_i02_004_foreign_activity() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::ForeignActivity(rt::Ref{execution:"other".into(),activity:99,number:2}));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch],true,false);
}

/// RT-I02-005: wrong expert model.
#[test]
fn rt_i02_005_wrong_expert_model() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::WrongModel("other-model".into()));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ModelMismatch],true,false);
}

/// RT-I02-006: wrong request.
#[test]
fn rt_i02_006_wrong_request() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::WrongRequest(rt::r(999)));failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch],true,false);
}

/// RT-I02-007: unknown artifact.
#[test]
fn rt_i02_007_unknown_artifact() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::UnknownArtifact(rt::r(999)));failure(v,Outcome::Failed,Release::Confirmed,&[Error::InvalidReference],true,false);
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

/// RT-I02-024: A accepted G, UNLOAD fails with confirmed release.
#[test]
fn rt_i02_024_a_unload_failure_confirmed() {
    failure(failed_stage(Person::A,Stage::Unload,Proof::Confirmed),Outcome::Failed,Release::Confirmed,&[Error::BackendFailure],true,true);
}

/// RT-I02-025: A accepted G, UNLOAD fails with unknown release; no next begin.
#[test]
fn rt_i02_025_a_unload_failure_unknown() {
    let mut v=failed_stage(Person::A,Stage::Unload,Proof::Missing);v.attempt_next=true;
    failure(v,Outcome::Unknown,Release::Unknown,&[Error::BackendFailure],true,true);
}

/// RT-I02-026: Only B's expert identity is corrupted.
#[test]
fn rt_i02_026_wrong_expert() {
    let mut v=activity(Scenario::S2);v.response_edit=Some(ResponseEdit::WrongExpert("other-expert".into()));
    failure(v,Outcome::Failed,Release::Confirmed,&[Error::ResponseMismatch],true,false);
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
    assert_eq!(log.response_bytes,vec![reply]);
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

/// Independent synthetic observations; these are never product PASS.
/// RT-T05-C16: valid correlated release, including late start and re-stop.
fn release_control()->(Owner,Vec<TimedEvent>) {
    let owner=checks::disruption_owner();
    let facts=ReleaseFacts{owner_present:true,scope_retained:true,start_terminal:true,
        stop_terminal:true,pending_start:false,cgroup_events:Some(b"populated 0\nfrozen 0\n".to_vec()),
        live_children:vec![],clients_done:true};
    let trace=vec![(100,ReleaseEvent::CleanupStarted{deadline_ms:60100}),
        (100,ReleaseEvent::StopRequested),(150,ReleaseEvent::LateStart),
        (150,ReleaseEvent::StopRequested),(60099,ReleaseEvent::Proof(facts)),
        (60099,ReleaseEvent::SocketRemoved),(60099,ReleaseEvent::ReservationReleased),
        (60099,ReleaseEvent::ProofAccepted),(60099,ReleaseEvent::Ready),
        (60099,ReleaseEvent::Reported(Release::Confirmed,Some(Error::BackendFailure))),
        (60099,ReleaseEvent::NextBegin(rt::r(9)))].into_iter()
        .map(|(at_ms,event)|TimedEvent{at_ms,event,owner:owner.clone()}).collect();
    (owner,trace)
}
fn verify_release_control(owner:&Owner,trace:&[TimedEvent]) {
    checks::check_release(trace,owner,Release::Confirmed,Some(Error::BackendFailure),100,60100,true,Some(150),Some(60099),Some(&rt::r(9)));
}
/// Assert independent rejection by the exact helper invoked by numbered cases.
fn rejects(f:impl FnOnce()+std::panic::UnwindSafe) {assert!(std::panic::catch_unwind(f).is_err());}
#[test]
fn rt_t04_h07_release_valid() {let(o,t)=release_control();verify_release_control(&o,&t);}
#[test]
fn rt_t04_h08_release_ready_before_proof() {
    let(o,mut t)=release_control();t.swap(7,8);rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h09_release_socket_missing() {
    let(o,mut t)=release_control();t.remove(5);rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h10_release_reservation_missing() {
    let(o,mut t)=release_control();t.remove(6);rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h11_release_equal_deadline() {
    let(o,mut t)=release_control();for row in &mut t[7..]{row.at_ms=60100;}rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h12_release_after_deadline() {
    let(o,mut t)=release_control();for row in &mut t[7..]{row.at_ms=60101;}rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h13_release_late_stop_missing() {
    let(o,mut t)=release_control();t.remove(3);rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h14_release_foreign_owner() {
    let(o,mut t)=release_control();t[4].owner.invocation="other".into();rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h15_release_next_early() {
    let(o,mut t)=release_control();t.swap(7,10);rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h16_release_live_child() {
    let(o,mut t)=release_control();if let ReleaseEvent::Proof(f)=&mut t[4].event{f.live_children.push(55);}
    rejects(||verify_release_control(&o,&t));
}
#[test]
fn rt_t04_h17_release_original_cause() {
    let(o,mut t)=release_control();t[9].event=ReleaseEvent::Reported(Release::Confirmed,Some(Error::TerminationUnknown));
    rejects(||verify_release_control(&o,&t));
}
fn g_control()->(Vec<rt::Artifact>,Vec<Event>) {
    let g=rt::g_artifact();(vec![g.clone()],vec![Event::ArtifactRegistered(g.id)])
}
#[test]
fn rt_t04_h18_g_valid() {let(g,e)=g_control();checks::check_g(&g,&g,&e,prior::G,true);}
#[test]
fn rt_t04_h19_g_wrong_activity() {
    let(g,e)=g_control();let mut a=g.clone();a[0].id.activity=99;
    rejects(||checks::check_g(&a,&a,&[Event::ArtifactRegistered(a[0].id.clone())],prior::G,true));
    assert_eq!(e.len(),1);
}
#[test]
fn rt_t04_h20_g_wrong_creator() {
    let(mut g,e)=g_control();g[0].creator="other".into();rejects(||checks::check_g(&g,&g,&e,prior::G,true));
}
#[test]
fn rt_t04_h21_g_wrong_text() {
    let(mut g,e)=g_control();g[0].text="other".into();rejects(||checks::check_g(&g,&g,&e,prior::G,true));
}
#[test]
fn rt_t04_h22_g_lost() {let(g,e)=g_control();rejects(||checks::check_g(&[],&g,&e,prior::G,true));}
#[test]
fn rt_t04_h23_g_re_registered() {
    let(g,mut e)=g_control();e.push(e[0].clone());rejects(||checks::check_g(&g,&g,&e,prior::G,true));
}
#[test]
fn rt_t04_h24_g_replaced() {
    let(g,mut e)=g_control();e.push(Event::ArtifactUpdated(g[0].id.clone()));rejects(||checks::check_g(&g,&g,&e,prior::G,true));
}
fn response_control()->Vec<ResponseDelivery> {
    let r=Envelope{activity:rt::r(0),request:rt::r(2),operation:rt::r(7),
        expert:"reviewer".into(),model:"M1".into(),artifact:Some(rt::r(8)),content:prior::E.into()};
    vec![ResponseDelivery{original:r.clone(),received:r.clone(),accepted:true,budget_before:2,budget_after:2},
         ResponseDelivery{original:r.clone(),received:r,accepted:false,budget_before:2,budget_after:2}]
}
fn verify_duplicate(rows:&[ResponseDelivery]) {checks::check_edit(rows,&ResponseEdit::Duplicate,&rt::r(7),&Some(rt::r(8)),prior::E);}
#[test]
fn rt_t04_h25_duplicate_valid() {verify_duplicate(&response_control());}
#[test]
fn rt_t04_h26_duplicate_not_delivered() {let mut r=response_control();r.pop();rejects(||verify_duplicate(&r));}
#[test]
fn rt_t04_h27_duplicate_accepted() {let mut r=response_control();r[1].accepted=true;rejects(||verify_duplicate(&r));}
#[test]
fn rt_t04_h28_duplicate_budget_changed() {let mut r=response_control();r[1].budget_after=3;rejects(||verify_duplicate(&r));}
#[test]
fn rt_t04_h29_response_wrong_expert_only() {
    let mut r=response_control();r.pop();r[0].received.expert="other-expert".into();r[0].accepted=false;
    checks::check_edit(&r,&ResponseEdit::WrongExpert("other-expert".into()),&rt::r(7),&Some(rt::r(8)),prior::E);
    let mut bad=r.clone();bad[0].received.model="other-model".into();
    rejects(||checks::check_edit(&bad,&ResponseEdit::WrongExpert("other-expert".into()),&rt::r(7),&Some(rt::r(8)),prior::E));
}
#[test]
fn rt_t04_h30_response_unmutated() {
    let mut r=response_control();r.pop();r[0].accepted=false;
    rejects(||checks::check_edit(&r,&ResponseEdit::WrongExpert("other-expert".into()),&rt::r(7),&Some(rt::r(8)),prior::E));
}
/// RT-T05-C09: a product's later/logged deadline cannot relax the driver bound.
#[test]
fn rt_t04_h31_outer_bound() {checks::check_elapsed(500,500);rejects(||checks::check_elapsed(501,500));}
fn os_control()->(OsPlan,OsEvidence,ScopeObservation) {
    let plan=OsPlan{scope:"/fixture/os".into(),fixture_sha256:"a".repeat(64),outer_deadline_ms:500};
    let parent=ProcessIdentity{pid:11,start_ticks:120,cgroup:plan.scope.clone(),invocation:"fixture".into()};
    let child=ProcessIdentity{pid:12,start_ticks:121,..parent.clone()};
    let scope=ScopeObservation{unit:"fixture.service".into(),invocation:"fixture".into(),cgroup:plan.scope.clone(),
        effective_memory_max:4*1024*1024*1024,effective_swap_max:0,runtime_max_ms:900000,
        nonprivileged:true,isolated:true,parent_pid:parent.pid,child_pid:child.pid};
    let e=OsEvidence{plan:plan.clone(),fixture_sha256:plan.fixture_sha256.clone(),started_ms:1,finished_ms:499,
        allocated_invocation:scope.invocation.clone(),parent:parent.clone(),child:child.clone(),
        parent_checked:parent.clone(),child_checked:child,parent_of_child:parent,
        start_job:"start-1".into(),stop_job:"stop-2".into(),
        facts:ReleaseFacts{owner_present:true,scope_retained:true,start_terminal:true,stop_terminal:true,pending_start:false,
            cgroup_events:Some(b"populated 0\n".to_vec()),live_children:vec![],clients_done:true},
        parent_exited:true,child_exited:true,socket_removed:true,reservation_released:true};
    (plan,e,scope)
}
#[test]
fn rt_t04_h32_os_valid() {let(p,e,s)=os_control();checks::check_os(&p,&e,&s);}
#[test]
fn rt_t04_h33_os_deadline_shifted() {
    let(p,mut e,s)=os_control();e.plan.outer_deadline_ms=900;e.finished_ms=800;rejects(||checks::check_os(&p,&e,&s));
}
#[test]
fn rt_t04_h34_os_pid_reused() {
    let(p,mut e,s)=os_control();e.child_checked.start_ticks+=1;rejects(||checks::check_os(&p,&e,&s));
}
#[test]
fn rt_t04_h35_os_invocation_changed() {
    let(p,mut e,s)=os_control();e.child_checked.invocation="other".into();rejects(||checks::check_os(&p,&e,&s));
}
#[test]
fn rt_t04_h36_os_scope_changed() {
    let(p,mut e,s)=os_control();e.child.cgroup="/foreign".into();rejects(||checks::check_os(&p,&e,&s));
}
#[test]
fn rt_t04_h37_duplicate_parent_woken_twice() {
    let e=vec![Event::ResponseAccepted(rt::r(2))];
    checks::check_parent_wake(&[rt::r(1)],&e,&rt::r(1),&rt::r(2));
    rejects(||checks::check_parent_wake(&[rt::r(1),rt::r(1)],&e,&rt::r(1),&rt::r(2)));
}
#[test]
fn rt_t04_h38_a_failure_b_delivered() {
    let child=rt::Task{request:rt::child_request(),state:rt::TaskState::Skipped,outcome:Some(Outcome::NotExecuted)};
    checks::check_b_skipped(&child,&[rt::root_request()],1);
    rejects(||checks::check_b_skipped(&child,&[rt::root_request(),rt::child_request()],1));
}
#[test]
fn rt_t04_h39_a_failure_b_budget() {
    let child=rt::Task{request:rt::child_request(),state:rt::TaskState::Skipped,outcome:Some(Outcome::NotExecuted)};
    rejects(||checks::check_b_skipped(&child,&[rt::root_request()],2));
}
#[test]
fn rt_t04_h40_wrong_cause_generic() {
    for cause in [Error::ResponseMismatch,Error::ModelMismatch,Error::InvalidReference] {
        checks::check_cause(Some(cause),&[cause]);
        rejects(||checks::check_cause(Some(Error::BackendFailure),&[cause]));
    }
}
