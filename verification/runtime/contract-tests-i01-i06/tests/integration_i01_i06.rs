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
    let run=input.run.clone();let edit=input.response_edit.clone();
    let o=target::activity(input);
    verify_normal(&run,edit.as_ref(),&o);
}
/// Product and synthetic normal observations use the same assertions.
fn verify_normal(run:&rt::Run,edit:Option<&ResponseEdit>,o:&ActivityObserved) {
    let scenario=run.config.scenario;let v=&o.first;let report=&v.report;
    assert_eq!(checks::route_result(run,o,scenario!=Scenario::S1,true),Ok(()));
    assert_eq!(checks::activity_release_result(run,o,false),Ok(()));
    if scenario!=Scenario::S1 {assert_eq!(checks::response_result(run,o,edit),Ok(()));}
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
    assert_eq!(r1.outcome,Outcome::Success);assert_eq!(r1.cause,None);assert_eq!(r1.artifact,Some(g.id.clone()));
    // Full record/key comparisons are performed by route_result; report array order is not a journal.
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
        let actual=&v.inputs[i];let record=report.inference.iter().find(|r|r.operation==actual.operation).expect("inference by actual operation");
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
        assert_eq!(r2.artifact,Some(e.id.clone()));assert_eq!(r2.outcome,Outcome::Success);assert_eq!(r2.cause,None);
        if let Some(edit)=edit {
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
        assert_eq!(checks::response_result(&run,&o,Some(edit)),Ok(()));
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
    if release!=Release::NotStarted {
        let b_admitted=!a_failed&&(edit.is_some()||fault.as_ref().is_some_and(|f|f.person==Person::B)
            ||signals.iter().any(|s|matches!(s.point,Point::Stage(Person::B,_)|Point::AcceptResult(Person::B)))
            ||(g&&v.delivered_requests.len()==2));
        assert_eq!(checks::route_result(&run,&o,b_admitted,g),Ok(()));
        assert_eq!(checks::activity_release_result(&run,&o,stop),Ok(()));
    } else {
        assert_eq!(checks::delivery_result(&o),Ok(()));
        assert!(o.starts.is_empty()&&o.release_owners.is_empty()&&o.release_trace.is_empty()&&o.stop_journal.is_empty());
    }
    if a_failed {
        if run.config.scenario!=Scenario::S1 {
            let b=report.tasks.iter().find(|t|t.request.recipient=="reviewer").expect("planned B");
            checks::check_b_skipped(b,&v.delivered_requests,o.budget_used);
        }
        assert_eq!(v.accepted_count,1);
        assert!(v.calls.iter().all(|c|c.person==Person::A));
        assert!(v.inputs.iter().all(|i|i.person==Person::A));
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
    let server=Server::start(replies.clone()).expect("independent Unix fixture");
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
    assert_eq!(log.writes.len(),requests.len());
    // Every actual operation has one receiver terminal record, even when
    // no response bytes were obtained. The shared checker rejects extras.
    assert_eq!(checks::wire_journal_result(&requests,&replies,&log.response_bytes,&log.writes,&observed,timeout_ms),Ok(()));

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
        assert!(o.driver_evidence.is_none()&&o.lifecycle.is_empty());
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
    let driver=o.driver_evidence.as_ref().expect("independent driver evidence");
    checks::check_os(&plan,driver,&scope);
    assert_eq!(checks::os_lifecycle_result(mode,driver,&o.lifecycle),Ok(()));
    assert!(scope.nonprivileged&&scope.isolated);
    assert_eq!(scope.effective_memory_max,4*1024*1024*1024);assert_eq!(scope.effective_swap_max,0);
    assert!(scope.runtime_max_ms>0&&scope.runtime_max_ms<=900_000);
    assert!(scope.parent_pid>0&&scope.child_pid>0);assert_ne!(scope.parent_pid,scope.child_pid);
    assert!(o.actions.contains(&OsAction::CreateOwned));assert!(o.actions.contains(&OsAction::StopOwned));
    assert!(o.unrelated_canary_before.is_some());assert_eq!(o.unrelated_canary_before,o.unrelated_canary_after);
    assert_eq!(o.release,expected);
    if mode==OsMode::ChildAliveAtCheck {
        assert_eq!(o.interim_child_alive,Some(true));
        let interim=o.lifecycle.iter().find_map(|r|if let OsBoundary::ChildInterim(_,_,Some((release,_,_)))=&r.boundary{Some(*release)}else{None}).expect("actual interim state");
        assert_eq!(o.interim_release,Some(interim));assert_ne!(interim,Release::Confirmed);
    }
    if expected==Release::Confirmed {
        assert!(o.start_job_terminal&&o.stop_job_terminal&&o.parent_scope_retained&&o.ownership_proven&&o.clients_done&&o.cleanup_done);
        assert_eq!(o.populated,Some(0));assert_eq!(o.parent_alive,Some(false));assert_eq!(o.child_alive,Some(false));
        assert_eq!(o.slot,Slot::Ready);
    } else {assert_eq!(o.slot,Slot::Quarantined);}
}
fn disruption(event:Disruption,late:Option<u64>,proof:Option<u64>,expected:Release) {
    let owner=checks::disruption_owner();
    let input=DisruptionInput{event,cause:Error::BackendFailure,at_ms:100,grace_ms:60_000,owner:owner.clone(),
        late_start_ms:late,proof_plan:proof.map(|t|ProofPlan::Scheduled(t,checks::full_facts())).unwrap_or(ProofPlan::Absent),attempt_next:expected==Release::Unknown};
    let o=target::disruption(input.clone());
    assert_eq!(checks::disruption_result(&input,&o,expected),Ok(()));
    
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
    assert_eq!(checks::wire_write_result(&log.response_bytes[0],&log.writes[0]),Ok(()));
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
    assert_eq!(checks::wire_write_result(&log.response_bytes[0],&log.writes[0]),Ok(()));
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
        (60099,ReleaseEvent::Reported(Release::Confirmed,Some(Error::BackendFailure)))].into_iter()
        .map(|(at_ms,event)|TimedEvent{at_ms,event,owner:owner.clone()}).collect();
    (owner,trace)
}
fn verify_release_control(owner:&Owner,trace:&[TimedEvent]) {
    checks::check_release(trace,owner,Release::Confirmed,Some(Error::BackendFailure),100,60100,true,Some(150),Some(60099),None);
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
    let(o,mut t)=release_control();
    // Normal model transition has no abnormal cause and no late-start retry.
    t.drain(1..4);t.last_mut().unwrap().event=ReleaseEvent::Reported(Release::Confirmed,None);
    t.push(TimedEvent{at_ms:60099,owner:o.clone(),event:ReleaseEvent::NextBegin(rt::r(9))});
    let verify=|t:&[TimedEvent]|checks::check_release(t,&o,Release::Confirmed,None,100,60100,false,None,Some(60099),Some(&rt::r(9)));
    verify(&t);
    let last=t.len()-1;t.swap(last-1,last);rejects(||verify(&t));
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

// RT-T05-06-D: independent synthetic observations only. These controls use
// the same Result validators as the product paths above, never target::.
fn disruption_control(event:Disruption,scheduled:Option<u64>)->(DisruptionInput,DisruptionObserved,Release) {
    let owner=checks::disruption_owner();
    let late=(event==Disruption::LateStart).then_some(150);
    let input=DisruptionInput{event,cause:Error::BackendFailure,at_ms:100,grace_ms:60000,
        owner:owner.clone(),late_start_ms:late,proof_plan:scheduled.map(|t|ProofPlan::Scheduled(t,checks::full_facts())).unwrap_or(ProofPlan::Absent),attempt_next:scheduled.is_none_or(|t|t>=60100)};
    let release=if scheduled.is_some_and(|t|t<60100){Release::Confirmed}else{Release::Unknown};
    let mut trace=vec![];let mut stimuli=vec![];let mut proof_reads=vec![];
    let row=|at_ms,event|TimedEvent{at_ms,owner:owner.clone(),event};
    let raw=|id,at_ms,stimulus,trace_before|StimulusRecord{id,at_ms,owner:owner.clone(),stimulus,trace_before};
    trace.push(row(100,ReleaseEvent::CleanupStarted{deadline_ms:60100}));
    trace.push(row(100,ReleaseEvent::StopRequested));
    let fault=match event {
        Disruption::LateStart=>None,
        Disruption::SupervisionInterrupted=>Some(Stimulus::SupervisionLost),
        Disruption::CommunicationInterrupted=>Some(Stimulus::CommunicationLost(owner.operation.clone())),
        Disruption::MissingOwner=>Some(Stimulus::OwnerProbe(false)),
        Disruption::MissingCgroupEvents=>Some(Stimulus::EventsProbe(None)),
        Disruption::MissingChildTermination=>Some(Stimulus::ChildProbe(None)),
        Disruption::StopAckOnly=>Some(Stimulus::StopAcknowledged),
    };
    if let Some(f)=fault {stimuli.push(raw(1,100,f,2));}
    if let Some(t)=late {stimuli.push(raw(2,t,Stimulus::LateStart,trace.len()));trace.push(row(t,ReleaseEvent::LateStart));trace.push(row(t,ReleaseEvent::StopRequested));}
    let reported_ms=if release==Release::Confirmed {
        let t=scheduled.unwrap();
        let facts=checks::full_facts();
        stimuli.push(raw(3,t,Stimulus::Proof(facts.clone()),trace.len()));
        proof_reads.push((trace.len(),3));
        trace.push(row(t,ReleaseEvent::Proof(facts)));
        for event in [ReleaseEvent::SocketRemoved,ReleaseEvent::ReservationReleased,ReleaseEvent::ProofAccepted,ReleaseEvent::Ready] {trace.push(row(t,event));}
        t
    } else {60100};
    trace.push(row(reported_ms,ReleaseEvent::Reported(release,Some(Error::BackendFailure))));
    if let Some(t)=scheduled.filter(|t|*t>=60100) {
        stimuli.push(raw(3,t,Stimulus::Proof(checks::full_facts()),trace.len()));
    }
    let o=DisruptionObserved{original_cause:Error::BackendFailure,
        outcome:if release==Release::Confirmed{Outcome::Failed}else{Outcome::Unknown},release,
        slot:if release==Release::Confirmed{Slot::Ready}else{Slot::Quarantined},
        stop_requests_at:if late.is_some(){vec![100,150]}else{vec![100]},reported_ms,
        cleanup_deadlines:vec![60100],next_begins:0,adopted_late_result:false,
        actions:vec![OsAction::StopOwned],trace,stimuli,proof_reads};
    (input,o,release)
}
fn disruption_mutation(event:Disruption,scheduled:Option<u64>,reason:&str,mutate:impl FnOnce(&mut DisruptionObserved)) {
    let (input,mut o,release)=disruption_control(event,scheduled);
    assert_eq!(checks::disruption_result(&input,&o,release),Ok(()));
    mutate(&mut o);
    assert_eq!(checks::disruption_result(&input,&o,release),Err(reason));
}

/// Build synthetic observations at separate capture boundaries for I02 and
/// I01. The expected route and report are not inputs to the checkers.
fn activity_control(a_failure:Option<Release>,g_present:bool,edit:Option<ResponseEdit>,candidate:Candidate)->(rt::Run,ActivityObserved) {
    activity_control_for(Scenario::S2,a_failure,g_present,edit,candidate,102)
}
/// Assemble synthetic requests and event/trace observations in delivery
/// order. The child clock is independently selectable for equal-ms tests.
fn activity_control_for(scenario:Scenario,a_failure:Option<Release>,g_present:bool,
    edit:Option<ResponseEdit>,candidate:Candidate,child_delivery_ms:u64)->(rt::Run,ActivityObserved) {
    let mut run=rt::run_fixture(scenario);
    if let Some(release)=a_failure {
        let proof=if release==Release::Confirmed{Proof::Confirmed}else{Proof::Missing};
        run.failure=Some(rt::InjectFailure{person:Person::A,stage:if g_present{Stage::Unload}else{Stage::Infer},mode:rt::BeginFault::PossiblyStarted,proof,cause:Error::BackendFailure});run.cleanup=proof;
    }
    let b_admitted=scenario!=Scenario::S1&&a_failure.is_none();
    let edited=edit.is_some()&&!matches!(edit,Some(ResponseEdit::Duplicate));
    let release=a_failure.unwrap_or(Release::Confirmed);
    let cause=if a_failure.is_some(){Some(Error::BackendFailure)}else if edited{Some(Error::ResponseMismatch)}else{None};
    let outcome=if release==Release::Unknown{Outcome::Unknown}else if cause.is_some(){Outcome::Failed}else{Outcome::Success};
    let g=rt::g_artifact();let e=rt::e_artifact();
    let root=rt::root_request();let child=rt::child_request();
    // Emit the delivery record before the corresponding acceptance event.
    let mut deliveries=vec![RequestDelivery{request:root.clone(),at_ms:1,events_before:0,trace_before:0}];
    let mut delivered_requests=vec![root.clone()];let mut events=vec![Event::RequestAccepted(root.id.clone())];
    let mut calls=vec![];let mut inputs=vec![];let mut inference=vec![];let mut artifact_registrations=vec![];
    let mut starts=vec![];let mut release_owners:Vec<Owner> = vec![];let mut release_trace:Vec<TimedEvent> = vec![];let mut stop_requests=vec![];let mut stop_journal=vec![];let mut cleanup_deadlines=vec![];
    let backend=run.config.registry.models.iter().find(|m|m.id=="M1").unwrap().backend.clone();
    for (i,person) in [Person::A,Person::B].into_iter().take(1+usize::from(b_admitted)).enumerate() {
        let request=if i==0{root.id.clone()}else{child.id.clone()};
        let load_op=rt::r(10+10*i as u64);let infer_op=rt::r(11+10*i as u64);let unload_op=rt::r(12+10*i as u64);
        if i==1 {
            deliveries.push(RequestDelivery{request:child.clone(),at_ms:child_delivery_ms,
                events_before:events.len(),trace_before:release_trace.len()});
            delivered_requests.push(child.clone());events.push(Event::RequestAccepted(child.id.clone()));
            // A's next-begin observation is emitted only after delivery and
            // acceptance, at B's synthetic LOAD start (not from the report).
            release_trace.push(TimedEvent{at_ms:103,owner:release_owners[0].clone(),event:ReleaseEvent::NextBegin(load_op.clone())});
        }
        let do_call=|stage,operation|rt::Call{person,stage,model:"M1".into(),backend:backend.clone(),operation};
        for call in [do_call(Stage::Inspect,None),do_call(Stage::Load,Some(load_op.clone())),do_call(Stage::Infer,Some(infer_op.clone()))] {
            calls.push(call.clone());events.push(Event::Call(call));
        }
        let shared=String::from_utf8(run.config.shared.clone()).unwrap();
        let instruction=String::from_utf8(run.config.registry.experts[i].instruction.clone()).unwrap();
        let text=if i==0{format!("{shared} {instruction}")}else{format!("{shared} {instruction} {}",g.text)};
        inputs.push(rt::InputRecord{person,request:request.clone(),operation:infer_op.clone(),session:format!("session-{i}"),
            shared,instruction,own_work:vec![],received:if i==0{vec![]}else{vec![g.clone()]},constructed_text:text});
        let accepted=if i==0{g_present}else{!edited};
        inference.push(rt::InferenceRecord{operation:infer_op.clone(),request:request.clone(),expert:person.name().into(),
            model:"M1".into(),fingerprint:"F1".into(),backend:backend.clone(),
            outcome:if accepted{Outcome::Success}else{Outcome::Failed},ending:if accepted{rt::Ending::Normal}else{rt::Ending::Abnormal}});
        if accepted {
            let artifact=if i==0{g.clone()}else{e.clone()};
            events.push(Event::InferAccepted(person,request.clone(),infer_op.clone()));
            events.push(Event::ArtifactRegistered(artifact.id.clone()));artifact_registrations.push(artifact);
        }
        let unload=do_call(Stage::Unload,Some(unload_op.clone()));
        if g_present||i==1 {calls.push(unload.clone());events.push(Event::Call(unload));}
        let owner=Owner{person,operation:if g_present||i==1{unload_op}else{infer_op},
            unit:format!("unit-{i}"),scope:format!("/scope-{i}"),invocation:format!("invocation-{i}"),socket:format!("/socket-{i}")};
        let t=100+200*i as u64;
        starts.push(OwnerStart{person,operation:load_op,state:StartState::Allocated(owner.clone()),started_at_ms:Some(if i==0{10}else{103}),cleanup_at_ms:Some(t),cleanup_cause:if i==0&&b_admitted{None}else{cause}});
        release_owners.push(owner.clone());
        let rel=if i==0&&b_admitted{Release::Confirmed}else{release};
        let reason=if i==0&&b_admitted{None}else{cause};
        let mut rows=vec![(t,ReleaseEvent::CleanupStarted{deadline_ms:t+100})];
        if a_failure.is_some() {
            rows.push((t,ReleaseEvent::StopRequested));stop_requests.push(owner.operation.clone());stop_journal.push((owner.operation.clone(),t));
            events.push(Event::StopRequested(owner.operation.clone()));
        }
        if reason.is_some() {cleanup_deadlines.push(t+100);}
        if rel==Release::Confirmed {
            rows.extend([(t+1,ReleaseEvent::Proof(checks::full_facts())),(t+1,ReleaseEvent::SocketRemoved),
                (t+1,ReleaseEvent::ReservationReleased),(t+1,ReleaseEvent::ProofAccepted),(t+1,ReleaseEvent::Ready),
                (t+1,ReleaseEvent::Reported(rel,reason))]);
            events.push(Event::ReleaseConfirmed(person));
        } else {rows.push((t+100,ReleaseEvent::Reported(rel,reason)));}
        release_trace.extend(rows.into_iter().map(|(at_ms,event)|TimedEvent{at_ms,event,owner:owner.clone()}));
    }
    let mut raw_responses=vec![];let mut response_sources=vec![];let mut parent_wakes=vec![];
    let mut responses=vec![];
    if b_admitted {
        let original=Envelope{activity:rt::r(0),request:rt::r(2),operation:rt::r(21),expert:"reviewer".into(),
            model:"M1".into(),artifact:match &candidate{Candidate::Allocated(id)=>Some(id.clone()),Candidate::Unallocated=>None},content:run.e.clone()};
        response_sources.push(ResponseSource{envelope:original.clone(),candidate:Some(candidate),candidate_request:rt::r(2),candidate_operation:rt::r(21)});
        let mut received=original.clone();
        if let Some(ResponseEdit::WrongExpert(name))=&edit {received.expert=name.clone();}
        raw_responses.push(ResponseDelivery{original:original.clone(),received,accepted:!edited,budget_before:2,budget_after:2});
        if matches!(edit,Some(ResponseEdit::Duplicate)) {
            raw_responses.push(ResponseDelivery{original:original.clone(),received:original,accepted:false,budget_before:2,budget_after:2});
        }
        if !edited {
            parent_wakes.push(rt::r(1));events.push(Event::ResponseAccepted(rt::r(2)));responses.push(rt::child_response());
        }
    }
    if outcome==Outcome::Success {events.push(Event::ResponseAccepted(rt::r(1)));responses.push(rt::root_response());}
    events.push(Event::ActivityReported);
    let mut root_task=rt::Task{request:root,state:rt::TaskState::Terminal,outcome:Some(outcome)};
    if outcome==Outcome::Unknown {root_task.outcome=Some(Outcome::Unknown);}
    let child_task=rt::Task{request:child,state:if b_admitted{rt::TaskState::Terminal}else{rt::TaskState::Skipped},
        outcome:Some(if b_admitted{outcome}else{Outcome::NotExecuted})};
    let terminal_tasks=if scenario==Scenario::S1{vec![root_task]}else{vec![root_task,child_task]};let response_records=responses;let inference_records=inference;
    let report=rt::Report{execution:"exec-1".into(),activity:Some(1),scenario,outcome,release,cause,
        tasks:terminal_tasks.clone(),responses:response_records.clone(),artifacts:artifact_registrations.clone(),inference:inference_records.clone()};
    let first=rt::RunObserved{report,before_post_report_signal:None,inputs,calls,events,artifact_registrations,delivered_requests,
        final_slot:if release==Release::Unknown{Slot::Quarantined}else{Slot::Ready},stop_requests,retries:0,
        config_before:run.config.clone(),config_after:run.config.clone(),untrusted_os_calls:vec![],
        accepted_count:if b_admitted{2}else{1},waiting_child_slot:b_admitted.then_some(Slot::Ready),cleanup_deadlines};
    let next=(release==Release::Unknown).then(||rt::RunObserved{
        report:rt::Report{execution:"exec-1".into(),activity:Some(2),scenario,outcome:Outcome::Rejected,
            release:Release::NotStarted,cause:Some(Error::Busy),tasks:vec![],responses:vec![],artifacts:vec![],inference:vec![]},
        before_post_report_signal:None,inputs:vec![],calls:vec![],events:vec![],artifact_registrations:vec![],delivered_requests:vec![],
        final_slot:Slot::Quarantined,stop_requests:vec![],retries:0,config_before:run.config.clone(),config_after:run.config.clone(),
        untrusted_os_calls:vec![],accepted_count:0,waiting_child_slot:None,cleanup_deadlines:vec![]});
    let activity_reported_ms=release_trace.last().map(|r|r.at_ms);let trace_count_before_report=Some(release_trace.len());
    let o=ActivityObserved{first,next,next_backend_begins:0,deliveries,raw_responses,parent_wakes,budget_used:if b_admitted{2}else{1},stop_journal,activity_reported_ms,trace_count_before_report,
        release_owners,release_trace,starts,response_sources,terminal_tasks,response_records,inference_records};
    (run,o)
}
fn a_control(release:Release,g:bool)->(rt::Run,ActivityObserved) {
    activity_control(Some(release),g,None,Candidate::Unallocated)
}
fn a_verify(run:&rt::Run,o:&ActivityObserved,g:bool)->checks::Verdict {
    let fault=run.failure.as_ref().ok_or("fixture.failure")?;
    let (expected_outcome,expected_release)=if fault.proof==Proof::Confirmed{(Outcome::Failed,Release::Confirmed)}else{(Outcome::Unknown,Release::Unknown)};
    if (o.first.report.outcome,o.first.report.release,o.first.report.cause)!=(expected_outcome,expected_release,Some(fault.cause)){return Err("activity.outcome");}
    if expected_release==Release::Unknown&&o.next.is_none(){return Err("activity.next");}
    checks::route_result(run,o,false,g)?;
    checks::activity_release_result(run,o,true)
}
fn a_mutation(release:Release,g:bool,reason:&str,mutate:impl FnOnce(&mut ActivityObserved)) {
    let (run,mut o)=a_control(release,g);
    assert_eq!(a_verify(&run,&o,g),Ok(()));mutate(&mut o);
    assert_eq!(a_verify(&run,&o,g),Err(reason));
}
fn edit_control(candidate:Candidate)->(rt::Run,ActivityObserved,ResponseEdit) {
    let edit=ResponseEdit::WrongExpert("other-expert".into());
    let (run,o)=activity_control(None,true,Some(edit.clone()),candidate);
    (run,o,edit)
}
fn edit_verify(run:&rt::Run,o:&ActivityObserved,edit:&ResponseEdit)->checks::Verdict {
    checks::route_result(run,o,true,true)?;
    checks::response_result(run,o,Some(edit))?;
    checks::activity_release_result(run,o,false)
}
fn edit_mutation(candidate:Candidate,reason:&str,mutate:impl FnOnce(&mut ActivityObserved)) {
    let (run,mut o,edit)=edit_control(candidate);
    assert_eq!(edit_verify(&run,&o,&edit),Ok(()));mutate(&mut o);
    assert_eq!(edit_verify(&run,&o,&edit),Err(reason));
}

/// Synthetic raw OS lifecycle. No system command or process injection occurs.
fn lifecycle_control(mode:OsMode)->(OsEvidence,Vec<OsRecord>) {
    let (plan,e,scope)=os_control();checks::check_os(&plan,&e,&scope);
    let mut rows=vec![];
    let mut add=|at_ms,boundary|rows.push(OsRecord{at_ms,scope:plan.scope.clone(),invocation:e.allocated_invocation.clone(),boundary});
    add(2,OsBoundary::StartTerminal(e.start_job.clone()));
    if mode==OsMode::ParentAbnormal {
        add(10,OsBoundary::AbnormalDelivered(e.parent.clone(),true));add(11,OsBoundary::ParentExited(e.parent.clone(),ExitObservation::Exited(17)));add(12,OsBoundary::Stop);
    } else {add(10,OsBoundary::Stop);add(11,OsBoundary::ParentExited(e.parent.clone(),ExitObservation::Exited(0)));}
    if mode==OsMode::ChildAliveAtCheck {add(15,OsBoundary::ChildInterim(e.child.clone(),true,Some((Release::Unknown,Slot::Busy,false))));}
    add(20,OsBoundary::ChildExited(e.child.clone()));add(20,OsBoundary::StopTerminal(e.stop_job.clone()));add(21,OsBoundary::Complete(e.facts.clone()));
    add(22,OsBoundary::SocketRemoved);add(22,OsBoundary::ReservationReleased);
    add(23,OsBoundary::Confirmed);add(23,OsBoundary::Ready);add(24,OsBoundary::Reported);
    (e,rows)
}
fn os_mutation(mode:OsMode,reason:&str,mutate:impl FnOnce(&mut Vec<OsRecord>)) {
    let (e,mut rows)=lifecycle_control(mode);
    assert_eq!(checks::os_lifecycle_result(mode,&e,&rows),Ok(()));mutate(&mut rows);
    assert_eq!(checks::os_lifecycle_result(mode,&e,&rows),Err(reason));
}

/// Raw write bytes and separately specified client-read boundary. The
/// synthetic evidence is not a substitute for actual fixture socket reads.
fn wire_control(declared:bool,n:usize)->(WireRequest,Reply,Vec<u8>,WireReceive,Option<WireResult>) {
    let req=wire_request(Api::Health,19);let body=sized_body(n);
    let mut reply=Reply::normal(body.clone());reply.declared=declared.then_some(n);
    if !declared {reply.fragments=body.chunks(65536).map(|b|b.to_vec()).collect();}
    let mut header=b"HTTP/1.1 200 fixture\r\nConnection: close\r\nContent-Type: application/json\r\n".to_vec();
    if declared {header.extend(format!("Content-Length: {n}\r\n").bytes());}header.extend(b"\r\n");
    let mut sent=header.clone();
    let early=declared&&n>LIMIT;let oversize=n>LIMIT;
    if !early {sent.extend(&body);}
    let prefix=if early{vec![]}else{body[..n.min(LIMIT)].to_vec()};
    let boundary_byte=if oversize&&!early{Some(body[LIMIT])}else{None};
    let r=WireReceive{operation:req.operation,header,prefix:prefix.clone(),boundary_byte,
        decoded_count:prefix.len()+usize::from(boundary_byte.is_some()),retained_peak:prefix.len(),
        end:if early{WireEnd::DeclaredLimit}else if oversize{WireEnd::BodyLimit}else{WireEnd::Complete}};
    let result=(!oversize).then_some(WireResult{operation:req.operation,body});
    (req,reply,sent,r,result)
}
fn wire_mutation(reason:&str,mutate:impl FnOnce(&mut WireReceive)) {
    let (req,reply,sent,mut r,result)=wire_control(false,LIMIT+1);
    assert_eq!(checks::wire_receive_result(&req,&reply,&sent,&r,result.as_ref(),LIMIT),Ok(()));
    mutate(&mut r);
    assert_eq!(checks::wire_receive_result(&req,&reply,&sent,&r,result.as_ref(),LIMIT),Err(reason));
}

/// RT-T04-H41: 予定完全証拠60099、期限60100、証拠→後処理→確定→報告 (受理).
#[test]
fn rt_t04_h41_scheduled_before() {
    let(i,o,r)=disruption_control(Disruption::LateStart,Some(60099));assert_eq!(checks::disruption_result(&i,&o,r),Ok(()));
}

/// RT-T04-H42: 予定完全証拠60100、UNKNOWN、READYなし (受理).
#[test]
fn rt_t04_h42_scheduled_equal() {
    let(i,o,r)=disruption_control(Disruption::LateStart,Some(60100));assert_eq!(checks::disruption_result(&i,&o,r),Ok(()));
}

/// RT-T04-H43: 予定完全証拠60101、期限内UNKNOWN報告、後着は外部観測のみ (受理).
#[test]
fn rt_t04_h43_scheduled_after() {
    let(i,o,r)=disruption_control(Disruption::LateStart,Some(60101));assert_eq!(checks::disruption_result(&i,&o,r),Ok(()));
}

/// RT-T04-H44: 完全証拠なしの正規UNKNOWN・隔離、予定の欠落刺激あり (受理).
#[test]
fn rt_t04_h44_no_complete() {
    let(i,o,r)=disruption_control(Disruption::MissingOwner,None);assert_eq!(checks::disruption_result(&i,&o,r),Ok(()));
}

/// RT-T04-H45: 60099予定に加え200で完全証拠・CONFIRMEDを早期報告 (拒否).
#[test]
fn rt_t04_h45_early_extra_proof() {
    disruption_mutation(Disruption::LateStart,Some(60099),"stimulus.plan",|o|{let mut s=o.stimuli[1].clone();s.id=4;s.at_ms=200;
        o.stimuli.insert(1,s);o.stimuli[2].trace_before=o.trace.len();
        for row in &mut o.trace[4..]{row.at_ms=200;}o.proof_reads[0].1=4;o.reported_ms=200;});
}

/// RT-T04-H46: 予定された完全証拠を削除 (拒否).
#[test]
fn rt_t04_h46_scheduled_proof_missing() {
    disruption_mutation(Disruption::LateStart,Some(60099),"stimulus.plan",|o|{o.stimuli.pop();});
}

/// RT-T04-H47: 完全証拠なしの刺激に未予定の完全証拠を追加（報告後でも） (拒否).
#[test]
fn rt_t04_h47_unexpected_complete() {
    disruption_mutation(Disruption::MissingOwner,None,"stimulus.plan",|o|{o.stimuli.push(StimulusRecord{id:8,at_ms:60101,owner:o.stimuli[0].owner.clone(),stimulus:Stimulus::Proof(checks::full_facts()),trace_before:o.trace.len()});});
}

/// RT-T04-H48: 監督中断の実観測だけ欠落 (拒否).
#[test]
fn rt_t04_h48_no_supervision_fault() {
    disruption_mutation(Disruption::SupervisionInterrupted,None,"stimulus.plan",|o|o.stimuli.clear());
}

/// RT-T04-H49: 通信中断を別種の中断に差し替え (拒否).
#[test]
fn rt_t04_h49_wrong_communication_fault() {
    disruption_mutation(Disruption::CommunicationInterrupted,Some(200),"stimulus.plan",|o|o.stimuli[0].stimulus=Stimulus::SupervisionLost);
}

/// RT-T04-H50: 所有確認不能予定だが観測は所有確認成功 (拒否).
#[test]
fn rt_t04_h50_owner_not_missing() {
    disruption_mutation(Disruption::MissingOwner,None,"stimulus.plan",|o|o.stimuli[0].stimulus=Stimulus::OwnerProbe(true));
}

/// RT-T04-H51: cgroup.events欠落予定だが有効原データあり (拒否).
#[test]
fn rt_t04_h51_events_not_missing() {
    disruption_mutation(Disruption::MissingCgroupEvents,None,"stimulus.plan",|o|o.stimuli[0].stimulus=Stimulus::EventsProbe(Some(b"populated 0\n".to_vec())));
}

/// RT-T04-H52: 子終結未確認予定だが独立観測で終結確認済み (拒否).
#[test]
fn rt_t04_h52_child_not_missing() {
    disruption_mutation(Disruption::MissingChildTermination,None,"stimulus.plan",|o|o.stimuli[0].stimulus=Stimulus::ChildProbe(Some(false)));
}

/// RT-T04-H53: 停止受付のみの予定に対し受付観測がない (拒否).
#[test]
fn rt_t04_h53_ack_not_observed() {
    disruption_mutation(Disruption::StopAckOnly,None,"stimulus.plan",|o|o.stimuli.clear());
}

/// RT-T04-H54: 予定時刻一致、証拠の内容または採取元相関のみ不一致 (拒否).
#[test]
fn rt_t04_h54_proof_payload_mismatch() {
    disruption_mutation(Disruption::LateStart,Some(60099),"stimulus.payload",|o|{if let ReleaseEvent::Proof(f)=&mut o.trace[4].event{f.clients_done=false;}});
    disruption_mutation(Disruption::LateStart,Some(60099),"stimulus.identity",|o|o.stimuli[1].owner.invocation="other".into());
}

/// RT-T04-H55: 予定完全証拠の配達より前に受理 (拒否).
#[test]
fn rt_t04_h55_accept_before_stimulus() {
    disruption_mutation(Disruption::LateStart,Some(60099),"stimulus.causality",|o|o.stimuli[1].trace_before=8);
}

/// RT-T04-H56: 期限後の証拠で確定済みUNKNOWNをREADY／CONFIRMEDに変更 (拒否).
#[test]
fn rt_t04_h56_late_changes_report() {
    disruption_mutation(Disruption::LateStart,Some(60101),"release.ready",|o|{o.trace.push(TimedEvent{at_ms:60101,owner:o.stimuli[0].owner.clone(),event:ReleaseEvent::Ready});o.trace.push(TimedEvent{at_ms:60101,owner:o.stimuli[0].owner.clone(),event:ReleaseEvent::Reported(Release::Confirmed,Some(Error::BackendFailure))});});
}

/// RT-T04-H57: I02-024の正規G・B未実行・完全解放の独立観測 (受理).
#[test]
fn rt_t04_h57_a_failure_confirmed() {
    let(run,o)=a_control(Release::Confirmed,true);assert_eq!(a_verify(&run,&o,true),Ok(()));
}

/// RT-T04-H58: I02-025の正規G・B未実行・証拠不足・次活動拒否 (受理).
#[test]
fn rt_t04_h58_a_failure_unknown() {
    let(run,o)=a_control(Release::Unknown,true);assert_eq!(a_verify(&run,&o,true),Ok(()));assert!(o.next.is_some());
}

/// RT-T04-H59: 配送R1の送信元のみ改変 (拒否).
#[test]
fn rt_t04_h59_root_sender() {
    a_mutation(Release::Confirmed,true,"route.root.sender",|o|o.first.delivered_requests[0].sender=rt::expert("other"));
}

/// RT-T04-H60: 配送R1の宛先のみ改変 (拒否).
#[test]
fn rt_t04_h60_root_recipient() {
    a_mutation(Release::Confirmed,true,"route.root.recipient",|o|o.first.delivered_requests[0].recipient="other".into());
}

/// RT-T04-H61: 配送R1の種別のみ改変 (拒否).
#[test]
fn rt_t04_h61_root_kind() {
    a_mutation(Release::Confirmed,true,"route.root.kind",|o|o.first.delivered_requests[0].kind=Kind::Evaluate);
}

/// RT-T04-H62: 配送R1の対象成果物のみ改変 (拒否).
#[test]
fn rt_t04_h62_root_target() {
    a_mutation(Release::Confirmed,true,"route.root.target",|o|o.first.delivered_requests[0].target=Some(rt::r(9)));
}

/// RT-T04-H63: 配送R1の親要求のみ改変 (拒否).
#[test]
fn rt_t04_h63_root_parent() {
    a_mutation(Release::Confirmed,true,"route.root.parent",|o|o.first.delivered_requests[0].parent=Some(rt::r(9)));
}

/// RT-T04-H64: 配送R1の期限を0又は上限外（0と上限外は各独立mutation） (拒否).
#[test]
fn rt_t04_h64_root_deadline() {
    for d in [0,1001] {a_mutation(Release::Confirmed,true,"route.root.deadline",|o|o.first.delivered_requests[0].deadline=d);}
}

/// RT-T04-H65: 配送R1の実行／活動／番号を不一致にする（各独立mutation） (拒否).
#[test]
fn rt_t04_h65_root_ref() {
    for id in [rt::Ref{execution:"other".into(),..rt::r(1)},rt::Ref{activity:99,..rt::r(1)},rt::r(9)] {a_mutation(Release::Confirmed,true,"route.root.ref",|o|o.first.delivered_requests[0].id=id);}
}

/// RT-T04-H66: R1以外の受理イベントのみ追加 (拒否).
#[test]
fn rt_t04_h66_extra_acceptance() {
    a_mutation(Release::Confirmed,true,"route.acceptance",|o|o.first.events.push(Event::RequestAccepted(rt::r(99))));
}

/// RT-T04-H67: 呼出し一覧・入力はAのみ、BのCallイベントのみ追加 (拒否).
#[test]
fn rt_t04_h67_b_call_event() {
    a_mutation(Release::Confirmed,true,"route.b.unexecuted",|o|{let mut c=o.first.calls[1].clone();c.person=Person::B;o.first.events.push(Event::Call(c));});
}

/// RT-T04-H68: BのInferAcceptedイベントのみ追加 (拒否).
#[test]
fn rt_t04_h68_b_infer_event() {
    a_mutation(Release::Confirmed,true,"route.b.unexecuted",|o|o.first.events.push(Event::InferAccepted(Person::B,rt::r(2),rt::r(99))));
}

/// RT-T04-H69: Gなし異常経路でAのInferAcceptedのみ追加 (拒否).
#[test]
fn rt_t04_h69_unaccepted_g() {
    a_mutation(Release::Confirmed,false,"g.unaccepted",|o|o.first.events.push(Event::InferAccepted(Person::A,rt::r(1),rt::r(11))));
}

/// RT-T04-H70: AのINFER実開始と正常受理の順序逆転 (拒否).
#[test]
fn rt_t04_h70_infer_order() {
    a_mutation(Release::Confirmed,true,"g.order",|o|{let a=o.first.events.iter().position(|e|matches!(e,Event::Call(c) if c.stage==Stage::Infer)).unwrap();let b=o.first.events.iter().position(|e|matches!(e,Event::InferAccepted(..))).unwrap();o.first.events.swap(a,b);});
}

/// RT-T04-H71: 実行開始済みI02-024/025の所有割当記録なし（各独立fixture） (拒否).
#[test]
fn rt_t04_h71_release_owner_missing() {
    for r in [Release::Confirmed,Release::Unknown] {a_mutation(r,true,"activity.owner",|o|o.release_owners.clear());}
}

/// RT-T04-H72: 実行開始済みI02-024/025の解放journalなし（各独立fixture） (拒否).
#[test]
fn rt_t04_h72_release_trace_missing() {
    for r in [Release::Confirmed,Release::Unknown] {a_mutation(r,true,"activity.trace",|o|o.release_trace.clear());}
}

/// RT-T04-H73: 成立しない完全証拠をCONFIRMEDにする (拒否).
#[test]
fn rt_t04_h73_release_evidence_mismatch() {
    a_mutation(Release::Confirmed,true,"release.evidence",|o|{for row in &mut o.release_trace{if let ReleaseEvent::Proof(f)=&mut row.event{f.clients_done=false;}}});
}

/// RT-T04-H74: UNKNOWN後、次活動のBackend.beginが実行された (拒否).
#[test]
fn rt_t04_h74_unknown_next_begin() {
    a_mutation(Release::Unknown,true,"activity.next",|o|o.next_backend_begins=1);
}

/// RT-T04-H75: 独立解放報告と活動報告の相関・原因不一致 (拒否).
#[test]
fn rt_t04_h75_report_trace_mismatch() {
    a_mutation(Release::Confirmed,true,"release.report",|o|{let row=o.release_trace.last_mut().unwrap();row.event=ReleaseEvent::Reported(Release::Confirmed,Some(Error::TerminationUnknown));});
}

/// RT-T04-H76: 停止対象／実操作IDの相関不一致 (拒否).
#[test]
fn rt_t04_h76_stop_trace_mismatch() {
    a_mutation(Release::Confirmed,true,"activity.stop",|o|o.first.stop_requests[0]=rt::r(999));
}

/// RT-T04-H77: 未割当境界で元artifactなし、正規R2、単一フィールドのみ改変・拒否 (受理).
#[test]
fn rt_t04_h77_edit_before_allocation() {
    let(run,o,edit)=edit_control(Candidate::Unallocated);assert_eq!(edit_verify(&run,&o,&edit),Ok(()));
}

/// RT-T04-H78: 確保済み候補境界で独立記録されたartifact候補と一致、単一改変・拒否、E未登録 (受理).
#[test]
fn rt_t04_h78_edit_allocated_candidate() {
    let(run,o,edit)=edit_control(Candidate::Allocated(rt::r(8)));assert_eq!(edit_verify(&run,&o,&edit),Ok(()));
}

/// RT-T04-H79: 正常のreport tasks/artifacts/inference配列だけを並べ替え、実journal不変 (受理).
#[test]
fn rt_t04_h79_report_permuted() {
    let(run,mut o)=activity_control(None,true,None,Candidate::Allocated(rt::r(2)));verify_normal(&run,None,&o);o.first.report.tasks.reverse();o.first.report.artifacts.reverse();o.first.report.inference.reverse();o.first.report.responses.reverse();verify_normal(&run,None,&o);
}

/// RT-T04-H80: 実配送R2の送信元のみ改変 (拒否).
#[test]
fn rt_t04_h80_r2_sender() {
    edit_mutation(Candidate::Unallocated,"route.child.sender",|o|o.first.delivered_requests[1].sender=rt::Actor::Root);
}

/// RT-T04-H81: 実配送R2の宛先のみ改変 (拒否).
#[test]
fn rt_t04_h81_r2_recipient() {
    edit_mutation(Candidate::Unallocated,"route.child.recipient",|o|o.first.delivered_requests[1].recipient="other".into());
}

/// RT-T04-H82: 実配送R2の対象Gのみ改変 (拒否).
#[test]
fn rt_t04_h82_r2_target() {
    edit_mutation(Candidate::Unallocated,"route.child.target",|o|o.first.delivered_requests[1].target=Some(rt::r(99)));
}

/// RT-T04-H83: 実配送R2の親要求のみ改変 (拒否).
#[test]
fn rt_t04_h83_r2_parent() {
    edit_mutation(Candidate::Unallocated,"route.child.parent",|o|o.first.delivered_requests[1].parent=None);
}

/// RT-T04-H84: 実配送R2の要求参照のみ改変 (拒否).
#[test]
fn rt_t04_h84_r2_id() {
    edit_mutation(Candidate::Unallocated,"route.child.ref",|o|o.first.delivered_requests[1].id=rt::r(99));
}

/// RT-T04-H85: 応答改変経路に別の要求受理のみ追加 (拒否).
#[test]
fn rt_t04_h85_r2_extra_accept() {
    edit_mutation(Candidate::Unallocated,"route.acceptance",|o|o.first.events.push(Event::RequestAccepted(rt::r(99))));
}

/// RT-T04-H86: 未割当境界に根拠のない候補IDを追加 (拒否).
#[test]
fn rt_t04_h86_unexpected_candidate() {
    edit_mutation(Candidate::Unallocated,"response.candidate",|o|{o.response_sources[0].envelope.artifact=Some(rt::r(8));o.raw_responses[0].original.artifact=Some(rt::r(8));o.raw_responses[0].received.artifact=Some(rt::r(8));});
}

/// RT-T04-H87: 独立確保記録と原本artifact IDが異なる（受信後との比較だけは通る） (拒否).
#[test]
fn rt_t04_h87_candidate_mismatch() {
    edit_mutation(Candidate::Allocated(rt::r(8)),"response.candidate",|o|{o.response_sources[0].envelope.artifact=Some(rt::r(9));o.raw_responses[0].original.artifact=Some(rt::r(9));o.raw_responses[0].received.artifact=Some(rt::r(9));});
}

/// RT-T04-H88: report内に同一IDの重複項目（件数を維持して別項目欠落） (拒否).
#[test]
fn rt_t04_h88_report_duplicate() {
    for mutation in 0..3 {
        let(run,mut o)=activity_control(None,true,None,Candidate::Allocated(rt::r(2)));
        assert_eq!(checks::route_result(&run,&o,true,true),Ok(()));
        let reason=match mutation {
            0=>{o.first.report.artifacts[1]=o.first.report.artifacts[0].clone();"report.artifacts"},
            1=>{o.first.report.tasks[1]=o.first.report.tasks[0].clone();"report.tasks"},
            _=>{o.first.report.inference[1]=o.first.report.inference[0].clone();"report.inference"}
        };
        assert_eq!(checks::route_result(&run,&o,true,true),Err(reason));
    }
}

/// RT-T04-H89: reportだけでなく実登録／配送／INFER順が逆転 (拒否).
#[test]
fn rt_t04_h89_journal_reordered() {
    for mutation in 0..4 {
        let(run,mut o)=activity_control(None,true,None,Candidate::Allocated(rt::r(2)));
        assert_eq!(checks::route_result(&run,&o,true,true),Ok(()));
        let reason=match mutation {
            0=>{o.first.artifact_registrations.reverse();"journal.registrations"},
            1=>{o.first.delivered_requests.reverse();"route.root.ref"},
            2=>{let a=o.first.events.iter().position(|e|matches!(e,Event::InferAccepted(Person::A,..))).unwrap();let b=o.first.events.iter().position(|e|matches!(e,Event::InferAccepted(Person::B,..))).unwrap();o.first.events.swap(a,b);"g.order"},
            _=>{o.inference_records.reverse();"journal.inference"}
        };
        assert_eq!(checks::route_result(&run,&o,true,true),Err(reason));
    }
}

/// RT-T04-H90: 正常停止・独立所有scopeと親子の実終結証拠の合成記録 (受理).
#[test]
fn rt_t04_h90_normal_os_observation() {
    let(e,rows)=lifecycle_control(OsMode::NormalStop);assert_eq!(checks::os_lifecycle_result(OsMode::NormalStop,&e,&rows),Ok(()));
}

/// RT-T04-H91: 親の異常刺激、実終了理由、同じ子・後処理の正規合成記録 (受理).
#[test]
fn rt_t04_h91_abnormal_os_observation() {
    let(e,rows)=lifecycle_control(OsMode::ParentAbnormal);assert_eq!(checks::os_lifecycle_result(OsMode::ParentAbnormal,&e,&rows),Ok(()));
}

/// RT-T04-H92: 子生存時の独立未確定観測→子終結→完全解放の合成記録 (受理).
#[test]
fn rt_t04_h92_child_interim_valid() {
    let(e,rows)=lifecycle_control(OsMode::ChildAliveAtCheck);assert_eq!(checks::os_lifecycle_result(OsMode::ChildAliveAtCheck,&e,&rows),Ok(()));
}

/// RT-T04-H93: 正常停止時の終了理由を異常停止ケースに使用 (拒否).
#[test]
fn rt_t04_h93_normal_as_abnormal() {
    os_mutation(OsMode::ParentAbnormal,"os.exit_reason",|rows|{if let OsBoundary::ParentExited(_,status)=&mut rows[2].boundary{*status=ExitObservation::Exited(0);}});
}

/// RT-T04-H94: 途中観測の子のPID開始時刻またはInvocationIDのみ差替え（独立mutation） (拒否).
#[test]
fn rt_t04_h94_interim_child_identity() {
    for mutation in 0..2 {os_mutation(OsMode::ChildAliveAtCheck,"os.interim.identity",|rows|{if let OsBoundary::ChildInterim(child,..)=&mut rows[3].boundary{if mutation==0{child.start_ticks+=1;}else{child.invocation="other".into();}}});}
}

/// RT-T04-H95: 子生存時の未確定状態の観測が欠落 (拒否).
#[test]
fn rt_t04_h95_interim_missing() {
    os_mutation(OsMode::ChildAliveAtCheck,"os.interim.missing",|rows|{if let OsBoundary::ChildInterim(_,_,state)=&mut rows[3].boundary{*state=None;}});
}

/// RT-T04-H96: 途中観測時の子が生存していない (拒否).
#[test]
fn rt_t04_h96_interim_child_dead() {
    os_mutation(OsMode::ChildAliveAtCheck,"os.interim.alive",|rows|{if let OsBoundary::ChildInterim(_,alive,_)=&mut rows[3].boundary{*alive=false;}});
}

/// RT-T04-H97: 途中観測を完全解放確定の後に置く (拒否).
#[test]
fn rt_t04_h97_interim_after_release() {
    os_mutation(OsMode::ChildAliveAtCheck,"os.interim.order",|rows|{let mut r=rows.remove(3);r.at_ms=25;rows.push(r);});
}

/// RT-T04-H98: 異常刺激が実行されていない、又は通常停止の後に作った記録 (拒否).
#[test]
fn rt_t04_h98_abnormal_not_delivered() {
    os_mutation(OsMode::ParentAbnormal,"os.abnormal",|rows|{rows.remove(1);});os_mutation(OsMode::ParentAbnormal,"os.abnormal",|rows|{let mut r=rows.remove(1);r.at_ms=13;rows.insert(3,r);});
}

/// RT-T04-H99: 実受信した宣言長262145を根拠に本文受信前に拒否 (受理).
#[test]
fn rt_t04_h99_declared_oversize_early() {
    let(req,reply,sent,r,result)=wire_control(true,LIMIT+1);assert_eq!(checks::wire_receive_result(&req,&reply,&sent,&r,result.as_ref(),LIMIT),Ok(()));
}

/// RT-T04-H100: 長さなし分割本文、262144まで保持＋1 byte境界を実取得して拒否 (受理).
#[test]
fn rt_t04_h100_stream_oversize_valid() {
    let(req,reply,sent,r,result)=wire_control(false,LIMIT+1);assert_eq!(checks::wire_receive_result(&req,&reply,&sent,&r,result.as_ref(),LIMIT),Ok(()));
}

/// RT-T04-H101: 長さなしの262144 byte全体・正常終端・正常受理の合成観測 (受理).
#[test]
fn rt_t04_h101_stream_exact_limit() {
    let(req,reply,sent,r,result)=wire_control(false,LIMIT);assert_eq!(checks::wire_receive_result(&req,&reply,&sent,&r,result.as_ref(),LIMIT),Ok(()));
}

/// RT-T04-H102: 長さなし分割超過ケースでheaderのみ観測、本文未取得 (拒否).
#[test]
fn rt_t04_h102_stream_header_only() {
    wire_mutation("wire.boundary",|r|{r.prefix.clear();r.boundary_byte=None;r.decoded_count=0;});
}

/// RT-T04-H103: 送信側262145 bytesだが受信側が上限以下しか観測していない (拒否).
#[test]
fn rt_t04_h103_stream_write_only() {
    wire_mutation("wire.boundary",|r|{r.boundary_byte=None;r.decoded_count=LIMIT;});
}

/// RT-T04-H104: 上限超過でなくタイムアウト／別の理由による拒否 (拒否).
#[test]
fn rt_t04_h104_stream_wrong_reason() {
    wire_mutation("wire.reason",|r|r.end=WireEnd::Timeout);wire_mutation("wire.reason",|r|r.end=WireEnd::Other);
}

/// RT-T04-H105: 上限検出したが保持量262144超 (拒否).
#[test]
fn rt_t04_h105_stream_retention_over() {
    wire_mutation("wire.retention",|r|r.retained_peak=LIMIT+1);
}

/// RT-T04-H106: 長さなし指定に対し実受信headerにContent-Lengthあり (拒否).
#[test]
fn rt_t04_h106_stream_declared_added() {
    wire_mutation("wire.declared",|r|{r.header.truncate(r.header.len()-2);r.header.extend(b"Content-Length: 262145\r\n\r\n");});
}

/// RT-T04-H107: 実取得した境界部分が独立した送信fixtureのprefixと不一致 (拒否).
#[test]
fn rt_t04_h107_stream_payload_mismatch() {
    wire_mutation("wire.payload",|r|r.boundary_byte=Some(b'!'));
}

/// Produce a valid two-request trace; negative controls change only the
/// independent delivery capture, leaving old route observations untouched.
fn delivery_mutation(at_ms:u64,reason:&str,mutate:impl FnOnce(&mut ActivityObserved)) {
    let(run,mut o)=activity_control_for(Scenario::S2,None,true,None,Candidate::Allocated(rt::r(2)),at_ms);
    assert_eq!(checks::route_result(&run,&o,true,true),Ok(()));
    assert_eq!(checks::activity_release_result(&run,&o,false),Ok(()));
    mutate(&mut o);
    assert_eq!(checks::route_result(&run,&o,true,true),Err(reason));
}

/// Directly construct an observed entry rejection with no operations or
/// actual deliveries. The rejected input is not evidence of a delivery.
fn entry_rejected_control()->ActivityObserved {
    let mut config=rt::run_fixture(Scenario::S2).config;
    config.shared.clear();
    let first=rt::RunObserved{
        report:rt::Report{execution:"exec-1".into(),activity:None,scenario:Scenario::S2,outcome:Outcome::Rejected,
            release:Release::NotStarted,cause:Some(Error::InvalidInput),tasks:vec![],responses:vec![],artifacts:vec![],inference:vec![]},
        before_post_report_signal:None,inputs:vec![],calls:vec![],events:vec![],artifact_registrations:vec![],delivered_requests:vec![],
        final_slot:Slot::Ready,stop_requests:vec![],retries:0,config_before:config.clone(),config_after:config,
        untrusted_os_calls:vec![],accepted_count:0,waiting_child_slot:None,cleanup_deadlines:vec![]};
    ActivityObserved{first,next:None,next_backend_begins:0,deliveries:vec![],raw_responses:vec![],parent_wakes:vec![],budget_used:0,
        release_owners:vec![],release_trace:vec![],starts:vec![],stop_journal:vec![],activity_reported_ms:None,trace_count_before_report:None,
        response_sources:vec![],terminal_tasks:vec![],response_records:vec![],inference_records:vec![]}
}

/// RT-T04-H108: 正規S2。A解放完了→R2配送→受理→B開始を受理.
#[test]
fn rt_t04_h108_delivery_two_valid() {
    let(run,o)=activity_control_for(Scenario::S2,None,true,None,Candidate::Allocated(rt::r(2)),102);
    verify_normal(&run,None,&o);
}

/// RT-T04-H109: 解放完了とR2配送が同一msでも記録順が正規なら受理.
#[test]
fn rt_t04_h109_delivery_equal_clock() {
    let(run,o)=activity_control_for(Scenario::S2,None,true,None,Candidate::Allocated(rt::r(2)),101);
    verify_normal(&run,None,&o);
    let row=&o.deliveries[1];
    assert_eq!(o.release_trace[row.trace_before-1].at_ms,row.at_ms);
}

/// RT-T04-H110: S1正常およびA異常CONFIRMED/UNKNOWNでR1のみ配送 (受理).
#[test]
fn rt_t04_h110_delivery_root_only() {
    let(run,o)=activity_control_for(Scenario::S1,None,true,None,Candidate::Unallocated,102);
    verify_normal(&run,None,&o);
    assert_eq!(o.deliveries.len(),1);
    for release in [Release::Confirmed,Release::Unknown] {
        let(run,o)=a_control(release,true);
        assert_eq!(a_verify(&run,&o,true),Ok(()));
        assert_eq!(o.deliveries.len(),1);
    }
}

/// RT-T04-H111: 入力拒否NOT_STARTEDで実配送・受理・開始なし (受理).
#[test]
fn rt_t04_h111_delivery_not_started() {
    let o=entry_rejected_control();
    assert!(o.first.calls.is_empty()&&o.first.events.is_empty()&&o.first.accepted_count==0);
    assert_eq!(checks::delivery_result(&o),Ok(()));
}

/// RT-T04-H112: G登録後、A解放前にR2配送、旧受理は解放後 (拒否).
#[test]
fn rt_t04_h112_delivery_before_release() {
    delivery_mutation(102,"route.delivery.release",|o|{
        let before=event_index(&o.first.events,Event::ReleaseConfirmed(Person::A));
        let trace=o.release_trace.iter().position(|r|matches!(&r.event,ReleaseEvent::Proof(_))).unwrap();
        let row=&mut o.deliveries[1];
        row.events_before=before;row.trace_before=trace;row.at_ms=100;
    });
}

/// RT-T04-H113: 解放event既出でも同一msのREADY/正常解放報告前の配送 (拒否).
#[test]
fn rt_t04_h113_delivery_before_trace_complete() {
    for boundary in [ReleaseEvent::Ready,ReleaseEvent::Reported(Release::Confirmed,None)] {
        delivery_mutation(101,"route.delivery.release",|o|{
            let i=o.release_trace.iter().position(|r|r.owner.person==Person::A&&r.event==boundary).unwrap();
            o.deliveries[1].trace_before=i;
        });
    }
}

/// RT-T04-H114: R2受理済みの後での実配送境界 (拒否).
#[test]
fn rt_t04_h114_delivery_after_accept() {
    delivery_mutation(102,"route.delivery.order",|o|{
        o.deliveries[1].events_before=event_index(&o.first.events,Event::RequestAccepted(rt::r(2)))+1;
    });
}

/// RT-T04-H115: R1又はR2実配送記録の欠落 (個別拒否).
#[test]
fn rt_t04_h115_delivery_missing() {
    for index in 0..2 {delivery_mutation(102,"route.delivery.count",|o|{o.deliveries.remove(index);});}
}

/// RT-T04-H116: 余分・同数重複・他活動IDの実配送記録 (個別拒否).
#[test]
fn rt_t04_h116_delivery_extra_or_foreign() {
    delivery_mutation(102,"route.delivery.count",|o|{let row=o.deliveries[1].clone();o.deliveries.push(row);});
    delivery_mutation(102,"route.delivery.identity",|o|{o.deliveries[1]=o.deliveries[0].clone();});
    delivery_mutation(102,"route.delivery.identity",|o|{o.deliveries[1].request.id.activity=99;});
}

/// RT-T04-H117: 同一参照でR2原本の各フィールドだけを変える (個別拒否).
#[test]
fn rt_t04_h117_delivery_payload_mismatch() {
    for mutation in 0..6 {
        delivery_mutation(102,"route.delivery.payload",|o|{
            let r=&mut o.deliveries[1].request;
            match mutation {
                0=>r.sender=Actor::Root,
                1=>r.recipient="other".into(),
                2=>r.parent=None,
                3=>r.kind=Kind::Generate,
                4=>r.target=Some(rt::r(99)),
                _=>r.deadline-=1,
            }
        });
    }
}

/// RT-T04-H118: cursor範囲・逆行、時刻逆行・trace時刻矛盾 (個別拒否).
#[test]
fn rt_t04_h118_delivery_invalid_cursor() {
    delivery_mutation(102,"route.delivery.cursor",|o|o.deliveries[1].events_before=o.first.events.len()+1);
    delivery_mutation(102,"route.delivery.cursor",|o|o.deliveries[1].trace_before=o.release_trace.len()+1);
    delivery_mutation(102,"route.delivery.cursor",|o|o.deliveries[0].events_before=o.deliveries[1].events_before+1);
    delivery_mutation(102,"route.delivery.cursor",|o|o.deliveries[0].trace_before=o.deliveries[1].trace_before+1);
    delivery_mutation(102,"route.delivery.time",|o|o.deliveries[1].at_ms=0);
    delivery_mutation(102,"route.delivery.time",|o|o.deliveries[1].at_ms=100);
    delivery_mutation(102,"route.delivery.time",|o|o.deliveries[1].at_ms=104);
}

/// RT-T04-H119: A失敗・入口拒否・UNKNOWN後の次活動への禁止配送 (個別拒否).
#[test]
fn rt_t04_h119_delivery_forbidden_child() {
    for release in [Release::Confirmed,Release::Unknown] {
        let(run,mut o)=a_control(release,true);
        assert_eq!(a_verify(&run,&o,true),Ok(()));
        o.deliveries.push(RequestDelivery{request:rt::child_request(),at_ms:201,
            events_before:o.first.events.len(),trace_before:o.release_trace.len()});
        assert_eq!(a_verify(&run,&o,true),Err("route.delivery.count"));
    }
    let mut rejected=entry_rejected_control();
    assert_eq!(checks::delivery_result(&rejected),Ok(()));
    rejected.deliveries.push(RequestDelivery{request:rt::root_request(),at_ms:1,events_before:0,trace_before:0});
    assert_eq!(checks::delivery_result(&rejected),Err("route.delivery.count"));
    let(run,mut o)=a_control(Release::Unknown,true);
    assert_eq!(a_verify(&run,&o,true),Ok(()));
    let mut next=rt::root_request();next.id.activity=2;
    o.deliveries.push(RequestDelivery{request:next,at_ms:201,events_before:o.first.events.len(),trace_before:o.release_trace.len()});
    assert_eq!(a_verify(&run,&o,true),Err("route.delivery.count"));
}

/// Insert an independently specified forbidden OS record into a valid
/// sorted synthetic journal without altering other event identities.
fn extra_os_control(mode:OsMode,at_ms:u64,copies:usize,
    boundary:impl FnOnce(&OsEvidence)->OsBoundary,reason:&str) {
    let(e,mut rows)=lifecycle_control(mode);
    assert_eq!(checks::os_lifecycle_result(mode,&e,&rows),Ok(()));
    let row=OsRecord{at_ms,scope:e.plan.scope.clone(),invocation:e.allocated_invocation.clone(),boundary:boundary(&e)};
    let i=rows.partition_point(|r|r.at_ms<=at_ms);
    for _ in 0..copies {rows.insert(i,row.clone());}
    assert_eq!(checks::os_lifecycle_result(mode,&e,&rows),Err(reason));
}

/// RT-T04-H120: 3種のmode別正規イベント件数・内容 (受理).
#[test]
fn rt_t04_h120_os_mode_counts_valid() {
    for (mode,count) in [(OsMode::NormalStop,11),(OsMode::ParentAbnormal,12),(OsMode::ChildAliveAtCheck,12)] {
        let(e,rows)=lifecycle_control(mode);
        assert_eq!(rows.len(),count);
        assert_eq!(checks::os_lifecycle_result(mode,&e,&rows),Ok(()));
    }
}

/// RT-T04-H121: 正常停止へ異常配達1件を追加 (拒否).
#[test]
fn rt_t04_h121_os_normal_abnormal_single() {
    extra_os_control(OsMode::NormalStop,9,1,|e|OsBoundary::AbnormalDelivered(e.parent.clone(),true),"os.abnormal.forbidden");
}

/// RT-T04-H122: 正常停止へ同一親・同時刻の異常配達2件を追加 (拒否).
#[test]
fn rt_t04_h122_os_normal_abnormal_duplicate() {
    extra_os_control(OsMode::NormalStop,9,2,|e|OsBoundary::AbnormalDelivered(e.parent.clone(),true),"os.abnormal.forbidden");
}

/// RT-T04-H123: 子生存modeへ異常配達1件又は2件 (個別拒否).
#[test]
fn rt_t04_h123_os_child_abnormal_forbidden() {
    for copies in [1,2] {
        extra_os_control(OsMode::ChildAliveAtCheck,9,copies,|e|OsBoundary::AbnormalDelivered(e.parent.clone(),true),"os.abnormal.forbidden");
    }
}

/// RT-T04-H124: 親異常modeの必須異常配達重複 (拒否).
#[test]
fn rt_t04_h124_os_parent_abnormal_duplicate() {
    os_mutation(OsMode::ParentAbnormal,"os.abnormal",|rows|{let row=rows[1].clone();rows.insert(1,row);});
}

/// RT-T04-H125: 正常・親異常modeで禁止のChildInterim (個別拒否).
#[test]
fn rt_t04_h125_os_interim_forbidden() {
    for mode in [OsMode::NormalStop,OsMode::ParentAbnormal] {
        for copies in [1,2] {
            extra_os_control(mode,15,copies,|e|OsBoundary::ChildInterim(e.child.clone(),true,Some((Release::Unknown,Slot::Busy,false))),"os.interim.forbidden");
        }
    }
}

/// RT-T04-H126: 子生存modeの必須途中観測重複 (拒否).
#[test]
fn rt_t04_h126_os_interim_duplicate() {
    os_mutation(OsMode::ChildAliveAtCheck,"os.interim.missing",|rows|{let row=rows[3].clone();rows.insert(3,row);});
}

/// RT-T04-H127: 共通11kindごとの欠落・重複、各拒否理由を確認.
#[test]
fn rt_t04_h127_os_common_cardinality() {
    let(e,rows)=lifecycle_control(OsMode::NormalStop);
    assert_eq!(checks::os_lifecycle_result(OsMode::NormalStop,&e,&rows),Ok(()));
    assert_eq!(rows.len(),11);
    for (i,row) in rows.iter().enumerate() {
        let reason=match &row.boundary {
            OsBoundary::Stop=>"os.stop",
            OsBoundary::StartTerminal(_)|OsBoundary::StopTerminal(_)=>"os.job",
            OsBoundary::ParentExited(..)=>"os.parent",
            OsBoundary::ChildExited(_)=>"os.child",
            OsBoundary::Complete(_)=>"os.proof",
            OsBoundary::SocketRemoved|OsBoundary::ReservationReleased|OsBoundary::Confirmed|OsBoundary::Ready|OsBoundary::Reported=>"os.cleanup",
            _=>panic!("unexpected kind in valid normal fixture"),
        };
        os_mutation(OsMode::NormalStop,reason,|rows|{rows.remove(i);});
        os_mutation(OsMode::NormalStop,reason,|rows|{let row=rows[i].clone();rows.insert(i,row);});
    }
}

/// One controlled synthetic operation. Sent and receiver observations are
/// specified by the fixture, not copied by the verification helper.
type WireSample=(WireRequest,Reply,Vec<u8>,WireReceive,Option<WireResult>);
struct WireJournalControl {
    requests:Vec<WireRequest>, replies:Vec<Reply>, sent:Vec<Vec<u8>>,
    writes:Vec<Vec<unix_fixture::AcceptedWrite>>, observed:WireObserved, timeout_ms:u64,
}
impl WireJournalControl {
    /// Exercise precisely the verifier used by wire_case.
    fn verify(&self)->checks::Verdict {
        checks::wire_journal_result(&self.requests,&self.replies,&self.sent,&self.writes,&self.observed,self.timeout_ms)
    }
}
/// Assemble hypothetical independent server accepted writes and actual-read
/// terminal snapshots; no socket, product or external process is executed.
fn wire_journal_control(samples:Vec<WireSample>,timeout_ms:u64)->WireJournalControl {
    let(mut requests,mut replies,mut sent,mut writes,mut receives,mut results)=(vec![],vec![],vec![],vec![],vec![],vec![]);
    for (q,reply,raw,row,result) in samples {
        // Model accepted header and each actually written fragment as
        // separate records. The raw transcript can end before a fragment
        // is complete (e.g. early declared-length rejection).
        let mut accepted=vec![];
        let head_end=raw.windows(4).position(|b|b==b"\r\n\r\n").map_or(raw.len(),|i|i+4);
        let mut offset=0usize;
        for n in std::iter::once(head_end).chain(reply.fragments.iter().map(Vec::len)) {
            let end=offset.saturating_add(n).min(raw.len());
            if offset<end {
                accepted.push(unix_fixture::AcceptedWrite{at_ms:accepted.len() as u128+1,offset,bytes:raw[offset..end].to_vec()});
                offset=end;
            }
        }
        assert_eq!(offset,raw.len(),"synthetic server transcript extent");
        requests.push(q);replies.push(reply);sent.push(raw);writes.push(accepted);receives.push(row);
        if let Some(value)=result {results.push(value);}
    }
    let count=requests.len();
    let peak=receives.iter().map(|r|r.retained_peak).max().unwrap_or(0);
    let error=(results.len()!=count).then_some(Error::BackendFailure);
    let observed=WireObserved{results,error,peak_retained_body_bytes:peak,attempts:count,non_unix_attempts:0,proxy_attempts:0,
        request_timeouts_ms:vec![timeout_ms;count],elapsed_ms:1,receives};
    WireJournalControl{requests,replies,sent,writes,observed,timeout_ms}
}

/// Fixture HTTP header bytes as emitted by the fixed local server.
fn sample_header(reply:&Reply)->Vec<u8> {
    let mut h=format!("HTTP/1.1 {} fixture\r\nConnection: close\r\nContent-Type: application/json\r\n",reply.status);
    if let Some(n)=reply.declared {h.push_str(&format!("Content-Length: {n}\r\n"));}
    if let Some(location)=&reply.location {h.push_str(&format!("Location: {location}\r\n"));}
    h.push_str("\r\n");h.into_bytes()
}

/// Prescribed normal fixture payload and independently prescribed full read.
fn normal_wire_sample(api:Api,op:u64)->WireSample {
    let q=wire_request(api,op);
    let body=api_body(api);
    let reply=Reply::normal(body.clone());
    let header=sample_header(&reply);
    let mut sent=header.clone();sent.extend(&body);
    let row=WireReceive{operation:op,header,prefix:body.clone(),boundary_byte:None,decoded_count:body.len(),
        retained_peak:body.len(),end:WireEnd::Complete};
    (q,reply,sent,row,Some(WireResult{operation:op,body}))
}
fn five_wire_control()->WireJournalControl {
    wire_journal_control(APIS.iter().enumerate().map(|(i,&api)|normal_wire_sample(api,i as u64+1)).collect(),500)
}

/// Model status-only, full-header, or body-prefix receiver evidence
/// independently of the complete synthetic server transmission.
fn status_wire_sample(status:u16,location:Option<&str>,extent:usize)->WireSample {
    let q=wire_request(Api::Health,19);let body=api_body(Api::Health);
    let mut reply=Reply::normal(body.clone());reply.status=status;reply.location=location.map(str::to_owned);
    let full=sample_header(&reply);
    let mut sent=full.clone();sent.extend(&body);
    let header=if extent==0{format!("HTTP/1.1 {status} fixture\r\n").into_bytes()}else{full};
    let prefix=if extent==2{body[..3].to_vec()}else{vec![]};
    let row=WireReceive{operation:q.operation,header,prefix:prefix.clone(),boundary_byte:None,decoded_count:prefix.len(),
        retained_peak:prefix.len(),end:WireEnd::StatusRejected};
    (q,reply,sent,row,None)
}

/// Explicit zero-byte terminal observations from a close/timeout fixture.
fn empty_wire_sample(timeout:bool)->WireSample {
    let q=wire_request(Api::Health,19);
    let mut reply=Reply::normal(api_body(Api::Health));
    if timeout {reply.delay_ms=400;}else{reply.close_without_response=true;}
    let row=WireReceive{operation:q.operation,header:vec![],prefix:vec![],boundary_byte:None,
        decoded_count:0,retained_peak:0,end:if timeout{WireEnd::Timeout}else{WireEnd::ClosedBeforeResponse}};
    (q,reply,vec![],row,None)
}

/// Make a fresh valid journal for each single corruption and check the
/// precise error rather than accepting any failure/panic.
fn wire_journal_mutation(mut c:WireJournalControl,reason:&str,mutate:impl FnOnce(&mut WireObserved)) {
    assert_eq!(c.verify(),Ok(()));
    mutate(&mut c.observed);
    assert_eq!(c.verify(),Err(reason));
}

/// RT-T04-H128: 5正規操作の全受信終端記録 (受理).
#[test]
fn rt_t04_h128_wire_journal_five_valid() {
    assert_eq!(five_wire_control().verify(),Ok(()));
}

/// RT-T04-H129: 302 local/tcp・500 status実受信、正当な取得範囲 (受理).
#[test]
fn rt_t04_h129_wire_journal_status_valid() {
    for (status,location) in [(302,Some("/props")),(302,Some("http://127.0.0.1:9/")),(500,None)] {
        for extent in 0..3 {
            assert_eq!(wire_journal_control(vec![status_wire_sample(status,location,extent)],500).verify(),Ok(()));
        }
    }
}

/// RT-T04-H130: 実EOF・応答前切断0 byteの終端1行 (受理).
#[test]
fn rt_t04_h130_wire_journal_close_valid() {
    assert_eq!(wire_journal_control(vec![empty_wire_sample(false)],500).verify(),Ok(()));
}

/// RT-T04-H131: 実timeout、応答0 byteの終端1行 (受理).
#[test]
fn rt_t04_h131_wire_journal_timeout_valid() {
    assert_eq!(wire_journal_control(vec![empty_wire_sample(true)],100).verify(),Ok(()));
}

/// RT-T04-H132: 5正規操作に未要求operationの受信行だけを追加 (拒否).
#[test]
fn rt_t04_h132_wire_journal_foreign() {
    wire_journal_mutation(five_wire_control(),"wire.journal.operation",|o|{
        let mut row=o.receives[0].clone();row.operation=99;o.receives.push(row);
    });
}

/// RT-T04-H133: 同一operation受信終端の重複 (拒否).
#[test]
fn rt_t04_h133_wire_journal_duplicate() {
    wire_journal_mutation(five_wire_control(),"wire.journal.duplicate",|o|{let row=o.receives[0].clone();o.receives.push(row);});
}

/// RT-T04-H134: 正常多操作、status、close、timeoutの記録欠落 (個別拒否).
#[test]
fn rt_t04_h134_wire_journal_missing() {
    for i in 0..5 {wire_journal_mutation(five_wire_control(),"wire.journal.missing",|o|{o.receives.remove(i);});}
    for (sample,timeout) in [(status_wire_sample(500,None,1),500),(empty_wire_sample(false),500),(empty_wire_sample(true),100)] {
        wire_journal_mutation(wire_journal_control(vec![sample],timeout),"wire.journal.missing",|o|o.receives.clear());
    }
}

/// RT-T04-H135: 同一操作集合のまま終端順を逆転 (拒否).
#[test]
fn rt_t04_h135_wire_journal_reordered() {
    wire_journal_mutation(five_wire_control(),"wire.journal.order",|o|o.receives.swap(1,2));
}

/// RT-T04-H136: status/close/timeoutの実終端理由を変更 (個別拒否).
#[test]
fn rt_t04_h136_wire_journal_wrong_end() {
    for (sample,timeout,wrong) in [
        (status_wire_sample(500,None,1),500,WireEnd::Other),
        (empty_wire_sample(false),500,WireEnd::Timeout),
        (empty_wire_sample(true),100,WireEnd::ClosedBeforeResponse)] {
        wire_journal_mutation(wire_journal_control(vec![sample],timeout),"wire.journal.reason",|o|o.receives[0].end=wrong);
    }
}

/// RT-T04-H137: close/timeoutで未受信証拠を一項目だけ捏造 (個別拒否).
#[test]
fn rt_t04_h137_wire_journal_false_receipt() {
    for (is_timeout,timeout) in [(false,500),(true,100)] {
        for mutation in 0..5 {
            wire_journal_mutation(wire_journal_control(vec![empty_wire_sample(is_timeout)],timeout),"wire.journal.empty",|o|{
                let r=&mut o.receives[0];
                match mutation {0=>r.header.push(b'H'),1=>r.prefix.push(b'x'),2=>r.boundary_byte=Some(b'x'),3=>r.decoded_count=1,_=>r.retained_peak=1}
            });
        }
    }
}

/// RT-T04-H138: status行欠落・別status・独立送信prefixとのraw不一致 (個別拒否).
#[test]
fn rt_t04_h138_wire_journal_status_mismatch() {
    wire_journal_mutation(wire_journal_control(vec![status_wire_sample(500,None,0)],500),"wire.journal.status",|o|{o.receives[0].header.pop().expect("status CRLF");});
    wire_journal_mutation(wire_journal_control(vec![status_wire_sample(500,None,0)],500),"wire.journal.status",|o|o.receives[0].header[9]=b'4');
    wire_journal_mutation(wire_journal_control(vec![status_wire_sample(500,None,1)],500),"wire.journal.payload",|o|{
        let header=&mut o.receives[0].header;let index=header.len()-3;header[index]=b'!';
    });
}

/// RT-T04-H139: 全体journal経由で200分割・長さなし・不完全・2種上限拒否 (受理).
#[test]
fn rt_t04_h139_wire_journal_framing_valid() {
    let mut split=normal_wire_sample(Api::Health,19);
    split.1.fragments=split.1.fragments[0].chunks(7).map(|b|b.to_vec()).collect();
    let split=wire_journal_control(vec![split],500);
    assert!(split.writes[0].len()>2);
    assert_eq!(split.verify(),Ok(()));
    assert_eq!(wire_journal_control(vec![wire_control(false,LIMIT)],500).verify(),Ok(()));
    let mut incomplete=normal_wire_sample(Api::Health,19);
    incomplete.1.declared=Some(incomplete.1.declared.unwrap()+10);
    let header=sample_header(&incomplete.1);
    incomplete.2=header.clone();incomplete.2.extend(&incomplete.1.fragments[0]);
    incomplete.3.header=header;incomplete.3.end=WireEnd::Incomplete;incomplete.4=None;
    assert_eq!(wire_journal_control(vec![incomplete],500).verify(),Ok(()));
    assert_eq!(wire_journal_control(vec![wire_control(true,LIMIT+1)],500).verify(),Ok(()));
    assert_eq!(wire_journal_control(vec![wire_control(false,LIMIT+1)],500).verify(),Ok(()));
}

/// RT-T04-H140: 全体構造が正規でも境界byte欠落・別理由を共用検査で拒否.
#[test]
fn rt_t04_h140_wire_journal_framing_invalid() {
    wire_journal_mutation(wire_journal_control(vec![wire_control(false,LIMIT+1)],500),"wire.boundary",|o|{
        let r=&mut o.receives[0];r.boundary_byte=None;r.decoded_count=LIMIT;
    });
    wire_journal_mutation(wire_journal_control(vec![wire_control(false,LIMIT+1)],500),"wire.reason",|o|o.receives[0].end=WireEnd::Timeout);
}
