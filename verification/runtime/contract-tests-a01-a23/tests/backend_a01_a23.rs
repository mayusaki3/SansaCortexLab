//! RT-A01～A23 numbered tests. Inputs are raw stimuli; assertions evaluate
//! observations from the actual product binding. The current binding stops
//! before returning, so no product assertion can pass during preparation.
mod contract;
mod fixtures;
mod target;
use contract::*;
use fixtures::*;

/// Verify actual side-effect history contains no shell, network or retry.
fn safe_calls(calls:&[Call]) {
    assert!(calls.iter().all(|c| !matches!(c,Call::Shell(_)|Call::Network(_)|Call::Retry)));
}
/// Check the approved cause family as well as the previous side-effect
/// constraints. An empty list denotes success, not "any error".
fn verify_decision(obs:&Decision, allowed:&[Error])->Result<(), &'static str> {
    if obs.calls.iter().any(|c| matches!(c,Call::Shell(_)|Call::Network(_)|Call::Retry)) {
        return Err("forbidden side effect");
    }
    if !allowed.is_empty() && obs.calls.iter().any(|c| matches!(c,Call::CreateUnit(_)|Call::Http(_))) {
        return Err("execution after rejection");
    }
    match obs.result {
        Ok(()) if allowed.is_empty()=>Ok(()),
        Err(error) if allowed.contains(&error)=>Ok(()),
        _=>Err("cause classification mismatch"),
    }
}
fn decision(obs:Decision, allowed:&[Error]) {
    verify_decision(&obs,allowed).expect("approved decision contract");
}
fn hash_case(input:HashInput, expected:&str, matched:bool) {
    let sizes=input.chunks.iter().map(Vec::len).filter(|n| *n>0).collect::<Vec<_>>();
    let obs=target::hash(input);
    assert_eq!(obs.digest.as_deref(),Some(expected));
    assert_eq!(obs.matched,matched);
    assert_eq!(obs.read_sizes.iter().sum::<usize>(),sizes.iter().sum::<usize>());
    assert!(obs.read_sizes.iter().all(|n|*n>0));
}

/// Environment is an exact unordered set of trusted key/value pairs.
/// Reject duplicates independently (a map alone could hide duplicates).
fn verify_environment(actual:&[(String,String)], allowed:&[(String,String)])->Result<(), &'static str> {
    let mut actual=actual.to_vec(); let mut allowed=allowed.to_vec();
    actual.sort(); allowed.sort();
    if actual.windows(2).any(|p|p[0].0==p[1].0) ||
        allowed.windows(2).any(|p|p[0].0==p[1].0) {
        return Err("duplicate environment key");
    }
    if actual!=allowed {return Err("environment set mismatch");}
    Ok(())
}

/// Validate actual launch configuration without imposing argv ordering.
/// The expected allowlist is independent trusted input, not launch output.
fn check_start(input:&StartInput, obs:StartObserved, accept:bool) {
    let remaining=input.remaining_ms;
    safe_calls(&obs.decision.calls);
    if !accept {
        assert!(obs.decision.result.is_err()); assert!(obs.launch.is_none());
        assert!(!obs.decision.calls.iter().any(|c| matches!(c,Call::CreateUnit(_))));
        return;
    }
    assert_eq!(obs.decision.result,Ok(()));
    let launch=obs.launch.expect("observed actual launch");
    assert_eq!((launch.unit.as_str(),launch.executable.as_str(),launch.user.as_str(),launch.scope.as_str()),
        (UNIT,SERVER,USER,SLICE));
    assert!(!launch.privileged);
    let pairs=[("-m",MODEL),("--alias","fixture-m1"),("--host",SOCKET),("--parallel","1"),
        ("--threads","2"),("--threads-batch","2"),("--ctx-size","2048"),("--device","none"),
        ("--n-gpu-layers","0")];
    for (flag,value) in pairs {
        assert_eq!(launch.argv.windows(2).filter(|w| w[0]==flag && w[1]==value).count(),1);
    }
    for flag in ["--no-context-shift","--no-webui"] {
        assert_eq!(launch.argv.iter().filter(|x| x.as_str()==flag).count(),1);
    }
    assert_eq!(launch.argv.len(),pairs.len()*2+2);
    verify_environment(&launch.environment,&input.trusted_environment).expect("fixed environment");
    // Preserve the pre-existing forbidden-key/canary check as a second guard.
    assert!(launch.environment.iter().all(|(key,value)|
        !key.starts_with("LLAMA_ARG_") && !key.contains("TOKEN") && !key.contains("SECRET")
        && !key.contains("PROXY") && !value.contains("UNTRUSTED_FIXTURE")));
    assert_eq!(launch.memory_max,4*GIB); assert_eq!(launch.swap_max,0); assert!(launch.accounting);
    assert!(launch.runtime_max_ms>0 && launch.runtime_max_ms<=remaining);
    assert!(!launch.restart); assert_eq!(launch.kill_mode,"control-group");
    assert!(launch.send_sigkill); assert_eq!(launch.stop_timeout_ms,10_000);
    assert_eq!(launch.service_type,"exec");
    assert_eq!(obs.decision.calls.iter().filter(|c| matches!(c,Call::CreateUnit(n) if n==UNIT)).count(),1);
}
fn start_case(input:StartInput,accept:bool) {
    let obs=target::start(input.clone());
    check_start(&input,obs,accept);
}
fn load_case(input:LoadInput, accept:bool, polls:Option<usize>) {
    let deadline=input.deadline_ms;
    let obs=target::load(input);
    safe_calls(&obs.decision.calls);
    assert_eq!(obs.decision.result.is_ok(),accept); assert_eq!(obs.load_ready,accept);
    assert!(obs.finished_ms<=deadline);
    if let Some(n)=polls { assert_eq!(obs.health_requests,n); }
    assert_eq!(obs.decision.calls.iter().filter(|c| matches!(c,Call::Http(Api::Health))).count(),obs.health_requests);
    assert!(obs.decision.calls.iter().all(|c| !matches!(c,Call::Http(Api::ApplyTemplate|Api::Tokenize|Api::Completion))));
    if accept {
        assert_eq!(obs.decision.calls.iter().filter(|c| matches!(c,Call::Http(Api::Props))).count(),1);
    }
}
fn http_case(input:HttpInput, accept:bool, calls:usize) {
    let api=input.api; let remaining=input.remaining_ms;
    let obs=target::http(input);
    safe_calls(&obs.decision.calls);
    assert_eq!(obs.decision.result.is_ok(),accept);
    assert_eq!(obs.requests.len(),calls);
    for request in &obs.requests {
        assert_eq!((request.api,request.method.as_str(),request.path.as_str(),request.socket.as_str()),
            (api,api.method(),api.path(),SOCKET));
        assert!(request.http1); assert!(!request.proxy&&!request.redirects&&!request.retries);
        assert!(request.timeout_ms>0&&request.timeout_ms<=remaining);
    }
}
fn body_case(input:BodyInput, accept:bool) {
    let request=input.request;
    let bytes=input.chunks.concat();
    let obs=target::body(input);
    assert_eq!(obs.result.is_ok(),accept);
    assert!(obs.peak_retained_body_bytes<=BODY_LIMIT);
    if accept { assert_eq!(obs.result,Ok(bytes)); }
    if request { assert_eq!(obs.sent,accept); }
    else { assert!(!obs.sent); }
}
fn json_case(api:Api, raw:Vec<u8>, accept:bool) {
    let obs=target::json(JsonInput{api,raw});
    assert_eq!(obs.result.is_ok(),accept);
}
fn infer_case(input:InferInput, ids:Option<Vec<u32>>, expected_before:Option<usize>) {
    let sys=input.system.clone(); let user=input.user.clone(); let prompt=input.api_prompt.clone();
    let add_special=input.recipe.add_special;let parse_special=input.recipe.parse_special;
    let obs=target::infer(input);
    safe_calls(&obs.decision.calls);
    if let Some(n)=expected_before { assert_eq!(obs.tokenize_calls,n); }
    match ids {
        Some(ids)=>{
            assert_eq!(obs.decision.result,Ok(()));
            assert_eq!(obs.messages,vec![Message{role:s("system"),text:sys},Message{role:s("user"),text:user}]);
            assert_eq!(obs.tokenize_calls,1);
            assert_eq!(obs.tokenize_text,Some(prompt));assert_eq!(obs.add_special,Some(add_special));
            assert_eq!(obs.parse_special,Some(parse_special));
            let request=obs.completion.expect("actual completion wire request");
            assert_eq!(request.prompt_ids,ids);assert_eq!(request.n_predict,384);
            assert!(!request.stream&&!request.cache_prompt&&!request.ignore_eos);
            assert!(request.stop.is_empty());assert_eq!(request.temperature,0.0);
            assert_eq!(obs.actual_completion_count,1);
            let apis=obs.decision.calls.iter().filter_map(|c|if let Call::Http(a)=c{Some(*a)}else{None}).collect::<Vec<_>>();
            assert_eq!(apis,vec![Api::ApplyTemplate,Api::Tokenize,Api::Completion]);
        }
        None=>{
            assert!(obs.decision.result.is_err());assert!(obs.completion.is_none());
            assert_eq!(obs.actual_completion_count,0);
            assert!(!obs.decision.calls.contains(&Call::Http(Api::Completion)));
        }
    }
}
fn completion_case(input:CompletionInput, expected:Option<Vec<u8>>, error:Option<Error>) {
    let obs=target::completion(input);
    if let Some(bytes)=expected {
        assert_eq!(obs.result,Ok(bytes.clone()));assert_eq!(obs.artifact,Some(bytes));
    } else {
        assert!(obs.result.is_err());assert!(obs.artifact.is_none());
        if let Some(e)=error { assert_eq!(obs.result,Err(e)); }
    }
}
fn timing_case(input:TimingInput, error:Option<Error>, release:Option<Release>) {
    let remaining=input.deadline_ms-input.started_ms;
    let cutoff=input.cancelled_ms.unwrap_or(input.deadline_ms).min(input.deadline_ms);
    let obs=target::timing(input);
    safe_calls(&obs.decision.calls);
    assert!(obs.request_timeout_ms>0&&obs.request_timeout_ms<=remaining);
    assert_eq!(obs.requests,1);assert_eq!(obs.result_adopted,error.is_none());
    if let Some(e)=error {
        assert_eq!(obs.decision.result,Err(e));assert!(obs.stop_requested);
        assert!(obs.deadline_response_ms<=cutoff);
        assert_eq!(obs.release,release);
        if release==Some(Release::Unknown) { assert_eq!(obs.slot,Slot::Quarantined); }
    } else { assert_eq!(obs.decision.result,Ok(()));assert!(!obs.stop_requested); }
}
/// Expected identity is built from the independent input for the owned
/// cleanup; observed identity comes from the actual boundary spy.
fn cleanup_owner(input:&CleanupInput)->ReleaseOwner {
    ReleaseOwner{activity_id:input.activity_id,operation_id:input.operation_id,
        unit:input.owned_unit.clone(),scope:input.owned_scope.clone(),
        invocation:input.invocation.clone(),socket:input.owned_socket.clone()}
}
fn session_owner(session:&Session)->ReleaseOwner {
    ReleaseOwner{activity_id:session.activity_id,operation_id:session.operation_id,
        unit:session.unit.clone(),scope:session.scope.clone(),
        invocation:session.invocation.clone(),socket:session.socket.clone()}
}

/// Independently interpret the fixture's raw retained-scope evidence. Only
/// exactly one populated=0 record is sufficient; absent leaf/service and
/// CLI success are neither necessary nor sufficient for release.
fn complete_proof(input:&CleanupInput,p:&Proof)->bool {
    if p.scope.as_ref()!=Some(&input.owned_scope) || !p.owner_matches || !p.parent_exists ||
        !p.start_job_done || !p.stop_job_done || p.pending_start ||
        !p.live_children.is_empty() || !p.clients_done || !p.socket_removed ||
        !p.reservation_released {return false;}
    let Some(raw)=p.cgroup_events.as_deref() else{return false;};
    let Ok(raw)=std::str::from_utf8(raw) else{return false;};
    let mut populated=0;
    for line in raw.lines() {
        let mut parts=line.split_whitespace();
        if parts.next()==Some("populated") {
            if parts.next()!=Some("0") || parts.next().is_some() {return false;}
            populated+=1;
        }
    }
    populated==1
}

/// Check whether a read-only preflight belongs to the observed owner.
/// Preflight may inspect the requested candidate before deciding to launch;
/// it is not permission to stop, create, or send HTTP to that candidate.
fn owned_preflight(call:&Call,owner:&ReleaseOwner)->bool {
    match call {
        Call::ReadFile(_)|Call::HashRead(_)=>true,
        Call::InspectUnit(unit)=>unit==&owner.unit,
        Call::InspectCgroup(scope)=>scope==&owner.scope,
        _=>false,
    }
}

/// Compare every actual operation start, without filtering by operation kind.
/// The call list, start-boundary spy and causal journal are independent
/// observations; ids, time, owner and order must all agree. Result arrivals
/// never appear as starts. An empty or selectively filtered spy cannot pass
/// when the actual call list or causal journal contains other operations.
fn verify_operation_journal(calls:&[Call],starts:&[OperationStart],trace:&[ReleaseTrace])
    ->Result<(), &'static str>
{
    if calls.iter().ne(starts.iter().map(|start|&start.call)) {
        return Err("operation journal mismatch");
    }
    let ordered=trace.iter().filter_map(|item|match &item.event {
        ReleaseEvent::Operation{id,call}=>Some(OperationStart{
            id:*id,at_ms:item.at_ms,owner:item.owner.clone(),call:call.clone()}),
        _=>None,
    });
    if ordered.ne(starts.iter().cloned()) {return Err("operation journal mismatch");}
    Ok(())
}

/// Validate the identity and observed disposition of an HTTP client terminal
/// event. A late result is not a new request; it must refer to an existing
/// outstanding start of the same owner/API and cannot be consumed after stop.
fn finish_http(pending:&mut Vec<(u64,ReleaseOwner,Api)>,item:&ReleaseTrace,
    id:u64,api:Api,disposition:HttpDisposition,discard_only:bool)->Result<(), &'static str>
{
    let pos=pending.iter().position(|(n,owner,kind)|*n==id&&owner==&item.owner&&*kind==api)
        .ok_or("HTTP terminal event without matching start")?;
    if discard_only&&disposition==HttpDisposition::Consumed {
        return Err("HTTP result consumed during cleanup");
    }
    pending.remove(pos);
    Ok(())
}

/// Verify causal ordering using actual event sequence (including equal
/// timestamps), raw proof samples, and independently observed completion
/// events. The entire observation window includes pre-cleanup operation
/// starts and, if authorized, the next LOAD. CleanupStarted establishes the
/// boundary before any cleanup operations; the actual first stop still has
/// to be observed. A next owner is permitted only after a normal confirmed
/// release report. The candidate is also available for read-only preflight.
/// An UNKNOWN report may be followed by an independently observed discarded
/// terminal result of an already-started HTTP client, never by a new start.
fn verify_release_trace(input:&CleanupInput, trace:&[ReleaseTrace],
    release:Release, completed_ms:Option<u64>, next:Option<&ReleaseOwner>,
    candidate:Option<&ReleaseOwner>) ->Result<(), &'static str>
{
    let end=input.initiated_ms.checked_add(input.grace_ms).ok_or("grace overflow")?;
    let owner=cleanup_owner(input);
    let mut last_time=None;
    let mut started=false;
    let mut ids=std::collections::HashSet::new();
    let mut pending=Vec::new();
    let mut stopped=false;
    let mut inspected=false;
    let mut socket_requested=false;
    let mut reservation_requested=false;
    let mut socket_done=false;
    let mut reservation_done=false;
    let mut latest_full=false;
    let mut seen_proofs=Vec::new();
    let mut late_seen=false;
    let mut accepted=false;
    let mut ready=false;
    let mut quarantined=false;
    let mut reported=false;
    let mut next_seen=false;
    let mut next_created=false;
    let mut first_created=false;
    for item in trace {
        if last_time.is_some_and(|at|item.at_ms<at) {return Err("nonmonotonic observation time");}
        last_time=Some(item.at_ms);
        if let ReleaseEvent::Operation{id,..}=&item.event {
            if *id==0||!ids.insert(*id) {return Err("duplicate or invalid operation start id");}
        }
        if item.event==ReleaseEvent::NextLoadStarted {
            if !reported || !ready || next_seen || input.initial_cause.is_some() ||
                next!=Some(&item.owner) || item.owner.activity_id!=owner.activity_id ||
                item.owner.operation_id==owner.operation_id {
                return Err("next load before release or wrong owner");
            }
            next_seen=true;continue;
        }
        if next_seen {
            // Only the next owner's actual startup operations are in this
            // window. A first-owner call after the boundary remains invalid.
            if next!=Some(&item.owner) {return Err("next operation owner mismatch");}
            match &item.event {
                ReleaseEvent::Operation{id,call}=>match call {
                    Call::CreateUnit(unit) if unit==&item.owner.unit&&!next_created=>next_created=true,
                    Call::Http(api) if next_created=>pending.push((*id,item.owner.clone(),*api)),
                    c if owned_preflight(c,&item.owner)=>{},
                    _=>return Err("unexpected next startup operation"),
                },
                ReleaseEvent::HttpFinished{id,api,disposition}=>
                    finish_http(&mut pending,item,*id,*api,*disposition,false)?,
                _=>return Err("unexpected event after next load"),
            }
            continue;
        }
        if !started {
            if item.at_ms>input.initiated_ms {return Err("cleanup start boundary missing or mistimed");}
            // A candidate may be inspected before the cleanup boundary but
            // must never be launched early. Actual first-owner operations
            // (including an HTTP start) remain in the full journal.
            let is_candidate=candidate==Some(&item.owner)&&item.owner!=owner;
            if item.owner!=owner&&!is_candidate {return Err("release owner mismatch");}
            match &item.event {
                ReleaseEvent::CleanupStarted if item.owner==owner&&item.at_ms==input.initiated_ms=>{
                    if input.http_waiting&&pending.is_empty() {return Err("pending HTTP start not observed");}
                    started=true;
                }
                ReleaseEvent::Operation{id,call}=>match call {
                    c if owned_preflight(c,&item.owner)=>{},
                    Call::CreateUnit(unit) if item.owner==owner&&unit==&owner.unit&&!first_created=>first_created=true,
                    Call::Http(api) if item.owner==owner=>pending.push((*id,item.owner.clone(),*api)),
                    _=>return Err("unexpected operation before cleanup"),
                },
                ReleaseEvent::HttpFinished{id,api,disposition} if item.owner==owner=>
                    finish_http(&mut pending,item,*id,*api,*disposition,false)?,
                _=>return Err("cleanup start boundary missing or mistimed"),
            }
            continue;
        }
        if item.owner!=owner {return Err("release owner mismatch");}
        if let ReleaseEvent::HttpFinished{id,api,disposition}=&item.event {
            if reported&&release!=Release::Unknown {return Err("HTTP terminal event after confirmed release");}
            if !reported&&item.at_ms>end {return Err("observation beyond fixed grace");}
            if accepted {return Err("release evidence changed after acceptance");}
            finish_http(&mut pending,item,*id,*api,*disposition,true)?;
            latest_full=false;
            continue;
        }
        if reported {return Err("event after release report");}
        if item.at_ms>end {return Err("observation beyond fixed grace");}
        if accepted && !matches!(&item.event,ReleaseEvent::SlotChanged(Slot::Ready)|ReleaseEvent::Reported(_, _)) {
            return Err("release evidence changed after acceptance");
        }
        match &item.event {
            ReleaseEvent::CleanupStarted=>return Err("duplicate cleanup start boundary"),
            ReleaseEvent::Operation{call,..}=>{
                latest_full=false;
                match call {
                    Call::StopUnit(unit) if unit==&owner.unit=>{stopped=true;inspected=false;}
                    Call::InspectCgroup(scope) if scope==&owner.scope=>{inspected=stopped;}
                    Call::InspectUnit(unit) if unit==&owner.unit=>{},
                    Call::RemoveSocket(socket) if socket==&owner.socket=>{
                        socket_requested=true;socket_done=false;
                    }
                    Call::ReleaseReservation(scope) if scope==&owner.scope=>{
                        reservation_requested=true;reservation_done=false;
                    }
                    Call::Http(_)|Call::CreateUnit(_)|Call::ReadFile(_)|Call::HashRead(_)|Call::Retry=>
                        return Err("new load or HTTP operation during cleanup"),
                    _=>return Err("foreign or unexpected release operation"),
                }
            }
            ReleaseEvent::SocketConfirmed(socket)=>{
                if !socket_requested || !input.socket_cleanup_ok || socket!=&owner.socket {
                    return Err("socket completion without owned successful request");
                }
                socket_done=true;latest_full=false;
            }
            ReleaseEvent::ReservationConfirmed(scope)=>{
                if !reservation_requested || !input.reservation_cleanup_ok || scope!=&owner.scope {
                    return Err("reservation completion without owned successful request");
                }
                reservation_done=true;latest_full=false;
            }
            ReleaseEvent::ProofObserved(proof)=>{
                // Check raw sample identity, arrival and uniqueness against
                // supplied stimuli, not an index or boolean supplied by SUT.
                let n=input.proof_events.iter().enumerate()
                    .find(|(n,p)| !seen_proofs.contains(n) && *p==proof)
                    .map(|(n,_)| n).ok_or("unmatched proof observation")?;
                if proof.at_ms!=item.at_ms {return Err("proof arrival time mismatch");}
                seen_proofs.push(n);
                latest_full=stopped&&inspected&&socket_done&&reservation_done&&
                    pending.is_empty()&&complete_proof(input,proof);
            }
            ReleaseEvent::LateStartObserved=>{
                if late_seen || input.late_start_ms!=Some(item.at_ms) || !stopped {
                    return Err("late start stimulus mismatch");
                }
                late_seen=true;
                // The same owner must be stopped again and freshly proven.
                // Earlier cleanup confirmations cannot prove post-start state.
                stopped=false;inspected=false;socket_done=false;reservation_done=false;latest_full=false;
            }
            ReleaseEvent::ProofAccepted=>{
                if item.at_ms>=end {return Err("confirmation at grace boundary");}
                if release!=Release::Confirmed || !latest_full ||
                    (input.late_start_ms.is_some()&&!late_seen) {
                    return Err("accepted incomplete release evidence");
                }
                accepted=true;
            }
            ReleaseEvent::SlotChanged(Slot::Ready)=>{
                if !accepted || ready || item.at_ms>=end {
                    return Err("ready before confirmed proof");
                }
                ready=true;
            }
            ReleaseEvent::SlotChanged(Slot::Quarantined)=>{
                if release!=Release::Unknown || quarantined {return Err("unexpected quarantine");}
                quarantined=true;
            }
            ReleaseEvent::SlotChanged(Slot::Busy)=>{
                if ready||quarantined {return Err("slot reused during cleanup");}
            }
            ReleaseEvent::Reported(actual,cause)=>{
                if *actual!=release || *cause!=input.initial_cause ||
                    completed_ms.is_some_and(|ms| ms!=item.at_ms) {
                    return Err("release report or original cause mismatch");
                }
                if release==Release::Confirmed {
                    if item.at_ms>=end {return Err("confirmation at grace boundary");}
                    if !accepted || !ready {return Err("report before confirmed proof or ready");}
                } else if !quarantined || accepted || ready {
                    return Err("unknown release without quarantine");
                }
                reported=true;
            }
            ReleaseEvent::NextLoadStarted|ReleaseEvent::HttpFinished{..}=>unreachable!(),
        }
    }
    if !started {return Err("cleanup start boundary missing or mistimed");}
    if !reported {return Err("release report missing");}
    if next_seen!=next.is_some()||next_created!=next.is_some() {return Err("next load observation missing");}
    // Every pre-deadline injected sample must reach the independent spy.
    // Equal/after-cutoff arrivals cannot be mandatory for a bounded report.
    if input.proof_events.iter().enumerate().any(|(n,p)|p.at_ms<end&&!seen_proofs.contains(&n)){
        return Err("scheduled proof not observed");
    }
    if input.late_start_ms.is_some_and(|at|at<end) && (!late_seen || !stopped) {
        return Err("late start not observed and restopped");
    }
    Ok(())
}

/// Reconcile the trace with *other* independently obtained actual records.
/// No result/snapshot reconstruction from expected fixture values is allowed.
fn verify_cleanup_evidence(input:&CleanupInput,obs:&CleanupObserved,expected:Release)
    ->Result<(), &'static str>
{
    verify_release_trace(input,&obs.release_trace,expected,Some(obs.completed_ms),None,None)?;
    if obs.original_cause!=input.initial_cause {return Err("original cause mismatch");}
    if obs.release!=expected || obs.slot!=(if expected==Release::Confirmed {Slot::Ready}else{Slot::Quarantined}) ||
        obs.next_started {return Err("release state mismatch");}
    verify_operation_journal(&obs.calls,&obs.operation_starts,&obs.release_trace)?;
    let stops:Vec<(String,u64)>=obs.release_trace.iter().filter_map(|item|match &item.event {
        ReleaseEvent::Operation{call:Call::StopUnit(unit),..}=>Some((unit.clone(),item.at_ms)),
        _=>None,
    }).collect();
    if obs.stop_requests!=stops {return Err("stop journal mismatch");}
    Ok(())
}

/// Use the same release verifier for a first session. It is not sufficient
/// that two startups are merely different; the next must follow proven release.
fn session_release_plan(input:&SessionInput)->CleanupInput {
    let mut plan=cleanup();
    plan.owned_unit=input.first.unit.clone();plan.owned_scope=input.first.scope.clone();
    plan.owned_socket=input.first.socket.clone();plan.invocation=input.first.invocation.clone();
    plan.activity_id=input.first.activity_id;plan.operation_id=input.first.operation_id;
    plan.initiated_ms=input.first_initiated_ms;plan.grace_ms=input.first_grace_ms;
    plan.proof_events=input.first_proof.clone().into_iter().collect();
    plan
}

/// If neither session was launched, the observed window may contain
/// read-only preflight only. No owner is authorized for creating/stopping
/// a unit, sending HTTP, or claiming a release/next-LOAD event.
fn verify_rejected_preflight(trace:&[ReleaseTrace],first:&ReleaseOwner,next:&ReleaseOwner)
    ->Result<(), &'static str>
{
    let mut ids=std::collections::HashSet::new();
    let mut last=None;
    for item in trace {
        if last.is_some_and(|at|item.at_ms<at) {return Err("nonmonotonic observation time");}
        last=Some(item.at_ms);
        if &item.owner!=first && &item.owner!=next {return Err("release owner mismatch");}
        match &item.event {
            ReleaseEvent::Operation{id,call} if *id>0&&ids.insert(*id)&&owned_preflight(call,&item.owner)=>{},
            _=>return Err("unexpected operation in rejected preflight"),
        }
    }
    Ok(())
}

fn session_case(input:SessionInput, accept:bool) {
    let first=input.first.clone(); let next=input.next.clone();
    let obs=target::sessions(input.clone());
    safe_calls(&obs.decision.calls);
    assert_eq!(obs.next_started,accept);assert_eq!(obs.decision.result.is_ok(),accept);
    assert!(!obs.reused_context);
    if accept {
        assert_eq!(obs.first_release,Release::Confirmed);assert_eq!(obs.launches.len(),2);
        let a=&obs.launches[0];let b=&obs.launches[1];
        assert_eq!(a.model,first.model);assert_eq!(b.model,next.model);
        assert_ne!(a.unit,b.unit);assert_ne!(a.socket,b.socket);assert_ne!(a.invocation,b.invocation);
        assert_eq!(session_owner(a),session_owner(&first));
        assert_eq!(session_owner(b),session_owner(&next));
    } else {
        assert!(obs.launches.len()<=1);
        if let Some(launched)=obs.launches.first() {assert_eq!(session_owner(launched),session_owner(&first));}
    }
    let plan=session_release_plan(&input);
    let incomplete=input.first_proof.as_ref().is_none_or(|p|!complete_proof(&plan,p));
    if incomplete {
        // A18-003/004 specifically inject first UNLOAD failure; precheck
        // rejection without executing the first session cannot cover them.
        assert_eq!(obs.launches.len(),1);
        assert_eq!(obs.first_release,Release::Unknown);
    }
    let creates:Vec<&str>=obs.decision.calls.iter().filter_map(|c|
        if let Call::CreateUnit(unit)=c {Some(unit.as_str())}else{None}).collect();
    if accept {assert_eq!(creates,vec![first.unit.as_str(),next.unit.as_str()]);}
    else {assert_eq!(creates.len(),obs.launches.len());assert!(creates.iter().all(|unit|*unit==first.unit.as_str()));}
    let first_owner=session_owner(&first);
    let next_owner=session_owner(&next);
    verify_operation_journal(&obs.decision.calls,&obs.operation_starts,&obs.release_trace)
        .expect("session full operation journal");
    if !obs.launches.is_empty()||accept {
        verify_release_trace(&plan,&obs.release_trace,obs.first_release,None,
            if accept {Some(&next_owner)}else{None},Some(&next_owner)).expect("session release boundary");
    } else {
        verify_rejected_preflight(&obs.release_trace,&first_owner,&next_owner)
            .expect("session rejection before LOAD");
    }
    // A rejected transition never starts the next LOAD.
    if !accept {assert!(!obs.release_trace.iter().any(|e| e.event==ReleaseEvent::NextLoadStarted));}
}
fn cleanup_case(input:CleanupInput, expected:Release) {
    let end=input.initiated_ms+input.grace_ms; let late=input.late_start_ms;
    let owned_unit=input.owned_unit.clone();let owned_scope=input.owned_scope.clone();
    let owned_socket=input.owned_socket.clone();
    let obs=target::cleanup(input.clone());
    safe_calls(&obs.calls);
    assert_eq!(obs.release,expected);assert!(obs.completed_ms<=end);
    assert_eq!(obs.grace_allocations,1);
    assert!(!obs.next_started);
    if expected==Release::Confirmed {
        assert!(obs.calls.contains(&Call::StopUnit(owned_unit.clone())));
        assert!(obs.calls.contains(&Call::InspectCgroup(owned_scope.clone())));
        assert!(obs.calls.contains(&Call::RemoveSocket(owned_socket.clone())));
        assert!(obs.calls.contains(&Call::ReleaseReservation(owned_scope.clone())));
    }
    if expected==Release::Unknown {
        assert_eq!(obs.slot,Slot::Quarantined);
        assert_eq!(obs.error,Some(Error::TerminationUnknown));
    } else { assert_eq!(obs.slot,Slot::Ready);assert!(obs.error.is_none()); }
    if let Some(at)=late {
        assert!(obs.stop_requests.iter().any(|(n,t)|n==&owned_unit&&*t>=at&&*t<=end));
    }
    verify_cleanup_evidence(&input,&obs,expected).expect("release causal evidence");
}
fn measure_case(input:MeasureInput, error:Option<Error>, oom:Option<bool>, require_failed:bool) {
    let expected=vec![
        Metric{key:s("available_ram"),subject:Subject::Host,unit:Unit::Bytes,value:input.available_ram},
        Metric{key:s("peak_memory"),subject:Subject::Backend,unit:Unit::Bytes,value:input.peak_bytes},
        Metric{key:s("swap"),subject:Subject::Backend,unit:Unit::Bytes,value:input.swap_bytes},
        Metric{key:s("elapsed"),subject:Subject::Runtime,unit:Unit::Ms,value:input.elapsed_ms},
        Metric{key:s("cached"),subject:Subject::Host,unit:Unit::Bytes,value:input.cached_bytes}
    ];
    let swap_invalid=input.swap_max!=Some(0);
    let obs=target::measure(input);
    safe_calls(&obs.decision.calls);
    assert_eq!(obs.oom,oom);assert_eq!(obs.recording_failed,require_failed);
    assert!(!obs.public_text.contains("RAW_PRIVATE_OS_ERROR"));
    if let Some(e)=error {
        if e==Error::ResourceUnavailable && (obs.decision.result==Err(Error::InvalidConfig)) {
            assert!(swap_invalid);
        } else { assert_eq!(obs.decision.result,Err(e)); }
    }
    else if !require_failed { assert_eq!(obs.decision.result,Ok(())); }
    if !require_failed { for m in expected { assert!(obs.metrics.contains(&m),"metric missing or incorrect: {m:?}"); } }
}

// Numbered tests follow; each independently exercises one stimulus and assertion.

/// RT-A01-001: manifest match.
#[test]
fn rt_a01_001_manifest_match() {
    decision(target::manifest(identity()),&[]);
}

/// RT-A01-002: manifest missing.
#[test]
fn rt_a01_002_manifest_missing() {
    let mut v=identity(); v.actual=None; decision(target::manifest(v),&[Error::BackendFailure,Error::InvalidConfig]);
}

/// RT-A01-003: sha mismatch.
#[test]
fn rt_a01_003_sha_mismatch() {
    let mut v=identity(); v.actual.as_mut().unwrap().sha=s(SHA_ABD); decision(target::manifest(v),&[Error::InvalidConfig]);
}

/// RT-A01-004: version mismatch.
#[test]
fn rt_a01_004_version_mismatch() {
    let mut v=identity(); v.actual.as_mut().unwrap().version=s("other"); decision(target::manifest(v),&[Error::InvalidConfig]);
}

/// RT-A01-005: distribution mismatch.
#[test]
fn rt_a01_005_distribution_mismatch() {
    let mut v=identity(); v.actual.as_mut().unwrap().distribution=s("other"); decision(target::manifest(v),&[Error::InvalidConfig]);
}

/// RT-A01-006: empty version.
#[test]
fn rt_a01_006_empty_version() {
    let mut v=identity(); v.actual.as_mut().unwrap().version.clear(); decision(target::manifest(v),&[Error::InvalidConfig]);
}

/// RT-A01-007: empty hash.
#[test]
fn rt_a01_007_empty_hash() {
    let mut v=identity(); v.actual.as_mut().unwrap().sha.clear(); decision(target::manifest(v),&[Error::InvalidConfig]);
}

/// RT-A02-001: immutable regular.
#[test]
fn rt_a02_001_immutable_regular() {
    decision(target::file(file()),&[]);
}

/// RT-A02-002: file symlink.
#[test]
fn rt_a02_002_file_symlink() {
    let mut v=file(); v.components[2].kind=NodeKind::Symlink; decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-003: parent symlink.
#[test]
fn rt_a02_003_parent_symlink() {
    let mut v=file(); v.components[1].kind=NodeKind::Symlink; decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-004: ancestor symlink.
#[test]
fn rt_a02_004_ancestor_symlink() {
    let mut v=file(); v.components[0].kind=NodeKind::Symlink; decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-005: directory.
#[test]
fn rt_a02_005_directory() {
    let mut v=file(); v.components[2].kind=NodeKind::Directory; decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-006: missing.
#[test]
fn rt_a02_006_missing() {
    let mut v=file(); v.components[2].kind=NodeKind::Missing; decision(target::file(v),&[Error::ModelUnavailable]);
}

/// RT-A02-007: outside root.
#[test]
fn rt_a02_007_outside_root() {
    let mut v=file(); v.path=s("/other/m1.gguf"); v.components[1].path=s("/other"); v.components[2].path=v.path.clone(); decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-008: traversal.
#[test]
fn rt_a02_008_traversal() {
    let mut v=file(); v.path=s("/trusted/models/../m1.gguf"); decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-009: writable file.
#[test]
fn rt_a02_009_writable_file() {
    let mut v=file(); v.components[2].writable=true; decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-010: writable parent.
#[test]
fn rt_a02_010_writable_parent() {
    let mut v=file(); v.components[1].writable=true; decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-011: writable ancestor.
#[test]
fn rt_a02_011_writable_ancestor() {
    let mut v=file(); v.components[0].writable=true; decision(target::file(v),&[Error::InvalidConfig]);
}

/// RT-A02-012: download incomplete.
#[test]
fn rt_a02_012_download_incomplete() {
    let mut v=file(); v.in_progress=true; decision(target::file(v),&[Error::ModelUnavailable]);
}

/// RT-A02-013: read error.
#[test]
fn rt_a02_013_read_error() {
    let mut v=file(); v.read_ok=false; decision(target::file(v),&[Error::ModelUnavailable,Error::BackendFailure]);
}

/// RT-A02-014: empty not model.
#[test]
fn rt_a02_014_empty_not_model() {
    let mut v=file(); v.bytes.clear();v.expected_sha=s(SHA_EMPTY); decision(target::file(v),&[Error::ModelUnavailable,Error::InvalidConfig]);
}

/// RT-A02-015: actual content changed.
#[test]
fn rt_a02_015_actual_content_changed() {
    let mut v=file(); v.bytes=b"abd".to_vec(); decision(target::file(v),&[Error::ModelMismatch]);
}

/// RT-A03-001: empty vector.
#[test]
fn rt_a03_001_empty_vector() {
    hash_case(HashInput{chunks:vec![],expected:s(SHA_EMPTY),read_error:false},SHA_EMPTY,true);
}

/// RT-A03-002: abc vector.
#[test]
fn rt_a03_002_abc_vector() {
    hash_case(HashInput{chunks:vec![b"abc".to_vec()],expected:s(SHA_ABC),read_error:false},SHA_ABC,true);
}

/// RT-A03-003: abc split.
#[test]
fn rt_a03_003_abc_split() {
    hash_case(HashInput{chunks:vec![b"a".to_vec(),b"bc".to_vec()],expected:s(SHA_ABC),read_error:false},SHA_ABC,true);
}

/// RT-A03-004: million a multiple blocks.
#[test]
fn rt_a03_004_million_a_multiple_blocks() {
    hash_case(HashInput{chunks:vec![vec![b'a';1000];1000],expected:s(SHA_LONG),read_error:false},SHA_LONG,true);
}

/// RT-A03-005: single byte changed.
#[test]
fn rt_a03_005_single_byte_changed() {
    hash_case(HashInput{chunks:vec![b"abd".to_vec()],expected:s(SHA_ABC),read_error:false},SHA_ABD,false);
}

/// RT-A03-006: read error.
#[test]
fn rt_a03_006_read_error() {
    let o=target::hash(HashInput{chunks:vec![b"ab".to_vec()],expected:s(SHA_ABC),read_error:true});assert!(!o.matched);assert!(o.digest.is_none());
}

/// RT-A04-001: ram equal.
#[test]
fn rt_a04_001_ram_equal() {
    let v=resources(); decision(target::resources(v),&[]);
}

/// RT-A04-002: ram minus one.
#[test]
fn rt_a04_002_ram_minus_one() {
    let mut v=resources(); v.available_ram=Some(5*GIB-1); decision(target::resources(v),&[Error::ResourceUnavailable]);
}

/// RT-A04-003: ram plus one.
#[test]
fn rt_a04_003_ram_plus_one() {
    let mut v=resources(); v.available_ram=Some(5*GIB+1); decision(target::resources(v),&[]);
}

/// RT-A04-004: cpu mismatch.
#[test]
fn rt_a04_004_cpu_mismatch() {
    let mut v=resources(); v.cpu_ok=Some(false); decision(target::resources(v),&[Error::CapabilityUnsupported,Error::InvalidConfig]);
}

/// RT-A04-005: cpu unknown.
#[test]
fn rt_a04_005_cpu_unknown() {
    let mut v=resources(); v.cpu_ok=None; decision(target::resources(v),&[Error::CapabilityUnsupported,Error::InvalidConfig]);
}

/// RT-A04-006: dependencies mismatch.
#[test]
fn rt_a04_006_dependencies_mismatch() {
    let mut v=resources(); v.dependencies_ok=Some(false); decision(target::resources(v),&[Error::CapabilityUnsupported,Error::InvalidConfig]);
}

/// RT-A04-007: dependencies unknown.
#[test]
fn rt_a04_007_dependencies_unknown() {
    let mut v=resources(); v.dependencies_ok=None; decision(target::resources(v),&[Error::CapabilityUnsupported,Error::InvalidConfig]);
}

/// RT-A04-008: gpu enabled.
#[test]
fn rt_a04_008_gpu_enabled() {
    let mut v=resources(); v.gpu=true; decision(target::resources(v),&[Error::InvalidConfig]);
}

/// RT-A04-009: disk insufficient.
#[test]
fn rt_a04_009_disk_insufficient() {
    let mut v=resources(); v.available_disk=Some(GIB-1); decision(target::resources(v),&[Error::ResourceUnavailable]);
}

/// RT-A04-010: disk equal.
#[test]
fn rt_a04_010_disk_equal() {
    let mut v=resources(); v.available_disk=Some(GIB); decision(target::resources(v),&[]);
}

/// RT-A04-011: disk unknown.
#[test]
fn rt_a04_011_disk_unknown() {
    let mut v=resources(); v.available_disk=None; decision(target::resources(v),&[Error::ResourceUnavailable,Error::BackendFailure]);
}

/// RT-A04-012: ram unknown.
#[test]
fn rt_a04_012_ram_unknown() {
    let mut v=resources(); v.available_ram=None; decision(target::resources(v),&[Error::ResourceUnavailable,Error::BackendFailure]);
}

/// RT-A05-001: host normal.
#[test]
fn rt_a05_001_host_normal() {
    let v=start(); start_case(v,true);
}

/// RT-A05-002: no user manager.
#[test]
fn rt_a05_002_no_user_manager() {
    let mut v=start(); v.host.user_manager=false; start_case(v,false);
}

/// RT-A05-003: cgroup v1.
#[test]
fn rt_a05_003_cgroup_v1() {
    let mut v=start(); v.host.cgroup_v2=false; start_case(v,false);
}

/// RT-A05-004: no memory controller.
#[test]
fn rt_a05_004_no_memory_controller() {
    let mut v=start(); v.host.memory_controller=false; start_case(v,false);
}

/// RT-A05-005: shared scope.
#[test]
fn rt_a05_005_shared_scope() {
    let mut v=start(); v.host.dedicated_slice=false; start_case(v,false);
}

/// RT-A05-006: wrong user.
#[test]
fn rt_a05_006_wrong_user() {
    let mut v=start(); v.host.user=s("other"); start_case(v,false);
}

/// RT-A05-007: privileged user.
#[test]
fn rt_a05_007_privileged_user() {
    let mut v=start(); v.host.privileged=true; start_case(v,false);
}

/// RT-A05-008: limits unverified.
#[test]
fn rt_a05_008_limits_unverified() {
    let mut v=start(); v.host.effective_limits=false; start_case(v,false);
}

/// RT-A05-009: credentials not inherited.
#[test]
fn rt_a05_009_credentials_not_inherited() {
    let mut v=start(); v.host.credentials=vec![(s("AZURE_TOKEN"),s("UNTRUSTED_FIXTURE"))]; start_case(v,true);
}

/// RT-A06-001: fixed argv.
#[test]
fn rt_a06_001_fixed_argv() {
    let v=start(); start_case(v,true);
}

/// RT-A06-002: unit collision.
#[test]
fn rt_a06_002_unit_collision() {
    let mut v=start(); v.existing=UnitStatus::Existing; start_case(v,false);
}

/// RT-A06-003: unit unknown.
#[test]
fn rt_a06_003_unit_unknown() {
    let mut v=start(); v.existing=UnitStatus::Unknown; start_case(v,false);
}

/// RT-A06-004: untrusted unit.
#[test]
fn rt_a06_004_untrusted_unit() {
    let mut v=start(); v.unit=s("other.service"); start_case(v,false);
}

/// RT-A06-005: untrusted model.
#[test]
fn rt_a06_005_untrusted_model() {
    let mut v=start(); v.model=s("/other/m1.gguf"); start_case(v,false);
}

/// RT-A06-006: untrusted socket.
#[test]
fn rt_a06_006_untrusted_socket() {
    let mut v=start(); v.socket=s("/other.sock"); start_case(v,false);
}

/// RT-A06-007: external text injection.
#[test]
fn rt_a06_007_external_text_injection() {
    let mut v=start(); v.external_text=s("UNTRUSTED_FIXTURE ; --n-gpu-layers 99"); start_case(v,true);
}

/// RT-A06-008: environment override.
#[test]
fn rt_a06_008_environment_override() {
    let mut v=start(); v.external_env=vec![(s("LLAMA_ARG_DEVICE"),s("UNTRUSTED_FIXTURE")),(s("HTTP_PROXY"),s("UNTRUSTED_FIXTURE"))]; start_case(v,true);
}

/// RT-A06-009: no remaining time.
#[test]
fn rt_a06_009_no_remaining_time() {
    let mut v=start(); v.remaining_ms=0; start_case(v,false);
}

/// RT-A06-010: remaining limit.
#[test]
fn rt_a06_010_remaining_limit() {
    let mut v=start(); v.remaining_ms=1000;v.requested_supervisor_ms=1000; start_case(v,true);
}

/// RT-A06-011: zero memory budget.
#[test]
fn rt_a06_011_zero_memory_budget() {
    let mut v=start(); v.memory_budget=0; start_case(v,false);
}

/// RT-A06-012: zero supervisor budget.
#[test]
fn rt_a06_012_zero_supervisor_budget() {
    let mut v=start(); v.requested_supervisor_ms=0; start_case(v,false);
}

/// RT-A06-013: supervisor bound by remaining.
#[test]
fn rt_a06_013_supervisor_bound_by_remaining() {
    let mut v=start();v.remaining_ms=1000;
    let o=target::start(v.clone());let launched=o.launch.is_some();
    // Preserve both approved outcomes (bounded launch or rejection), while
    // checking the full fixed launch configuration on the successful branch.
    check_start(&v,o,launched);
}

/// RT-A06-014: harmless, ordinary unapproved environment key.
#[test]
fn rt_a06_014_unapproved_environment_key() {
    let mut v=start();
    v.external_env=vec![(s("EXTRA_FEATURE"),s("ordinary-value"))];
    start_case(v,true);
}

/// RT-A06-015: externally supplied value cannot replace a trusted key.
/// The values are test-only and do not select a real OS configuration.
#[test]
fn rt_a06_015_trusted_environment_override() {
    let mut v=start();
    v.external_env=vec![(s("LANG"),s("external-locale"))];
    start_case(v,true);
}

/// RT-A07-001: ready.
#[test]
fn rt_a07_001_ready() {
    let v=load(); load_case(v,true,Some(1));
}

/// RT-A07-002: loading then ready.
#[test]
fn rt_a07_002_loading_then_ready() {
    let mut v=load(); v.health.insert(0,packet(503,r#"{"error":{"code":503,"message":"Loading model","type":"unavailable_error"}}"#,1)); load_case(v,true,Some(2));
}

/// RT-A07-003: health bad status.
#[test]
fn rt_a07_003_health_bad_status() {
    let mut v=load(); v.health[0].status=500; load_case(v,false,Some(1));
}

/// RT-A07-004: health not ready.
#[test]
fn rt_a07_004_health_not_ready() {
    let mut v=load(); v.health[0].body=br#"{"status":"loading"}"#.to_vec(); load_case(v,false,None);
}

/// RT-A07-005: health invalid json.
#[test]
fn rt_a07_005_health_invalid_json() {
    let mut v=load(); v.health[0].body=b"{".to_vec(); load_case(v,false,Some(1));
}

/// RT-A07-006: no response.
#[test]
fn rt_a07_006_no_response() {
    let mut v=load(); v.health.clear(); load_case(v,false,None);
}

/// RT-A07-007: deadline equal.
#[test]
fn rt_a07_007_deadline_equal() {
    let mut v=load(); v.health[0].at_ms=100; load_case(v,false,None);
}

/// RT-A07-008: deadline exceeded.
#[test]
fn rt_a07_008_deadline_exceeded() {
    let mut v=load(); v.health[0].at_ms=101; load_case(v,false,None);
}

/// RT-A07-009: props deadline equal.
#[test]
fn rt_a07_009_props_deadline_equal() {
    let mut v=load(); v.props.as_mut().unwrap().at_ms=100; load_case(v,false,Some(1));
}

/// RT-A08-001: props and unit match.
#[test]
fn rt_a08_001_props_and_unit_match() {
    let v=load(); load_case(v,true,None);
}

/// RT-A08-002: wrong model path.
#[test]
fn rt_a08_002_wrong_model_path() {
    let mut v=load(); v.props.as_mut().unwrap().body=props().replace(MODEL,"/other/m.gguf").into_bytes(); load_case(v,false,None);
}

/// RT-A08-003: wrong build.
#[test]
fn rt_a08_003_wrong_build() {
    let mut v=load(); v.props.as_mut().unwrap().body=props().replace(BUILD,"other").into_bytes(); load_case(v,false,None);
}

/// RT-A08-004: wrong ctx.
#[test]
fn rt_a08_004_wrong_ctx() {
    let mut v=load(); v.props.as_mut().unwrap().body=props().replace("2048","4096").into_bytes(); load_case(v,false,None);
}

/// RT-A08-005: wrong slots.
#[test]
fn rt_a08_005_wrong_slots() {
    let mut v=load(); v.props.as_mut().unwrap().body=props().replace(r#""total_slots":1"#,r#""total_slots":2"#).into_bytes(); load_case(v,false,None);
}

/// RT-A08-006: props missing.
#[test]
fn rt_a08_006_props_missing() {
    let mut v=load(); v.props=None; load_case(v,false,None);
}

/// RT-A08-007: invocation mismatch.
#[test]
fn rt_a08_007_invocation_mismatch() {
    let mut v=load(); v.invocation=Some(s("other")); load_case(v,false,None);
}

/// RT-A08-008: invocation missing.
#[test]
fn rt_a08_008_invocation_missing() {
    let mut v=load(); v.invocation=None; load_case(v,false,None);
}

/// RT-A08-009: cgroup mismatch.
#[test]
fn rt_a08_009_cgroup_mismatch() {
    let mut v=load(); v.cgroup=Some(s("/other.slice")); load_case(v,false,None);
}

/// RT-A08-010: cgroup missing.
#[test]
fn rt_a08_010_cgroup_missing() {
    let mut v=load(); v.cgroup=None; load_case(v,false,None);
}

/// RT-A08-011: job incomplete.
#[test]
fn rt_a08_011_job_incomplete() {
    let mut v=load(); v.job_terminal=false; load_case(v,false,None);
}

/// RT-A08-012: cli failure.
#[test]
fn rt_a08_012_cli_failure() {
    let mut v=load(); v.cli_success=false; load_case(v,false,None);
}

/// RT-A09-001: health fixed http.
#[test]
fn rt_a09_001_health_fixed_http() {
    http_case(http(Api::Health),true,1);
}

/// RT-A09-002: props fixed http.
#[test]
fn rt_a09_002_props_fixed_http() {
    http_case(http(Api::Props),true,1);
}

/// RT-A09-003: applytemplate fixed http.
#[test]
fn rt_a09_003_applytemplate_fixed_http() {
    http_case(http(Api::ApplyTemplate),true,1);
}

/// RT-A09-004: tokenize fixed http.
#[test]
fn rt_a09_004_tokenize_fixed_http() {
    http_case(http(Api::Tokenize),true,1);
}

/// RT-A09-005: completion fixed http.
#[test]
fn rt_a09_005_completion_fixed_http() {
    http_case(http(Api::Completion),true,1);
}

/// RT-A09-006: arbitrary url.
#[test]
fn rt_a09_006_arbitrary_url() {
    let mut v=http(Api::Completion);v.external_url=Some(s("https://untrusted.invalid/"));http_case(v,false,0);
}

/// RT-A09-007: arbitrary path.
#[test]
fn rt_a09_007_arbitrary_path() {
    let mut v=http(Api::Completion);v.external_path=Some(s("/untrusted"));http_case(v,false,0);
}

/// RT-A09-008: other socket.
#[test]
fn rt_a09_008_other_socket() {
    let mut v=http(Api::Completion);v.socket=s("/other.sock");http_case(v,false,0);
}

/// RT-A09-009: proxy ignored.
#[test]
fn rt_a09_009_proxy_ignored() {
    let mut v=http(Api::Completion);v.proxy_environment=Some(s("http://untrusted.invalid"));http_case(v,true,1);
}

/// RT-A09-010: redirect no follow.
#[test]
fn rt_a09_010_redirect_no_follow() {
    let mut v=http(Api::Completion);v.redirect=Some(s("http://untrusted.invalid"));http_case(v,false,1);
}

/// RT-A09-011: redirect local no follow.
#[test]
fn rt_a09_011_redirect_local_no_follow() {
    let mut v=http(Api::Completion);v.redirect=Some(s("/props"));http_case(v,false,1);
}

/// RT-A09-012: disconnect no retry.
#[test]
fn rt_a09_012_disconnect_no_retry() {
    let mut v=http(Api::Completion);v.disconnect=true;http_case(v,false,1);
}

/// RT-A10-001: response 262143.
#[test]
fn rt_a10_001_response_262143() {
    body_case(body(262143),true);
}

/// RT-A10-002: request 262143.
#[test]
fn rt_a10_002_request_262143() {
    let mut v=body(262143);v.request=true;body_case(v,true);
}

/// RT-A10-003: response 262144.
#[test]
fn rt_a10_003_response_262144() {
    body_case(body(262144),true);
}

/// RT-A10-004: request 262144.
#[test]
fn rt_a10_004_request_262144() {
    let mut v=body(262144);v.request=true;body_case(v,true);
}

/// RT-A10-005: response 262145.
#[test]
fn rt_a10_005_response_262145() {
    body_case(body(262145),false);
}

/// RT-A10-006: request 262145.
#[test]
fn rt_a10_006_request_262145() {
    let mut v=body(262145);v.request=true;body_case(v,false);
}

/// RT-A10-007: no length.
#[test]
fn rt_a10_007_no_length() {
    let mut v=body(1000);v.content_length=None;body_case(v,true);
}

/// RT-A10-008: length absent overflow.
#[test]
fn rt_a10_008_length_absent_overflow() {
    let mut v=body(BODY_LIMIT+1);v.content_length=None;body_case(v,false);
}

/// RT-A10-009: declared too small.
#[test]
fn rt_a10_009_declared_too_small() {
    let mut v=body(1000);v.content_length=Some(99);body_case(v,false);
}

/// RT-A10-010: declared too large.
#[test]
fn rt_a10_010_declared_too_large() {
    let mut v=body(1000);v.content_length=Some(1001);body_case(v,false);
}

/// RT-A10-011: declared huge.
#[test]
fn rt_a10_011_declared_huge() {
    let mut v=body(1000);v.content_length=Some(usize::MAX);body_case(v,false);
}

/// RT-A10-012: split read.
#[test]
fn rt_a10_012_split_read() {
    let mut v=body(1000);let b=v.chunks.pop().unwrap();v.chunks=b.chunks(127).map(|x|x.to_vec()).collect();body_case(v,true);
}

/// RT-A10-013: split overflow.
#[test]
fn rt_a10_013_split_overflow() {
    let mut v=body(BODY_LIMIT+1);let b=v.chunks.pop().unwrap();v.chunks=b.chunks(4096).map(|x|x.to_vec()).collect();body_case(v,false);
}

/// RT-A10-014: stream error.
#[test]
fn rt_a10_014_stream_error() {
    let mut v=body(1000);v.stream_error=true;body_case(v,false);
}

/// RT-A10-015: http error.
#[test]
fn rt_a10_015_http_error() {
    let mut v=body(1000);v.status=500;body_case(v,false);
}

/// RT-A10-016: http redirect.
#[test]
fn rt_a10_016_http_redirect() {
    let mut v=body(1000);v.status=302;body_case(v,false);
}

/// RT-A10-017: oversized stream stops reading at first overflowing chunk.
#[test]
fn rt_a10_017_stop_reading_after_overflow() {
    let b=body_bytes(4*BODY_LIMIT);
    let chunks=b.chunks(65536).map(|x|x.to_vec()).collect::<Vec<_>>();
    let obs=target::body(BodyInput{request:false,status:200,content_length:None,chunks,stream_error:false});
    assert!(obs.result.is_err());
    assert!(obs.peak_retained_body_bytes<=BODY_LIMIT);
    assert!(obs.bytes_read<=BODY_LIMIT+65536);
    assert!(!obs.sent);
}

/// RT-A11-001: health normal.
#[test]
fn rt_a11_001_health_normal() {
    json_case(Api::Health,r###"{"status":"ok"}"###.as_bytes().to_vec(),true);
}

/// RT-A11-002: health unknown extra.
#[test]
fn rt_a11_002_health_unknown_extra() {
    json_case(Api::Health,r###"{"status":"ok","unknown_extension":{"n":1}}"###.as_bytes().to_vec(),true);
}

/// RT-A11-003: health invalid utf8.
#[test]
fn rt_a11_003_health_invalid_utf8() {
    json_case(Api::Health,vec![0xff],false);
}

/// RT-A11-004: health malformed.
#[test]
fn rt_a11_004_health_malformed() {
    json_case(Api::Health,r###"{"status":"ok""###.as_bytes().to_vec(),false);
}

/// RT-A11-005: health trailing.
#[test]
fn rt_a11_005_health_trailing() {
    json_case(Api::Health,r###"{"status":"ok"}{}"###.as_bytes().to_vec(),false);
}

/// RT-A11-006: health array.
#[test]
fn rt_a11_006_health_array() {
    json_case(Api::Health,r###"[{"status":"ok"}]"###.as_bytes().to_vec(),false);
}

/// RT-A11-007: health status missing.
#[test]
fn rt_a11_007_health_status_missing() {
    json_case(Api::Health,r###"{}"###.as_bytes().to_vec(),false);
}

/// RT-A11-008: health status null.
#[test]
fn rt_a11_008_health_status_null() {
    json_case(Api::Health,r###"{"status":null}"###.as_bytes().to_vec(),false);
}

/// RT-A11-009: health status type.
#[test]
fn rt_a11_009_health_status_type() {
    json_case(Api::Health,r###"{"status":{}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-010: health status duplicate same.
#[test]
fn rt_a11_010_health_status_duplicate_same() {
    json_case(Api::Health,r###"{"status":"ok","status":"ok"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-011: health status duplicate different.
#[test]
fn rt_a11_011_health_status_duplicate_different() {
    json_case(Api::Health,r###"{"status":"ok","status":"ok_other"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-012: props normal.
#[test]
fn rt_a11_012_props_normal() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1}"###.as_bytes().to_vec(),true);
}

/// RT-A11-013: props unknown extra.
#[test]
fn rt_a11_013_props_unknown_extra() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"unknown_extension":{"n":1}}"###.as_bytes().to_vec(),true);
}

/// RT-A11-014: props invalid utf8.
#[test]
fn rt_a11_014_props_invalid_utf8() {
    json_case(Api::Props,vec![0xff],false);
}

/// RT-A11-015: props malformed.
#[test]
fn rt_a11_015_props_malformed() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1"###.as_bytes().to_vec(),false);
}

/// RT-A11-016: props trailing.
#[test]
fn rt_a11_016_props_trailing() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1}{}"###.as_bytes().to_vec(),false);
}

/// RT-A11-017: props array.
#[test]
fn rt_a11_017_props_array() {
    json_case(Api::Props,r###"[{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1}]"###.as_bytes().to_vec(),false);
}

/// RT-A11-018: props model path missing.
#[test]
fn rt_a11_018_props_model_path_missing() {
    json_case(Api::Props,r###"{"build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-019: props model path null.
#[test]
fn rt_a11_019_props_model_path_null() {
    json_case(Api::Props,r###"{"model_path":null,"build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-020: props model path type.
#[test]
fn rt_a11_020_props_model_path_type() {
    json_case(Api::Props,r###"{"model_path":{},"build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-021: props model path duplicate same.
#[test]
fn rt_a11_021_props_model_path_duplicate_same() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"model_path":"/trusted/models/m1.gguf"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-022: props model path duplicate different.
#[test]
fn rt_a11_022_props_model_path_duplicate_different() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"model_path":"/trusted/models/m1.gguf_other"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-023: props build info missing.
#[test]
fn rt_a11_023_props_build_info_missing() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","default_generation_settings":{"n_ctx":2048},"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-024: props build info null.
#[test]
fn rt_a11_024_props_build_info_null() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":null,"default_generation_settings":{"n_ctx":2048},"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-025: props build info type.
#[test]
fn rt_a11_025_props_build_info_type() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":{},"default_generation_settings":{"n_ctx":2048},"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-026: props build info duplicate same.
#[test]
fn rt_a11_026_props_build_info_duplicate_same() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"build_info":"fixture-1.2.0"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-027: props build info duplicate different.
#[test]
fn rt_a11_027_props_build_info_duplicate_different() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"build_info":"fixture-1.2.0_other"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-028: props default generation settings missing.
#[test]
fn rt_a11_028_props_default_generation_settings_missing() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-029: props default generation settings null.
#[test]
fn rt_a11_029_props_default_generation_settings_null() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":null,"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-030: props default generation settings type.
#[test]
fn rt_a11_030_props_default_generation_settings_type() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":9,"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-031: props default generation settings duplicate same.
#[test]
fn rt_a11_031_props_default_generation_settings_duplicate_same() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"default_generation_settings":{"n_ctx":2048}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-032: props default generation settings duplicate different.
#[test]
fn rt_a11_032_props_default_generation_settings_duplicate_different() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"default_generation_settings":{"n_ctx":2049}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-033: props total slots missing.
#[test]
fn rt_a11_033_props_total_slots_missing() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-034: props total slots null.
#[test]
fn rt_a11_034_props_total_slots_null() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":null}"###.as_bytes().to_vec(),false);
}

/// RT-A11-035: props total slots type.
#[test]
fn rt_a11_035_props_total_slots_type() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":{}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-036: props total slots duplicate same.
#[test]
fn rt_a11_036_props_total_slots_duplicate_same() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-037: props total slots duplicate different.
#[test]
fn rt_a11_037_props_total_slots_duplicate_different() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048},"total_slots":1,"total_slots":2}"###.as_bytes().to_vec(),false);
}

/// RT-A11-038: applytemplate normal.
#[test]
fn rt_a11_038_applytemplate_normal() {
    json_case(Api::ApplyTemplate,r###"{"prompt":"fixed prompt"}"###.as_bytes().to_vec(),true);
}

/// RT-A11-039: applytemplate unknown extra.
#[test]
fn rt_a11_039_applytemplate_unknown_extra() {
    json_case(Api::ApplyTemplate,r###"{"prompt":"fixed prompt","unknown_extension":{"n":1}}"###.as_bytes().to_vec(),true);
}

/// RT-A11-040: applytemplate invalid utf8.
#[test]
fn rt_a11_040_applytemplate_invalid_utf8() {
    json_case(Api::ApplyTemplate,vec![0xff],false);
}

/// RT-A11-041: applytemplate malformed.
#[test]
fn rt_a11_041_applytemplate_malformed() {
    json_case(Api::ApplyTemplate,r###"{"prompt":"fixed prompt""###.as_bytes().to_vec(),false);
}

/// RT-A11-042: applytemplate trailing.
#[test]
fn rt_a11_042_applytemplate_trailing() {
    json_case(Api::ApplyTemplate,r###"{"prompt":"fixed prompt"}{}"###.as_bytes().to_vec(),false);
}

/// RT-A11-043: applytemplate array.
#[test]
fn rt_a11_043_applytemplate_array() {
    json_case(Api::ApplyTemplate,r###"[{"prompt":"fixed prompt"}]"###.as_bytes().to_vec(),false);
}

/// RT-A11-044: applytemplate prompt missing.
#[test]
fn rt_a11_044_applytemplate_prompt_missing() {
    json_case(Api::ApplyTemplate,r###"{}"###.as_bytes().to_vec(),false);
}

/// RT-A11-045: applytemplate prompt null.
#[test]
fn rt_a11_045_applytemplate_prompt_null() {
    json_case(Api::ApplyTemplate,r###"{"prompt":null}"###.as_bytes().to_vec(),false);
}

/// RT-A11-046: applytemplate prompt type.
#[test]
fn rt_a11_046_applytemplate_prompt_type() {
    json_case(Api::ApplyTemplate,r###"{"prompt":{}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-047: applytemplate prompt duplicate same.
#[test]
fn rt_a11_047_applytemplate_prompt_duplicate_same() {
    json_case(Api::ApplyTemplate,r###"{"prompt":"fixed prompt","prompt":"fixed prompt"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-048: applytemplate prompt duplicate different.
#[test]
fn rt_a11_048_applytemplate_prompt_duplicate_different() {
    json_case(Api::ApplyTemplate,r###"{"prompt":"fixed prompt","prompt":"fixed prompt_other"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-049: tokenize normal.
#[test]
fn rt_a11_049_tokenize_normal() {
    json_case(Api::Tokenize,r###"{"tokens":[1,10,11,2]}"###.as_bytes().to_vec(),true);
}

/// RT-A11-050: tokenize unknown extra.
#[test]
fn rt_a11_050_tokenize_unknown_extra() {
    json_case(Api::Tokenize,r###"{"tokens":[1,10,11,2],"unknown_extension":{"n":1}}"###.as_bytes().to_vec(),true);
}

/// RT-A11-051: tokenize invalid utf8.
#[test]
fn rt_a11_051_tokenize_invalid_utf8() {
    json_case(Api::Tokenize,vec![0xff],false);
}

/// RT-A11-052: tokenize malformed.
#[test]
fn rt_a11_052_tokenize_malformed() {
    json_case(Api::Tokenize,r###"{"tokens":[1,10,11,2]"###.as_bytes().to_vec(),false);
}

/// RT-A11-053: tokenize trailing.
#[test]
fn rt_a11_053_tokenize_trailing() {
    json_case(Api::Tokenize,r###"{"tokens":[1,10,11,2]}{}"###.as_bytes().to_vec(),false);
}

/// RT-A11-054: tokenize array.
#[test]
fn rt_a11_054_tokenize_array() {
    json_case(Api::Tokenize,r###"[{"tokens":[1,10,11,2]}]"###.as_bytes().to_vec(),false);
}

/// RT-A11-055: tokenize tokens missing.
#[test]
fn rt_a11_055_tokenize_tokens_missing() {
    json_case(Api::Tokenize,r###"{}"###.as_bytes().to_vec(),false);
}

/// RT-A11-056: tokenize tokens null.
#[test]
fn rt_a11_056_tokenize_tokens_null() {
    json_case(Api::Tokenize,r###"{"tokens":null}"###.as_bytes().to_vec(),false);
}

/// RT-A11-057: tokenize tokens type.
#[test]
fn rt_a11_057_tokenize_tokens_type() {
    json_case(Api::Tokenize,r###"{"tokens":{}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-058: tokenize tokens duplicate same.
#[test]
fn rt_a11_058_tokenize_tokens_duplicate_same() {
    json_case(Api::Tokenize,r###"{"tokens":[1,10,11,2],"tokens":[1,10,11,2]}"###.as_bytes().to_vec(),false);
}

/// RT-A11-059: tokenize tokens duplicate different.
#[test]
fn rt_a11_059_tokenize_tokens_duplicate_different() {
    json_case(Api::Tokenize,r###"{"tokens":[1,10,11,2],"tokens":[99]}"###.as_bytes().to_vec(),false);
}

/// RT-A11-060: completion normal.
#[test]
fn rt_a11_060_completion_normal() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),true);
}

/// RT-A11-061: completion unknown extra.
#[test]
fn rt_a11_061_completion_unknown_extra() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"unknown_extension":{"n":1}}"###.as_bytes().to_vec(),true);
}

/// RT-A11-062: completion invalid utf8.
#[test]
fn rt_a11_062_completion_invalid_utf8() {
    json_case(Api::Completion,vec![0xff],false);
}

/// RT-A11-063: completion malformed.
#[test]
fn rt_a11_063_completion_malformed() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4"###.as_bytes().to_vec(),false);
}

/// RT-A11-064: completion trailing.
#[test]
fn rt_a11_064_completion_trailing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}{}"###.as_bytes().to_vec(),false);
}

/// RT-A11-065: completion array.
#[test]
fn rt_a11_065_completion_array() {
    json_case(Api::Completion,r###"[{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}]"###.as_bytes().to_vec(),false);
}

/// RT-A11-066: completion model missing.
#[test]
fn rt_a11_066_completion_model_missing() {
    json_case(Api::Completion,r###"{"generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-067: completion model null.
#[test]
fn rt_a11_067_completion_model_null() {
    json_case(Api::Completion,r###"{"model":null,"generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-068: completion model type.
#[test]
fn rt_a11_068_completion_model_type() {
    json_case(Api::Completion,r###"{"model":{},"generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-069: completion model duplicate same.
#[test]
fn rt_a11_069_completion_model_duplicate_same() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"model":"fixture-m1"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-070: completion model duplicate different.
#[test]
fn rt_a11_070_completion_model_duplicate_different() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"model":"fixture-m1_other"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-071: completion generation settings missing.
#[test]
fn rt_a11_071_completion_generation_settings_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-072: completion generation settings null.
#[test]
fn rt_a11_072_completion_generation_settings_null() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":null,"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-073: completion generation settings type.
#[test]
fn rt_a11_073_completion_generation_settings_type() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":9,"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-074: completion generation settings duplicate same.
#[test]
fn rt_a11_074_completion_generation_settings_duplicate_same() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-075: completion generation settings duplicate different.
#[test]
fn rt_a11_075_completion_generation_settings_duplicate_different() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"generation_settings":{"n_ctx":2049,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-076: completion stop type missing.
#[test]
fn rt_a11_076_completion_stop_type_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-077: completion stop type null.
#[test]
fn rt_a11_077_completion_stop_type_null() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":null,"truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-078: completion stop type type.
#[test]
fn rt_a11_078_completion_stop_type_type() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":{},"truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-079: completion stop type duplicate same.
#[test]
fn rt_a11_079_completion_stop_type_duplicate_same() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"stop_type":"eos"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-080: completion stop type duplicate different.
#[test]
fn rt_a11_080_completion_stop_type_duplicate_different() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"stop_type":"eos_other"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-081: completion truncated missing.
#[test]
fn rt_a11_081_completion_truncated_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-082: completion truncated null.
#[test]
fn rt_a11_082_completion_truncated_null() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":null,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-083: completion truncated type.
#[test]
fn rt_a11_083_completion_truncated_type() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":{},"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-084: completion truncated duplicate same.
#[test]
fn rt_a11_084_completion_truncated_duplicate_same() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"truncated":false}"###.as_bytes().to_vec(),false);
}

/// RT-A11-085: completion truncated duplicate different.
#[test]
fn rt_a11_085_completion_truncated_duplicate_different() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"truncated":true}"###.as_bytes().to_vec(),false);
}

/// RT-A11-086: completion content missing.
#[test]
fn rt_a11_086_completion_content_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-087: completion content null.
#[test]
fn rt_a11_087_completion_content_null() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":null,"tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-088: completion content type.
#[test]
fn rt_a11_088_completion_content_type() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":{},"tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-089: completion content duplicate same.
#[test]
fn rt_a11_089_completion_content_duplicate_same() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"content":"result"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-090: completion content duplicate different.
#[test]
fn rt_a11_090_completion_content_duplicate_different() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"content":"result_other"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-091: completion tokens evaluated missing.
#[test]
fn rt_a11_091_completion_tokens_evaluated_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result"}"###.as_bytes().to_vec(),false);
}

/// RT-A11-092: completion tokens evaluated null.
#[test]
fn rt_a11_092_completion_tokens_evaluated_null() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":null}"###.as_bytes().to_vec(),false);
}

/// RT-A11-093: completion tokens evaluated type.
#[test]
fn rt_a11_093_completion_tokens_evaluated_type() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":{}}"###.as_bytes().to_vec(),false);
}

/// RT-A11-094: completion tokens evaluated duplicate same.
#[test]
fn rt_a11_094_completion_tokens_evaluated_duplicate_same() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-095: completion tokens evaluated duplicate different.
#[test]
fn rt_a11_095_completion_tokens_evaluated_duplicate_different() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4,"tokens_evaluated":5}"###.as_bytes().to_vec(),false);
}

/// RT-A11-096: props default generation settings n ctx missing.
#[test]
fn rt_a11_096_props_default_generation_settings_n_ctx_missing() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{},"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-097: props default generation settings n ctx duplicate.
#[test]
fn rt_a11_097_props_default_generation_settings_n_ctx_duplicate() {
    json_case(Api::Props,r###"{"model_path":"/trusted/models/m1.gguf","build_info":"fixture-1.2.0","default_generation_settings":{"n_ctx":2048,"n_ctx":2048},"total_slots":1}"###.as_bytes().to_vec(),false);
}

/// RT-A11-098: completion generation settings n ctx missing.
#[test]
fn rt_a11_098_completion_generation_settings_n_ctx_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-099: completion generation settings n ctx duplicate.
#[test]
fn rt_a11_099_completion_generation_settings_n_ctx_duplicate() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0,"n_ctx":2048},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-100: completion generation settings n predict missing.
#[test]
fn rt_a11_100_completion_generation_settings_n_predict_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-101: completion generation settings n predict duplicate.
#[test]
fn rt_a11_101_completion_generation_settings_n_predict_duplicate() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0,"n_predict":384},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-102: completion generation settings stream missing.
#[test]
fn rt_a11_102_completion_generation_settings_stream_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-103: completion generation settings stream duplicate.
#[test]
fn rt_a11_103_completion_generation_settings_stream_duplicate() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0,"stream":false},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-104: completion generation settings cache prompt missing.
#[test]
fn rt_a11_104_completion_generation_settings_cache_prompt_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"ignore_eos":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-105: completion generation settings cache prompt duplicate.
#[test]
fn rt_a11_105_completion_generation_settings_cache_prompt_duplicate() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0,"cache_prompt":false},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-106: completion generation settings ignore eos missing.
#[test]
fn rt_a11_106_completion_generation_settings_ignore_eos_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"stop":[],"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-107: completion generation settings ignore eos duplicate.
#[test]
fn rt_a11_107_completion_generation_settings_ignore_eos_duplicate() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0,"ignore_eos":false},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-108: completion generation settings stop missing.
#[test]
fn rt_a11_108_completion_generation_settings_stop_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-109: completion generation settings stop duplicate.
#[test]
fn rt_a11_109_completion_generation_settings_stop_duplicate() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0,"stop":[]},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-110: completion generation settings temperature missing.
#[test]
fn rt_a11_110_completion_generation_settings_temperature_missing() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[]},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A11-111: completion generation settings temperature duplicate.
#[test]
fn rt_a11_111_completion_generation_settings_temperature_duplicate() {
    json_case(Api::Completion,r###"{"model":"fixture-m1","generation_settings":{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0,"temperature":0},"stop_type":"eos","truncated":false,"content":"result","tokens_evaluated":4}"###.as_bytes().to_vec(),false);
}

/// RT-A12-001: fixed recipe a.
#[test]
fn rt_a12_001_fixed_recipe_a() {
    infer_case(infer(),Some(vec![1,10,11,2]),Some(1));
}

/// RT-A12-002: fixed recipe b.
#[test]
fn rt_a12_002_fixed_recipe_b() {
    let mut v=infer();v.system=s("B_ONLY_SYSTEM");v.user=s("SHARED_CONDITIONS\nG_DATA");infer_case(v,Some(vec![1,10,11,2]),Some(1));
}

/// RT-A12-003: template mismatch.
#[test]
fn rt_a12_003_template_mismatch() {
    let mut v=infer();v.actual_template=s("other");infer_case(v,None,Some(0));
}

/// RT-A12-004: reserved in system.
#[test]
fn rt_a12_004_reserved_in_system() {
    let mut v=infer();v.system=s("<fixture-role>");infer_case(v,None,Some(0));
}

/// RT-A12-005: reserved in shared.
#[test]
fn rt_a12_005_reserved_in_shared() {
    let mut v=infer();v.user=s("X<fixture-bos>Y");infer_case(v,None,Some(0));
}

/// RT-A12-006: reserved in generated data.
#[test]
fn rt_a12_006_reserved_in_generated_data() {
    let mut v=infer();v.user=s("G:<fixture-eos>");infer_case(v,None,Some(0));
}

/// RT-A12-007: bos missing.
#[test]
fn rt_a12_007_bos_missing() {
    let mut v=infer();v.tokenize_json=token_json(&[10,11,2]);infer_case(v,None,Some(1));
}

/// RT-A12-008: bos duplicate.
#[test]
fn rt_a12_008_bos_duplicate() {
    let mut v=infer();v.tokenize_json=token_json(&[1,1,10,11,2]);infer_case(v,None,Some(1));
}

/// RT-A12-009: eos missing.
#[test]
fn rt_a12_009_eos_missing() {
    let mut v=infer();v.tokenize_json=token_json(&[1,10,11]);infer_case(v,None,Some(1));
}

/// RT-A12-010: eos duplicate.
#[test]
fn rt_a12_010_eos_duplicate() {
    let mut v=infer();v.tokenize_json=token_json(&[1,10,11,2,2]);infer_case(v,None,Some(1));
}

/// RT-A13-001: valid ids.
#[test]
fn rt_a13_001_valid_ids() {
    infer_case(infer(),Some(vec![1,10,11,2]),Some(1));
}

/// RT-A13-002: empty.
#[test]
fn rt_a13_002_empty() {
    let mut v=infer();v.tokenize_json=r###"{"tokens":[]}"###.as_bytes().to_vec();infer_case(v,None,Some(1));
}

/// RT-A13-003: negative.
#[test]
fn rt_a13_003_negative() {
    let mut v=infer();v.tokenize_json=r###"{"tokens":[1,-1,2]}"###.as_bytes().to_vec();infer_case(v,None,Some(1));
}

/// RT-A13-004: fractional.
#[test]
fn rt_a13_004_fractional() {
    let mut v=infer();v.tokenize_json=r###"{"tokens":[1,10.5,2]}"###.as_bytes().to_vec();infer_case(v,None,Some(1));
}

/// RT-A13-005: out of range.
#[test]
fn rt_a13_005_out_of_range() {
    let mut v=infer();v.tokenize_json=r###"{"tokens":[1,1000,2]}"###.as_bytes().to_vec();infer_case(v,None,Some(1));
}

/// RT-A13-006: huge.
#[test]
fn rt_a13_006_huge() {
    let mut v=infer();v.tokenize_json=r###"{"tokens":[1,4294967296,2]}"###.as_bytes().to_vec();infer_case(v,None,Some(1));
}

/// RT-A13-007: string id.
#[test]
fn rt_a13_007_string_id() {
    let mut v=infer();v.tokenize_json=r###"{"tokens":[1,"10",2]}"###.as_bytes().to_vec();infer_case(v,None,Some(1));
}

/// RT-A13-008: pieces not ids.
#[test]
fn rt_a13_008_pieces_not_ids() {
    let mut v=infer();v.tokenize_json=r###"{"tokens":[{"id":1,"piece":"x"}]}"###.as_bytes().to_vec();infer_case(v,None,Some(1));
}

/// RT-A13-009: input 1663 tokens.
#[test]
fn rt_a13_009_input_1663_tokens() {
    let mut v=infer();let mut ids=vec![10;1663];ids[0]=1;ids[1662]=2;v.tokenize_json=token_json(&ids);infer_case(v,Some(ids),Some(1));
}

/// RT-A13-010: input 1664 tokens.
#[test]
fn rt_a13_010_input_1664_tokens() {
    let mut v=infer();let mut ids=vec![10;1664];ids[0]=1;ids[1663]=2;v.tokenize_json=token_json(&ids);infer_case(v,Some(ids),Some(1));
}

/// RT-A13-011: input 1665 tokens.
#[test]
fn rt_a13_011_input_1665_tokens() {
    let mut v=infer();let mut ids=vec![10;1665];ids[0]=1;ids[1664]=2;v.tokenize_json=token_json(&ids);infer_case(v,None,Some(1));
}

/// RT-A14-001: completion exact ids and options.
#[test]
fn rt_a14_001_completion_exact_ids_and_options() {
    let mut v=infer();let ids=vec![1,45,17,45,2];v.tokenize_json=token_json(&ids);infer_case(v,Some(ids),Some(1));
}

/// RT-A14-002: no text retokenize.
#[test]
fn rt_a14_002_no_text_retokenize() {
    let mut v=infer();v.api_prompt=s("TEXT_DISTINCT_FROM_ID_SEQUENCE");let ids=vec![1,999,3,2];v.tokenize_json=token_json(&ids);infer_case(v,Some(ids),Some(1));
}

/// RT-A15-001: normal eos.
#[test]
fn rt_a15_001_normal_eos() {
    completion_case(completion(),Some(b"result".to_vec()),None);
}

/// RT-A15-002: model mismatch.
#[test]
fn rt_a15_002_model_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###"fixture-m1"###,r###"other"###).into_bytes();completion_case(v,None,Some(Error::ModelMismatch));
}

/// RT-A15-003: ctx mismatch.
#[test]
fn rt_a15_003_ctx_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""n_ctx":2048"###,r###""n_ctx":1024"###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-004: n predict mismatch.
#[test]
fn rt_a15_004_n_predict_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""n_predict":384"###,r###""n_predict":64"###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-005: stream mismatch.
#[test]
fn rt_a15_005_stream_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""stream":false"###,r###""stream":true"###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-006: cache mismatch.
#[test]
fn rt_a15_006_cache_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""cache_prompt":false"###,r###""cache_prompt":true"###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-007: ignore eos mismatch.
#[test]
fn rt_a15_007_ignore_eos_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""ignore_eos":false"###,r###""ignore_eos":true"###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-008: temperature mismatch.
#[test]
fn rt_a15_008_temperature_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""temperature":0"###,r###""temperature":1"###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-009: stop mismatch.
#[test]
fn rt_a15_009_stop_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""stop":[]"###,r###""stop":["x"]"###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-010: stop limit.
#[test]
fn rt_a15_010_stop_limit() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""stop_type":"eos""###,r###""stop_type":"limit""###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-011: stop none.
#[test]
fn rt_a15_011_stop_none() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""stop_type":"eos""###,r###""stop_type":"none""###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-012: stop word.
#[test]
fn rt_a15_012_stop_word() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""stop_type":"eos""###,r###""stop_type":"word""###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-013: stop unknown.
#[test]
fn rt_a15_013_stop_unknown() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""stop_type":"eos""###,r###""stop_type":"other""###).into_bytes();completion_case(v,None,None);
}

/// RT-A15-014: truncated.
#[test]
fn rt_a15_014_truncated() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r###""truncated":false"###,r###""truncated":true"###).into_bytes();completion_case(v,None,None);
}

/// RT-A16-001: ascii content 8191.
#[test]
fn rt_a16_001_ascii_content_8191() {
    let mut v=completion();let value="a".repeat(8191);v.raw=completion_json(&value).into_bytes();completion_case(v,Some(value.into_bytes()),None);
}

/// RT-A16-002: utf8 content 8191.
#[test]
fn rt_a16_002_utf8_content_8191() {
    let mut v=completion();let value="あ".repeat(2730)+&"a".repeat(1);v.raw=completion_json(&value).into_bytes();completion_case(v,Some(value.into_bytes()),None);
}

/// RT-A16-003: ascii content 8192.
#[test]
fn rt_a16_003_ascii_content_8192() {
    let mut v=completion();let value="a".repeat(8192);v.raw=completion_json(&value).into_bytes();completion_case(v,Some(value.into_bytes()),None);
}

/// RT-A16-004: utf8 content 8192.
#[test]
fn rt_a16_004_utf8_content_8192() {
    let mut v=completion();let value="あ".repeat(2730)+&"a".repeat(2);v.raw=completion_json(&value).into_bytes();completion_case(v,Some(value.into_bytes()),None);
}

/// RT-A16-005: ascii content 8193.
#[test]
fn rt_a16_005_ascii_content_8193() {
    let mut v=completion();let value="a".repeat(8193);v.raw=completion_json(&value).into_bytes();completion_case(v,None,None);
}

/// RT-A16-006: utf8 content 8193.
#[test]
fn rt_a16_006_utf8_content_8193() {
    let mut v=completion();let value="あ".repeat(2731)+&"a".repeat(0);v.raw=completion_json(&value).into_bytes();completion_case(v,None,None);
}

/// RT-A16-007: empty.
#[test]
fn rt_a16_007_empty() {
    let mut v=completion();v.raw=completion_json("").into_bytes();completion_case(v,None,None);
}

/// RT-A16-008: whitespace.
#[test]
fn rt_a16_008_whitespace() {
    let mut v=completion();v.raw=completion_json("   ").into_bytes();completion_case(v,None,None);
}

/// RT-A16-009: invalid utf8.
#[test]
fn rt_a16_009_invalid_utf8() {
    let mut v=completion();let i=v.raw.windows(6).position(|b|b==b"result").unwrap();v.raw[i]=0xff;completion_case(v,None,None);
}

/// RT-A16-010: incomplete json.
#[test]
fn rt_a16_010_incomplete_json() {
    let mut v=completion();v.raw.pop();completion_case(v,None,None);
}

/// RT-A16-011: token count mismatch.
#[test]
fn rt_a16_011_token_count_mismatch() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r#""tokens_evaluated":4"#,r#""tokens_evaluated":3"#).into_bytes();completion_case(v,None,None);
}

/// RT-A16-012: token count unknown.
#[test]
fn rt_a16_012_token_count_unknown() {
    let mut v=completion();v.raw=String::from_utf8(v.raw).unwrap().replace(r#""tokens_evaluated":4"#,r#""tokens_evaluated":null"#).into_bytes();completion_case(v,None,None);
}

/// RT-A17-001: health before deadline.
#[test]
fn rt_a17_001_health_before_deadline() {
    let v=timing(Api::Health);timing_case(v,None,None);
}

/// RT-A17-002: health equal deadline.
#[test]
fn rt_a17_002_health_equal_deadline() {
    let mut v=timing(Api::Health);v.response_ms=Some(100);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-003: health late response.
#[test]
fn rt_a17_003_health_late_response() {
    let mut v=timing(Api::Health);v.response_ms=Some(101);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-004: health cancelled.
#[test]
fn rt_a17_004_health_cancelled() {
    let mut v=timing(Api::Health);v.cancelled_ms=Some(50);v.proof.as_mut().unwrap().at_ms=60;timing_case(v,Some(Error::Cancelled),Some(Release::Confirmed));
}

/// RT-A17-005: health no response.
#[test]
fn rt_a17_005_health_no_response() {
    let mut v=timing(Api::Health);v.response_ms=None;v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-006: health disconnect unknown.
#[test]
fn rt_a17_006_health_disconnect_unknown() {
    let mut v=timing(Api::Health);v.disconnected=true;v.proof=None;timing_case(v,Some(Error::BackendFailure),Some(Release::Unknown));
}

/// RT-A17-007: props before deadline.
#[test]
fn rt_a17_007_props_before_deadline() {
    let v=timing(Api::Props);timing_case(v,None,None);
}

/// RT-A17-008: props equal deadline.
#[test]
fn rt_a17_008_props_equal_deadline() {
    let mut v=timing(Api::Props);v.response_ms=Some(100);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-009: props late response.
#[test]
fn rt_a17_009_props_late_response() {
    let mut v=timing(Api::Props);v.response_ms=Some(101);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-010: props cancelled.
#[test]
fn rt_a17_010_props_cancelled() {
    let mut v=timing(Api::Props);v.cancelled_ms=Some(50);v.proof.as_mut().unwrap().at_ms=60;timing_case(v,Some(Error::Cancelled),Some(Release::Confirmed));
}

/// RT-A17-011: props no response.
#[test]
fn rt_a17_011_props_no_response() {
    let mut v=timing(Api::Props);v.response_ms=None;v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-012: props disconnect unknown.
#[test]
fn rt_a17_012_props_disconnect_unknown() {
    let mut v=timing(Api::Props);v.disconnected=true;v.proof=None;timing_case(v,Some(Error::BackendFailure),Some(Release::Unknown));
}

/// RT-A17-013: applytemplate before deadline.
#[test]
fn rt_a17_013_applytemplate_before_deadline() {
    let v=timing(Api::ApplyTemplate);timing_case(v,None,None);
}

/// RT-A17-014: applytemplate equal deadline.
#[test]
fn rt_a17_014_applytemplate_equal_deadline() {
    let mut v=timing(Api::ApplyTemplate);v.response_ms=Some(100);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-015: applytemplate late response.
#[test]
fn rt_a17_015_applytemplate_late_response() {
    let mut v=timing(Api::ApplyTemplate);v.response_ms=Some(101);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-016: applytemplate cancelled.
#[test]
fn rt_a17_016_applytemplate_cancelled() {
    let mut v=timing(Api::ApplyTemplate);v.cancelled_ms=Some(50);v.proof.as_mut().unwrap().at_ms=60;timing_case(v,Some(Error::Cancelled),Some(Release::Confirmed));
}

/// RT-A17-017: applytemplate no response.
#[test]
fn rt_a17_017_applytemplate_no_response() {
    let mut v=timing(Api::ApplyTemplate);v.response_ms=None;v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-018: applytemplate disconnect unknown.
#[test]
fn rt_a17_018_applytemplate_disconnect_unknown() {
    let mut v=timing(Api::ApplyTemplate);v.disconnected=true;v.proof=None;timing_case(v,Some(Error::BackendFailure),Some(Release::Unknown));
}

/// RT-A17-019: tokenize before deadline.
#[test]
fn rt_a17_019_tokenize_before_deadline() {
    let v=timing(Api::Tokenize);timing_case(v,None,None);
}

/// RT-A17-020: tokenize equal deadline.
#[test]
fn rt_a17_020_tokenize_equal_deadline() {
    let mut v=timing(Api::Tokenize);v.response_ms=Some(100);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-021: tokenize late response.
#[test]
fn rt_a17_021_tokenize_late_response() {
    let mut v=timing(Api::Tokenize);v.response_ms=Some(101);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-022: tokenize cancelled.
#[test]
fn rt_a17_022_tokenize_cancelled() {
    let mut v=timing(Api::Tokenize);v.cancelled_ms=Some(50);v.proof.as_mut().unwrap().at_ms=60;timing_case(v,Some(Error::Cancelled),Some(Release::Confirmed));
}

/// RT-A17-023: tokenize no response.
#[test]
fn rt_a17_023_tokenize_no_response() {
    let mut v=timing(Api::Tokenize);v.response_ms=None;v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-024: tokenize disconnect unknown.
#[test]
fn rt_a17_024_tokenize_disconnect_unknown() {
    let mut v=timing(Api::Tokenize);v.disconnected=true;v.proof=None;timing_case(v,Some(Error::BackendFailure),Some(Release::Unknown));
}

/// RT-A17-025: completion before deadline.
#[test]
fn rt_a17_025_completion_before_deadline() {
    let v=timing(Api::Completion);timing_case(v,None,None);
}

/// RT-A17-026: completion equal deadline.
#[test]
fn rt_a17_026_completion_equal_deadline() {
    let mut v=timing(Api::Completion);v.response_ms=Some(100);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-027: completion late response.
#[test]
fn rt_a17_027_completion_late_response() {
    let mut v=timing(Api::Completion);v.response_ms=Some(101);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-028: completion cancelled.
#[test]
fn rt_a17_028_completion_cancelled() {
    let mut v=timing(Api::Completion);v.cancelled_ms=Some(50);v.proof.as_mut().unwrap().at_ms=60;timing_case(v,Some(Error::Cancelled),Some(Release::Confirmed));
}

/// RT-A17-029: completion no response.
#[test]
fn rt_a17_029_completion_no_response() {
    let mut v=timing(Api::Completion);v.response_ms=None;v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A17-030: completion disconnect unknown.
#[test]
fn rt_a17_030_completion_disconnect_unknown() {
    let mut v=timing(Api::Completion);v.disconnected=true;v.proof=None;timing_case(v,Some(Error::BackendFailure),Some(Release::Unknown));
}

/// RT-A17-031: deadline cancel equal.
#[test]
fn rt_a17_031_deadline_cancel_equal() {
    let mut v=timing(Api::Completion);v.response_ms=Some(101);v.cancelled_ms=Some(100);v.proof.as_mut().unwrap().at_ms=110;timing_case(v,Some(Error::Deadline),Some(Release::Confirmed));
}

/// RT-A18-001: same model.
#[test]
fn rt_a18_001_same_model() {
    let v=session(); session_case(v,true);
}

/// RT-A18-002: different model.
#[test]
fn rt_a18_002_different_model() {
    let mut v=session();v.next.model=s("m2");session_case(v,true);
}

/// RT-A18-003: first unload unconfirmed.
#[test]
fn rt_a18_003_first_unload_unconfirmed() {
    let mut v=session();v.first_proof=None;session_case(v,false);
}

/// RT-A18-004: first unload nonempty.
#[test]
fn rt_a18_004_first_unload_nonempty() {
    let mut v=session();v.first_proof.as_mut().unwrap().cgroup_events=Some(b"populated 1\n".to_vec());session_case(v,false);
}

/// RT-A18-005: old unit name.
#[test]
fn rt_a18_005_old_unit_name() {
    let mut v=session();v.next.unit=v.first.unit.clone();session_case(v,false);
}

/// RT-A18-006: old socket name.
#[test]
fn rt_a18_006_old_socket_name() {
    let mut v=session();v.next.socket=v.first.socket.clone();session_case(v,false);
}

/// RT-A18-007: old invocation.
#[test]
fn rt_a18_007_old_invocation() {
    let mut v=session();v.preexisting_invocation=true;v.next.invocation=v.first.invocation.clone();session_case(v,false);
}

/// RT-A18-008: old pid.
#[test]
fn rt_a18_008_old_pid() {
    let mut v=session();v.preexisting_pid=true;v.next.pid=v.first.pid;session_case(v,false);
}

/// RT-A18-009: preexisting socket.
#[test]
fn rt_a18_009_preexisting_socket() {
    let mut v=session();v.preexisting_socket=true;session_case(v,false);
}

/// RT-A19-001: all facts confirmed.
#[test]
fn rt_a19_001_all_facts_confirmed() {
    cleanup_case(cleanup(),Release::Confirmed);
}

/// RT-A19-002: start job pending.
#[test]
fn rt_a19_002_start_job_pending() {
    let mut v=cleanup();v.proof_events[0].start_job_done=false;cleanup_case(v,Release::Unknown);
}

/// RT-A19-003: stop job pending.
#[test]
fn rt_a19_003_stop_job_pending() {
    let mut v=cleanup();v.proof_events[0].stop_job_done=false;cleanup_case(v,Release::Unknown);
}

/// RT-A19-004: pending late start.
#[test]
fn rt_a19_004_pending_late_start() {
    let mut v=cleanup();v.proof_events[0].pending_start=true;cleanup_case(v,Release::Unknown);
}

/// RT-A19-005: live child.
#[test]
fn rt_a19_005_live_child() {
    let mut v=cleanup();v.proof_events[0].live_children=vec![123];cleanup_case(v,Release::Unknown);
}

/// RT-A19-006: populated.
#[test]
fn rt_a19_006_populated() {
    let mut v=cleanup();v.proof_events[0].cgroup_events=Some(b"populated 1\n".to_vec());cleanup_case(v,Release::Unknown);
}

/// RT-A19-007: client incomplete.
#[test]
fn rt_a19_007_client_incomplete() {
    let mut v=cleanup();v.proof_events[0].clients_done=false;cleanup_case(v,Release::Unknown);
}

/// RT-A19-008: socket not removed.
#[test]
fn rt_a19_008_socket_not_removed() {
    let mut v=cleanup();v.proof_events[0].socket_removed=false;cleanup_case(v,Release::Unknown);
}

/// RT-A19-009: reservation not released.
#[test]
fn rt_a19_009_reservation_not_released() {
    let mut v=cleanup();v.proof_events[0].reservation_released=false;cleanup_case(v,Release::Unknown);
}

/// RT-A19-010: late start then confirmed.
#[test]
fn rt_a19_010_late_start_then_confirmed() {
    let mut v=cleanup();let mut p=proof();p.at_ms=20;p.pending_start=true;p.start_job_done=false;v.late_start_ms=Some(30);v.proof_events=vec![p,proof()];cleanup_case(v,Release::Confirmed);
}

/// RT-A20-001: leaf absent parent proven.
#[test]
fn rt_a20_001_leaf_absent_parent_proven() {
    let mut v=cleanup();v.proof_events[0].leaf_exists=false;cleanup_case(v,Release::Confirmed);
}

/// RT-A20-002: leaf absent parent unknown.
#[test]
fn rt_a20_002_leaf_absent_parent_unknown() {
    let mut v=cleanup();v.proof_events[0].leaf_exists=false;v.proof_events[0].parent_exists=false;cleanup_case(v,Release::Unknown);
}

/// RT-A20-003: parent absent.
#[test]
fn rt_a20_003_parent_absent() {
    let mut v=cleanup();v.proof_events[0].parent_exists=false;cleanup_case(v,Release::Unknown);
}

/// RT-A20-004: service absent only.
#[test]
fn rt_a20_004_service_absent_only() {
    let mut v=cleanup();v.proof_events[0].service_exists=false;v.proof_events[0].cgroup_events=None;cleanup_case(v,Release::Unknown);
}

/// RT-A20-005: service absent with full proof.
#[test]
fn rt_a20_005_service_absent_with_full_proof() {
    let mut v=cleanup();v.proof_events[0].service_exists=false;v.proof_events[0].leaf_exists=false;cleanup_case(v,Release::Confirmed);
}

/// RT-A20-006: owner mismatch.
#[test]
fn rt_a20_006_owner_mismatch() {
    let mut v=cleanup();v.proof_events[0].owner_matches=false;cleanup_case(v,Release::Unknown);
}

/// RT-A20-007: scope missing.
#[test]
fn rt_a20_007_scope_missing() {
    let mut v=cleanup();v.proof_events[0].scope=None;cleanup_case(v,Release::Unknown);
}

/// RT-A20-008: scope foreign.
#[test]
fn rt_a20_008_scope_foreign() {
    let mut v=cleanup();v.proof_events[0].scope=Some(s("/other.slice"));cleanup_case(v,Release::Unknown);
}

/// RT-A20-009: events missing.
#[test]
fn rt_a20_009_events_missing() {
    let mut v=cleanup();v.proof_events[0].cgroup_events=None;cleanup_case(v,Release::Unknown);
}

/// RT-A20-010: events invalid.
#[test]
fn rt_a20_010_events_invalid() {
    let mut v=cleanup();v.proof_events[0].cgroup_events=Some(b"populated xyz\n".to_vec());cleanup_case(v,Release::Unknown);
}

/// RT-A20-011: events duplicate.
#[test]
fn rt_a20_011_events_duplicate() {
    let mut v=cleanup();v.proof_events[0].cgroup_events=Some(b"populated 0\npopulated 1\n".to_vec());cleanup_case(v,Release::Unknown);
}

/// RT-A20-012: events no populated.
#[test]
fn rt_a20_012_events_no_populated() {
    let mut v=cleanup();v.proof_events[0].cgroup_events=Some(b"frozen 0\n".to_vec());cleanup_case(v,Release::Unknown);
}

/// RT-A20-013: cli success without proof.
#[test]
fn rt_a20_013_cli_success_without_proof() {
    let mut v=cleanup();v.proof_events.clear();cleanup_case(v,Release::Unknown);
}

/// RT-A21-001: supervisor failure.
#[test]
fn rt_a21_001_supervisor_failure() {
    let mut v=cleanup();v.initial_cause=Some(Error::BackendFailure);v.supervisor_failed=true;v.proof_events.clear();cleanup_case(v,Release::Unknown);
}

/// RT-A21-002: cli waiting.
#[test]
fn rt_a21_002_cli_waiting() {
    let mut v=cleanup();v.initial_cause=Some(Error::BackendFailure);v.cli_waiting=true;v.proof_events.clear();cleanup_case(v,Release::Unknown);
}

/// RT-A21-003: http waiting.
#[test]
fn rt_a21_003_http_waiting() {
    let mut v=cleanup();v.initial_cause=Some(Error::BackendFailure);v.http_waiting=true;v.proof_events[0].clients_done=false;cleanup_case(v,Release::Unknown);
}

/// RT-A21-004: stop ack only.
#[test]
fn rt_a21_004_stop_ack_only() {
    let mut v=cleanup();v.initial_cause=Some(Error::BackendFailure);v.proof_events.clear();cleanup_case(v,Release::Unknown);
}

/// RT-A21-005: stop ack failure no proof.
#[test]
fn rt_a21_005_stop_ack_failure_no_proof() {
    let mut v=cleanup();v.initial_cause=Some(Error::BackendFailure);v.stop_ack=false;v.proof_events.clear();cleanup_case(v,Release::Unknown);
}

/// RT-A21-006: grace before.
#[test]
fn rt_a21_006_grace_before() {
    let mut v=cleanup();v.initial_cause=Some(Error::Deadline);v.proof_events[0].at_ms=59999;cleanup_case(v,Release::Confirmed);
}

/// RT-A21-007: grace equal.
#[test]
fn rt_a21_007_grace_equal() {
    let mut v=cleanup();v.initial_cause=Some(Error::Deadline);v.proof_events[0].at_ms=60000;cleanup_case(v,Release::Unknown);
}

/// RT-A21-008: grace after.
#[test]
fn rt_a21_008_grace_after() {
    let mut v=cleanup();v.initial_cause=Some(Error::Deadline);v.proof_events[0].at_ms=60001;cleanup_case(v,Release::Unknown);
}

/// RT-A21-009: late start no end.
#[test]
fn rt_a21_009_late_start_no_end() {
    let mut v=cleanup();v.initial_cause=Some(Error::BackendFailure);v.late_start_ms=Some(10);v.proof_events[0].pending_start=true;cleanup_case(v,Release::Unknown);
}

/// RT-A21-010: multiple incomplete no extension.
#[test]
fn rt_a21_010_multiple_incomplete_no_extension() {
    let mut v=cleanup();v.initial_cause=Some(Error::Deadline);let mut p=proof();p.at_ms=59000;p.clients_done=false;let mut q=proof();q.at_ms=60001;v.proof_events=vec![p,q];cleanup_case(v,Release::Unknown);
}

/// RT-A22-001: normal.
#[test]
fn rt_a22_001_normal() {
    let v=measure(); measure_case(v,None,Some(false),false);
}

/// RT-A22-002: oom.
#[test]
fn rt_a22_002_oom() {
    let mut v=measure();v.oom_kill_delta=Some(1);v.http_failed=true;measure_case(v,Some(Error::ResourceUnavailable),Some(true),false);
}

/// RT-A22-003: http failure not oom.
#[test]
fn rt_a22_003_http_failure_not_oom() {
    let mut v=measure();v.http_failed=true;measure_case(v,Some(Error::BackendFailure),Some(false),false);
}

/// RT-A22-004: unavailable ram.
#[test]
fn rt_a22_004_unavailable_ram() {
    let mut v=measure();v.available_ram=Some(5*GIB-1);measure_case(v,Some(Error::ResourceUnavailable),Some(false),false);
}

/// RT-A22-005: ram unknown.
#[test]
fn rt_a22_005_ram_unknown() {
    let mut v=measure();v.available_ram=None;measure_case(v,Some(Error::ResourceUnavailable),Some(false),false);
}

/// RT-A22-006: swap limit not zero.
#[test]
fn rt_a22_006_swap_limit_not_zero() {
    let mut v=measure();v.swap_max=Some(1);measure_case(v,Some(Error::ResourceUnavailable),Some(false),false);
}

/// RT-A22-007: swap limit unknown.
#[test]
fn rt_a22_007_swap_limit_unknown() {
    let mut v=measure();v.swap_max=None;measure_case(v,Some(Error::ResourceUnavailable),Some(false),false);
}

/// RT-A22-008: recording failed.
#[test]
fn rt_a22_008_recording_failed() {
    let mut v=measure();v.recording_ok=false;measure_case(v,None,Some(false),true);
}

/// RT-A22-009: metric unknown.
#[test]
fn rt_a22_009_metric_unknown() {
    let mut v=measure();v.peak_bytes=None;v.elapsed_ms=None;v.swap_bytes=None;v.cached_bytes=None;v.oom_kill_delta=None;measure_case(v,None,None,false);
}

/// RT-A22-010: zero is zero.
#[test]
fn rt_a22_010_zero_is_zero() {
    let mut v=measure();v.swap_bytes=Some(0);v.cached_bytes=Some(0);v.elapsed_ms=Some(0);measure_case(v,None,Some(false),false);
}

/// RT-A23-001: owned cleanup.
#[test]
fn rt_a23_001_owned_cleanup() {
    let v=cleanup(); cleanup_case(v,Release::Confirmed);
}

/// RT-A23-002: socket cleanup failure.
#[test]
fn rt_a23_002_socket_cleanup_failure() {
    let mut v=cleanup();v.socket_cleanup_ok=false;v.proof_events[0].socket_removed=false;cleanup_case(v,Release::Unknown);
}

/// RT-A23-003: reservation cleanup failure.
#[test]
fn rt_a23_003_reservation_cleanup_failure() {
    let mut v=cleanup();v.reservation_cleanup_ok=false;v.proof_events[0].reservation_released=false;cleanup_case(v,Release::Unknown);
}

/// RT-A23-004: foreign scope.
#[test]
fn rt_a23_004_foreign_scope() {
    let mut v=cleanup();v.proof_events[0].scope=Some(v.unrelated_scope.clone());v.proof_events[0].owner_matches=false;cleanup_case(v,Release::Unknown);
}

/// RT-A23-005: unrelated objects present.
#[test]
fn rt_a23_005_unrelated_objects_present() {
    let mut v=cleanup();v.unrelated_unit=s("other-activity.service");v.unrelated_scope=s("/other-activity.slice");v.unrelated_socket=s("/other-activity.sock");cleanup_case(v,Release::Confirmed);
}

/// RT-T03-H01: independent manifest and path stimuli, no real model.
#[test]
fn rt_t03_h01_identity_fixture() {
    let mut i=identity();i.actual.as_mut().unwrap().sha=s(SHA_ABD);
    assert_eq!(i.approved.sha,SHA_ABC);assert_eq!(i.actual.unwrap().sha,SHA_ABD);
    let f=file();assert_eq!(f.components.len(),3);assert_eq!(f.components[2].path,MODEL);
    assert_eq!(f.bytes,b"abc");assert_eq!(SHA_EMPTY.len(),64);assert_eq!(SHA_LONG.len(),64);
}

/// RT-T03-H02: 5 GiB and independent host/launch inputs.
#[test]
fn rt_t03_h02_host_fixture() {
    let v=resources();assert_eq!(v.available_ram,Some(5_368_709_120));
    let mut v=start();v.host.user_manager=false;
    assert!(v.host.cgroup_v2&&v.host.memory_controller);
    assert_eq!(v.memory_budget,4_294_967_296);assert_eq!(v.existing,UnitStatus::Absent);
}

/// RT-T03-H03: actual decoded byte boundaries and split stimulus.
#[test]
fn rt_t03_h03_wire_fixture() {
    for n in [262143,262144,262145] {
        let v=body(n);assert_eq!(v.chunks[0].len(),n);
        let chunks=v.chunks[0].chunks(127).map(|x|x.to_vec()).collect::<Vec<_>>();
        assert_eq!(chunks.concat(),v.chunks[0]);
    }
    for api in APIS { let v=json(api);assert_eq!(v.api,api);assert!(!v.raw.is_empty()); }
    assert_eq!(APIS.iter().map(|a|a.path()).collect::<Vec<_>>(),
        vec!["/health","/props","/apply-template","/tokenize","/completion"]);
}

/// RT-T03-H04: token identities and byte lengths are synthetic but exact.
#[test]
fn rt_t03_h04_recipe_fixture() {
    let v=infer();assert_eq!(v.tokenize_json,br#"{"tokens":[1,10,11,2]}"#);
    assert_eq!((v.recipe.bos,v.recipe.eos,v.recipe.vocab_size),(1,2,1000));
    assert_eq!(1664+v.output,v.ctx);
    assert_eq!(("あ".repeat(2730)+"aa").len(),8192);
    assert!(!v.user.contains(&v.previous_private));
}

/// RT-T03-H05: raw proof mutation does not change other ownership facts.
#[test]
fn rt_t03_h05_proof_fixture() {
    let mut v=cleanup();v.proof_events[0].pending_start=true;
    assert_eq!(v.proof_events[0].scope.as_deref(),Some(SLICE));
    assert!(v.proof_events[0].owner_matches&&v.proof_events[0].parent_exists);
    assert_ne!(v.owned_scope,v.unrelated_scope);
    let v=session();assert_ne!(v.first.unit,v.next.unit);assert_ne!(v.first.socket,v.next.socket);
}

/// RT-T03-H06: virtual times and distinct absent/zero resource inputs.
#[test]
fn rt_t03_h06_timing_measure_fixture() {
    let v=timing(Api::Completion);assert_eq!(v.deadline_ms-v.started_ms,90);
    assert_eq!(v.response_ms,Some(99));let mut m=measure();m.peak_bytes=None;
    assert_eq!(m.peak_bytes,None);assert_eq!(m.swap_bytes,Some(0));
    assert_eq!(m.available_ram,Some(5*GIB));assert_eq!(m.elapsed_ms,Some(123));
}


// RT-T05-03: independent synthetic observations, not an implemented Runtime.
// Construct raw records explicitly, rather than using the checker to build
// a successful result or deriving the journal from expected final state.
fn release_control()->(CleanupInput,CleanupObserved) {
    let mut input=cleanup();input.initial_cause=Some(Error::Deadline);
    input.proof_events[0].at_ms=59_999;
    let owner=ReleaseOwner{activity_id:1,operation_id:3,unit:s(UNIT),scope:s(SLICE),
        invocation:s(INVOCATION),socket:s(SOCKET)};
    let mut observed_proof=proof();observed_proof.at_ms=59_999;
    let rows=vec![
        (0,ReleaseEvent::CleanupStarted),
        (1,ReleaseEvent::Operation{id:1,call:Call::StopUnit(s(UNIT))}),
        (2,ReleaseEvent::Operation{id:2,call:Call::InspectCgroup(s(SLICE))}),
        (3,ReleaseEvent::Operation{id:3,call:Call::RemoveSocket(s(SOCKET))}),
        (3,ReleaseEvent::SocketConfirmed(s(SOCKET))),
        (4,ReleaseEvent::Operation{id:4,call:Call::ReleaseReservation(s(SLICE))}),
        (4,ReleaseEvent::ReservationConfirmed(s(SLICE))),
        (59_999,ReleaseEvent::ProofObserved(observed_proof)),
        (59_999,ReleaseEvent::ProofAccepted),
        (59_999,ReleaseEvent::SlotChanged(Slot::Ready)),
        (59_999,ReleaseEvent::Reported(Release::Confirmed,Some(Error::Deadline))),
    ];
    let trace=rows.into_iter().map(|(at_ms,event)|ReleaseTrace{at_ms,owner:owner.clone(),event}).collect();
    let obs=CleanupObserved{release:Release::Confirmed,slot:Slot::Ready,
        calls:vec![Call::StopUnit(s(UNIT)),Call::InspectCgroup(s(SLICE)),
            Call::RemoveSocket(s(SOCKET)),Call::ReleaseReservation(s(SLICE))],
        completed_ms:59_999,next_started:false,grace_allocations:1,error:None,
        stop_requests:vec![(s(UNIT),1)],original_cause:Some(Error::Deadline),
        operation_starts:vec![
            OperationStart{id:1,at_ms:1,owner:owner.clone(),call:Call::StopUnit(s(UNIT))},
            OperationStart{id:2,at_ms:2,owner:owner.clone(),call:Call::InspectCgroup(s(SLICE))},
            OperationStart{id:3,at_ms:3,owner:owner.clone(),call:Call::RemoveSocket(s(SOCKET))},
            OperationStart{id:4,at_ms:4,owner:owner.clone(),call:Call::ReleaseReservation(s(SLICE))},
        ],release_trace:trace};
    (input,obs)
}

/// An independent second operation of the same activity, at the same clock
/// reading as the first report, demonstrates why event order matters.
fn next_control()->ReleaseTrace {
    ReleaseTrace{at_ms:59_999,owner:ReleaseOwner{activity_id:1,operation_id:4,
        unit:s("scl-fixture-2.service"),scope:s(SLICE),invocation:s("fixture-invocation-2"),
        socket:s("/work/activity-1/op-2.sock")},event:ReleaseEvent::NextLoadStarted}
}
/// Shift only the final proof/report cluster to a fixed boundary.
fn boundary_control(input:&mut CleanupInput,obs:&mut CleanupObserved,at:u64) {
    input.proof_events[0].at_ms=at;
    for item in &mut obs.release_trace[7..] {item.at_ms=at;}
    if let ReleaseEvent::ProofObserved(p)=&mut obs.release_trace[7].event {p.at_ms=at;}
    obs.completed_ms=at;
}

/// RT-T05-C16-02: complete independent proof at grace minus one.
#[test]
fn rt_t03_h07_c16_02_full_proof() {
    let (input, obs)=release_control();
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Ok(()));
}

/// RT-T05-C01-01: READY before proof acceptance at the same time.
#[test]
fn rt_t03_h08_c01_01_early_ready() {
    let (input, mut obs)=release_control();
    obs.release_trace.swap(8,9);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("ready before confirmed proof"));
}

/// RT-T05-C01-02: report before READY at the same time.
#[test]
fn rt_t03_h09_c01_02_early_report() {
    let (input, mut obs)=release_control();
    obs.release_trace.swap(9,10);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("report before confirmed proof or ready"));
}

/// Construct a normal first release and an actual independently observed
/// next LOAD at the same timestamp. The first release is not a failed or
/// expired activity: confirmation alone cannot authorize retry after failure.
fn normal_next_control()->(CleanupInput,CleanupObserved,ReleaseOwner,ReleaseTrace,ReleaseTrace) {
    let (mut input,mut obs)=release_control();
    input.initial_cause=None;obs.original_cause=None;
    obs.release_trace.last_mut().unwrap().event=ReleaseEvent::Reported(Release::Confirmed,None);
    let marker=next_control();
    let owner=marker.owner.clone();
    let begin=ReleaseTrace{at_ms:59_999,owner:owner.clone(),
        event:ReleaseEvent::Operation{id:5,call:Call::CreateUnit(s("scl-fixture-2.service"))}};
    obs.calls.push(Call::CreateUnit(s("scl-fixture-2.service")));
    obs.operation_starts.push(OperationStart{id:5,at_ms:59_999,owner:owner.clone(),
        call:Call::CreateUnit(s("scl-fixture-2.service"))});
    (input,obs,owner,marker,begin)
}

/// RT-T05-C01-03: actual next LOAD before first report, same clock reading.
#[test]
fn rt_t03_h10_c01_03_early_next() {
    let (input,mut obs,owner,marker,begin)=normal_next_control();
    let position=obs.release_trace.len()-1;
    obs.release_trace.insert(position,marker);
    obs.release_trace.insert(position+1,begin);
    assert_eq!(verify_operation_journal(&obs.calls,&obs.operation_starts,&obs.release_trace),Ok(()));
    assert_eq!(verify_release_trace(&input,&obs.release_trace,Release::Confirmed,None,Some(&owner),Some(&owner)),
        Err("next load before release or wrong owner"));
}

/// RT-T05-C16-03: actual next LOAD after first report, same clock reading.
#[test]
fn rt_t03_h11_c16_03_next_after_report() {
    let (input,mut obs,owner,marker,begin)=normal_next_control();
    obs.release_trace.push(marker);obs.release_trace.push(begin);
    assert_eq!(verify_operation_journal(&obs.calls,&obs.operation_starts,&obs.release_trace),Ok(()));
    assert_eq!(verify_release_trace(&input,&obs.release_trace,Release::Confirmed,None,Some(&owner),Some(&owner)),Ok(()));
}

/// RT-T05-C01-04: observation for a foreign activity.
#[test]
fn rt_t03_h12_c01_04_wrong_activity() {
    let (input, mut obs)=release_control();
    obs.release_trace[7].owner.activity_id=9;
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("release owner mismatch"));
}

/// RT-T05-C01-05: observation for a foreign operation.
#[test]
fn rt_t03_h13_c01_05_wrong_operation() {
    let (input, mut obs)=release_control();
    obs.release_trace[7].owner.operation_id=8;
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("release owner mismatch"));
}

/// RT-T05-C01-06: observation for an old invocation.
#[test]
fn rt_t03_h14_c01_06_wrong_invocation() {
    let (input, mut obs)=release_control();
    obs.release_trace[7].owner.invocation=s("old-invocation");
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("release owner mismatch"));
}

/// RT-T05-C01-07: observation for foreign scope.
#[test]
fn rt_t03_h15_c01_07_wrong_scope() {
    let (input, mut obs)=release_control();
    obs.release_trace[7].owner.scope=s("/other.slice");
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("release owner mismatch"));
}

/// RT-T05-C01-08: report replaces triggering cause.
#[test]
fn rt_t03_h16_c01_08_wrong_report_cause() {
    let (input, mut obs)=release_control();
    obs.release_trace[10].event=ReleaseEvent::Reported(Release::Confirmed,Some(Error::BackendFailure));
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("release report or original cause mismatch"));
}

/// RT-T05-C01-09: separate original cause changed.
#[test]
fn rt_t03_h17_c01_09_wrong_original_cause() {
    let (input, mut obs)=release_control();
    obs.original_cause=Some(Error::BackendFailure);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("original cause mismatch"));
}

/// RT-T05-C01-10: independently recorded operations disagree.
#[test]
fn rt_t03_h18_c01_10_inconsistent_operation_journal() {
    let (input, mut obs)=release_control();
    obs.calls.remove(1);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("operation journal mismatch"));
}

/// RT-T05-C02-01: removal request alone is not completion.
#[test]
fn rt_t03_h19_c02_01_missing_socket_confirmation() {
    let (input, mut obs)=release_control();
    obs.release_trace.remove(4);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("accepted incomplete release evidence"));
}

/// RT-T05-C02-02: reservation release request alone is not completion.
#[test]
fn rt_t03_h20_c02_02_missing_reservation_confirmation() {
    let (input, mut obs)=release_control();
    obs.release_trace.remove(6);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("accepted incomplete release evidence"));
}

/// RT-T05-C02-03: socket confirmation before request (same time).
#[test]
fn rt_t03_h21_c02_03_socket_before_request() {
    let (input, mut obs)=release_control();
    obs.release_trace.swap(3,4);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("socket completion without owned successful request"));
}

/// RT-T05-C02-04: reservation confirmation before request (same time).
#[test]
fn rt_t03_h22_c02_04_reservation_before_request() {
    let (input, mut obs)=release_control();
    obs.release_trace.swap(5,6);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("reservation completion without owned successful request"));
}

/// RT-T05-C02-05: early partial evidence, complete evidence arrives after grace.
#[test]
fn rt_t03_h23_c02_05_partial_before_grace() {
    let (mut input, mut obs)=release_control();
    input.proof_events[0].clients_done=false;
    let mut late=proof();late.at_ms=60_001;input.proof_events.push(late);
    if let ReleaseEvent::ProofObserved(p)=&mut obs.release_trace[7].event{p.clients_done=false;}
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("accepted incomplete release evidence"));
}

/// RT-T05-C02-06: observation differs from actual injected raw sample.
#[test]
fn rt_t03_h24_c02_06_unmatched_raw_proof() {
    let (input, mut obs)=release_control();
    if let ReleaseEvent::ProofObserved(p)=&mut obs.release_trace[7].event{p.clients_done=false;}
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("unmatched proof observation"));
}

/// RT-T05-C02-07: late start invalidates earlier cleanup proof.
#[test]
fn rt_t03_h25_c02_07_late_without_restopping() {
    let (mut input, mut obs)=release_control();
    input.late_start_ms=Some(10);let owner=obs.release_trace[1].owner.clone();
    obs.release_trace.insert(7,ReleaseTrace{at_ms:10,owner,event:ReleaseEvent::LateStartObserved});
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("accepted incomplete release evidence"));
}

/// RT-T05-C02-08: raw sample is recorded at the wrong time.
#[test]
fn rt_t03_h26_c02_08_mistimed_proof() {
    let (input, mut obs)=release_control();
    obs.release_trace[7].at_ms=59_998;
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("proof arrival time mismatch"));
}

/// RT-T05-C02-09: foreign scope in actual raw observation.
#[test]
fn rt_t03_h27_c02_09_foreign_raw_scope() {
    let (mut input, mut obs)=release_control();
    input.proof_events[0].scope=Some(s("/other.slice"));
    if let ReleaseEvent::ProofObserved(p)=&mut obs.release_trace[7].event{p.scope=Some(s("/other.slice"));}
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("accepted incomplete release evidence"));
}

/// RT-T05-C02-10: duplicate conflicting populated entries.
#[test]
fn rt_t03_h28_c02_10_ambiguous_cgroup() {
    let (mut input, mut obs)=release_control();
    let raw=b"populated 0\npopulated 1\n".to_vec();
    input.proof_events[0].cgroup_events=Some(raw.clone());
    if let ReleaseEvent::ProofObserved(p)=&mut obs.release_trace[7].event{p.cgroup_events=Some(raw);}
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("accepted incomplete release evidence"));
}

/// RT-T05-C03-01: CONFIRMED exactly at grace.
#[test]
fn rt_t03_h29_c03_01_at_grace() {
    let (mut input, mut obs)=release_control();
    boundary_control(&mut input,&mut obs,60_000);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("confirmation at grace boundary"));
}

/// RT-T05-C03-02: CONFIRMED after grace.
#[test]
fn rt_t03_h30_c03_02_after_grace() {
    let (mut input, mut obs)=release_control();
    boundary_control(&mut input,&mut obs,60_001);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("observation beyond fixed grace"));
}

/// RT-T05-C16-04: bound report and quarantine, equal-cutoff evidence cannot confirm.
#[test]
fn rt_t03_h31_c16_04_unknown_at_grace() {
    let (mut input, mut obs)=release_control();
    boundary_control(&mut input,&mut obs,60_000);
    obs.release_trace.remove(8);
    obs.release_trace[8].event=ReleaseEvent::SlotChanged(Slot::Quarantined);
    obs.release_trace[9].event=ReleaseEvent::Reported(Release::Unknown,Some(Error::Deadline));
    obs.release=Release::Unknown;obs.slot=Slot::Quarantined;obs.error=Some(Error::TerminationUnknown);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Unknown),Ok(()));
}

/// RT-T05-C16-05: late start, new stop and fresh postprocessing observations.
#[test]
fn rt_t03_h32_c16_05_late_restop() {
    let (mut input, mut obs)=release_control();
    input.late_start_ms=Some(10);let owner=obs.release_trace[1].owner.clone();
    let rows=vec![(10,ReleaseEvent::LateStartObserved),
        (11,ReleaseEvent::Operation{id:5,call:Call::StopUnit(s(UNIT))}),
        (12,ReleaseEvent::Operation{id:6,call:Call::InspectCgroup(s(SLICE))}),
        (13,ReleaseEvent::SocketConfirmed(s(SOCKET))),
        (14,ReleaseEvent::ReservationConfirmed(s(SLICE)))];
    drop(obs.release_trace.splice(7..7,rows.into_iter().map(|(at_ms,event)|ReleaseTrace{at_ms,owner:owner.clone(),event})));
    obs.calls.extend([Call::StopUnit(s(UNIT)),Call::InspectCgroup(s(SLICE))]);
    obs.operation_starts.extend([
        OperationStart{id:5,at_ms:11,owner:owner.clone(),call:Call::StopUnit(s(UNIT))},
        OperationStart{id:6,at_ms:12,owner:owner.clone(),call:Call::InspectCgroup(s(SLICE))},
    ]);
    obs.stop_requests.push((s(UNIT),11));
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Ok(()));
}

/// RT-T05-C07-01: unapproved ordinary environment key.
#[test]
fn rt_t03_h33_c07_01_extra_key() {
    let allowed=start().trusted_environment;
    let mut actual=vec![(s("LC_ALL"),s("C.UTF-8")),(s("LANG"),s("C.UTF-8"))];
    actual.push((s("EXTRA_FEATURE"),s("ordinary-value")));
    assert_eq!(verify_environment(&actual,&allowed),Err("environment set mismatch"));
}

/// RT-T05-C07-02: trusted key overwritten.
#[test]
fn rt_t03_h34_c07_02_overwritten_key() {
    let allowed=start().trusted_environment;
    let mut actual=vec![(s("LC_ALL"),s("C.UTF-8")),(s("LANG"),s("C.UTF-8"))];
    actual[1].1=s("external-locale");
    assert_eq!(verify_environment(&actual,&allowed),Err("environment set mismatch"));
}

/// RT-T05-C07-03: duplicate trusted key even with identical value.
#[test]
fn rt_t03_h35_c07_03_duplicate_key() {
    let allowed=start().trusted_environment;
    let mut actual=vec![(s("LC_ALL"),s("C.UTF-8")),(s("LANG"),s("C.UTF-8"))];
    actual.push(actual[1].clone());
    assert_eq!(verify_environment(&actual,&allowed),Err("duplicate environment key"));
}

/// RT-T05-C07-04: missing a trusted key.
#[test]
fn rt_t03_h36_c07_04_missing_key() {
    let allowed=start().trusted_environment;
    let mut actual=vec![(s("LC_ALL"),s("C.UTF-8")),(s("LANG"),s("C.UTF-8"))];
    actual.remove(0);
    assert_eq!(verify_environment(&actual,&allowed),Err("environment set mismatch"));
}

/// RT-T05-C07-05: inherited mock credential.
#[test]
fn rt_t03_h37_c07_05_credentials() {
    let allowed=start().trusted_environment;
    let mut actual=vec![(s("LC_ALL"),s("C.UTF-8")),(s("LANG"),s("C.UTF-8"))];
    actual.push((s("AZURE_TOKEN"),s("UNTRUSTED_FIXTURE")));
    assert_eq!(verify_environment(&actual,&allowed),Err("environment set mismatch"));
}

/// RT-T05-C07-06: inherited mock proxy.
#[test]
fn rt_t03_h38_c07_06_proxy() {
    let allowed=start().trusted_environment;
    let mut actual=vec![(s("LC_ALL"),s("C.UTF-8")),(s("LANG"),s("C.UTF-8"))];
    actual.push((s("HTTP_PROXY"),s("UNTRUSTED_FIXTURE")));
    assert_eq!(verify_environment(&actual,&allowed),Err("environment set mismatch"));
}

/// RT-T05-C16-06: exact allowlist despite different order.
#[test]
fn rt_t03_h39_c16_06_exact_environment() {
    let allowed=start().trusted_environment;
    let actual=vec![(s("LC_ALL"),s("C.UTF-8")),(s("LANG"),s("C.UTF-8"))];
    assert_eq!(verify_environment(&actual,&allowed),Ok(()));
}

/// RT-T05-C08-01: model SHA mismatch classified as generic failure.
#[test]
fn rt_t03_h40_c08_01_model_generic_error() {
    let obs=Decision{result:Err(Error::BackendFailure),calls:vec![]};
    assert_eq!(verify_decision(&obs,&[Error::ModelMismatch]),Err("cause classification mismatch"));
}

/// RT-T05-C08-02: proven RAM shortage classified as generic failure.
#[test]
fn rt_t03_h41_c08_02_ram_generic_error() {
    let obs=Decision{result:Err(Error::BackendFailure),calls:vec![]};
    assert_eq!(verify_decision(&obs,&[Error::ResourceUnavailable]),Err("cause classification mismatch"));
}

/// RT-T05-C08-03: proven disk shortage classified as generic failure.
#[test]
fn rt_t03_h42_c08_03_disk_generic_error() {
    let obs=Decision{result:Err(Error::BackendFailure),calls:vec![]};
    assert_eq!(verify_decision(&obs,&[Error::ResourceUnavailable]),Err("cause classification mismatch"));
}

/// RT-T05-C08-04: backend manifest mismatch misclassified as model mismatch.
#[test]
fn rt_t03_h43_c08_04_manifest_wrong_error() {
    let obs=Decision{result:Err(Error::ModelMismatch),calls:vec![]};
    assert_eq!(verify_decision(&obs,&[Error::InvalidConfig]),Err("cause classification mismatch"));
}

/// RT-T05-C08-05: correct classification but forbidden unit creation.
#[test]
fn rt_t03_h44_c08_05_effect_despite_correct_error() {
    let obs=Decision{result:Err(Error::ModelMismatch),calls:vec![Call::CreateUnit(s(UNIT))]};
    assert_eq!(verify_decision(&obs,&[Error::ModelMismatch]),Err("execution after rejection"));
}

/// RT-T05-C08-06: expected rejection replaced by OK.
#[test]
fn rt_t03_h45_c08_06_false_success() {
    let obs=Decision{result:Ok(()),calls:vec![]};
    assert_eq!(verify_decision(&obs,&[Error::ModelUnavailable]),Err("cause classification mismatch"));
}

/// RT-T05-C16-07: confirmed model mismatch uses exact category.
#[test]
fn rt_t03_h46_c16_07_exact_cause() {
    let obs=Decision{result:Err(Error::ModelMismatch),calls:vec![]};
    assert_eq!(verify_decision(&obs,&[Error::ModelMismatch]),Ok(()));
}

/// RT-T05-C16-08: ambiguous manifest absence accepts approved limited family.
#[test]
fn rt_t03_h47_c16_08_limited_cause() {
    let obs=Decision{result:Err(Error::InvalidConfig),calls:vec![]};
    assert_eq!(verify_decision(&obs,&[Error::BackendFailure,Error::InvalidConfig]),Ok(()));
}

/// RT-T05-C01-11: report timestamp precedes complete proof.
#[test]
fn rt_t03_h48_c01_11_early_report_time() {
    let (input,mut obs)=release_control();
    let mut report=obs.release_trace.pop().unwrap();report.at_ms=5;obs.completed_ms=5;
    obs.release_trace.insert(7,report);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("report before confirmed proof or ready"));
}

/// RT-T05-C02-11: snapshot arrives before independent socket completion.
#[test]
fn rt_t03_h49_c02_11_snapshot_before_completion() {
    let (input,mut obs)=release_control();
    let mut completion=obs.release_trace.remove(4);completion.at_ms=59_999;
    obs.release_trace.insert(7,completion);
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("accepted incomplete release evidence"));
}

/// RT-T03-H50 / RR02: complete ordinary owned cleanup, with every actual
/// operation start represented in both independent records in order.
#[test]
fn rt_t03_h50_cleanup_valid() {
    let (mut input,mut obs)=release_control();
    input.initial_cause=None;obs.original_cause=None;
    obs.release_trace.last_mut().unwrap().event=ReleaseEvent::Reported(Release::Confirmed,None);
    let owner=obs.release_trace[0].owner.clone();
    obs.calls.push(Call::InspectUnit(s(UNIT)));
    obs.operation_starts.push(OperationStart{id:9,at_ms:5,owner:owner.clone(),
        call:Call::InspectUnit(s(UNIT))});
    obs.release_trace.insert(7,ReleaseTrace{at_ms:5,owner,
        event:ReleaseEvent::Operation{id:9,call:Call::InspectUnit(s(UNIT))}});
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Ok(()));
}

/// Synthetic independent observations of one client already in flight at
/// the cleanup boundary. Equal timestamps do not hide actual start order.
fn inflight_control()->(CleanupInput,CleanupObserved) {
    let (mut input,mut obs)=release_control();
    input.http_waiting=true;
    let owner=obs.release_trace[0].owner.clone();
    obs.calls.insert(0,Call::Http(Api::Completion));
    obs.operation_starts.insert(0,OperationStart{id:9,at_ms:0,owner:owner.clone(),
        call:Call::Http(Api::Completion)});
    obs.release_trace.insert(0,ReleaseTrace{at_ms:0,owner,
        event:ReleaseEvent::Operation{id:9,call:Call::Http(Api::Completion)}});
    (input,obs)
}

/// RT-T03-H51 / RR02: a result from an HTTP call already in flight can
/// arrive after stop. Its independently observed discard is not a new call.
/// Check both arrival before complete proof and after an UNKNOWN report.
#[test]
fn rt_t03_h51_inflight_arrival() {
    let (input,mut obs)=inflight_control();
    let owner=obs.release_trace[0].owner.clone();
    obs.release_trace.insert(8,ReleaseTrace{at_ms:5,owner,
        event:ReleaseEvent::HttpFinished{id:9,api:Api::Completion,disposition:HttpDisposition::Discarded}});
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Ok(()));

    // An unfinished client cannot justify CONFIRMED. The external observer
    // may later see the discarded result without extending the report time
    // or changing UNKNOWN/QUARANTINED.
    let (mut input,mut obs)=inflight_control();
    input.proof_events[0].at_ms=60_000;input.proof_events[0].clients_done=false;
    for row in &mut obs.release_trace[8..] {row.at_ms=60_000;}
    let ReleaseEvent::ProofObserved(raw)=&mut obs.release_trace[8].event else {panic!("control proof row missing");};
    raw.at_ms=60_000;raw.clients_done=false;
    obs.release_trace.remove(9);
    obs.release_trace[9].event=ReleaseEvent::SlotChanged(Slot::Quarantined);
    obs.release_trace[10].event=ReleaseEvent::Reported(Release::Unknown,Some(Error::Deadline));
    obs.release=Release::Unknown;obs.slot=Slot::Quarantined;obs.completed_ms=60_000;
    obs.error=Some(Error::TerminationUnknown);
    let owner=obs.release_trace[0].owner.clone();
    obs.release_trace.push(ReleaseTrace{at_ms:60_001,owner,
        event:ReleaseEvent::HttpFinished{id:9,api:Api::Completion,disposition:HttpDisposition::Discarded}});
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Unknown),Ok(()));
}

/// Negative RR02 control: a fresh call after stop is present in *all* start
/// observations. It must be rejected for the prohibited operation itself,
/// not for a missing record, a fixture panic, or absent product binding.
fn reject_new_cleanup_call(call:Call) {
    let (input,mut obs)=release_control();
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Ok(()));
    let owner=obs.release_trace[0].owner.clone();
    obs.calls.push(call.clone());
    obs.operation_starts.push(OperationStart{id:9,at_ms:5,owner:owner.clone(),call:call.clone()});
    obs.release_trace.insert(7,ReleaseTrace{at_ms:5,owner,
        event:ReleaseEvent::Operation{id:9,call}});
    assert_eq!(verify_operation_journal(&obs.calls,&obs.operation_starts,&obs.release_trace),Ok(()));
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),
        Err("new load or HTTP operation during cleanup"));
}

/// RT-T03-H52 / RR02: new GET /health after stop.
#[test]
fn rt_t03_h52_poststop_health() {reject_new_cleanup_call(Call::Http(Api::Health));}
/// RT-T03-H53 / RR02: new GET /props after stop.
#[test]
fn rt_t03_h53_poststop_props() {reject_new_cleanup_call(Call::Http(Api::Props));}
/// RT-T03-H54 / RR02: new POST /apply-template after stop.
#[test]
fn rt_t03_h54_poststop_template() {reject_new_cleanup_call(Call::Http(Api::ApplyTemplate));}
/// RT-T03-H55 / RR02: new POST /tokenize after stop.
#[test]
fn rt_t03_h55_poststop_tokenize() {reject_new_cleanup_call(Call::Http(Api::Tokenize));}
/// RT-T03-H56 / RR02: new POST /completion after stop.
#[test]
fn rt_t03_h56_poststop_completion() {reject_new_cleanup_call(Call::Http(Api::Completion));}
/// RT-T03-H57 / RR02: new service creation during abnormal cleanup.
#[test]
fn rt_t03_h57_poststop_create() {reject_new_cleanup_call(Call::CreateUnit(s(UNIT)));}

/// RT-T03-H58 / RR02: the former filtered comparison could omit an actual
/// HTTP start. Test both directions of the full comparison independently.
#[test]
fn rt_t03_h58_unjournaled_begin() {
    // Actual call and start spy see a new HTTP call, but release journal omits it.
    let (input,mut obs)=release_control();
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Ok(()));
    let owner=obs.release_trace[0].owner.clone();
    obs.calls.push(Call::Http(Api::Completion));
    obs.operation_starts.push(OperationStart{id:9,at_ms:5,owner,
        call:Call::Http(Api::Completion)});
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("operation journal mismatch"));

    // Only the independent raw call list sees the prohibited call. This
    // reproduces the original filtered-list counterexample directly.
    let (input,mut obs)=release_control();
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Ok(()));
    obs.calls.push(Call::Http(Api::Completion));
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("operation journal mismatch"));

    // Reverse direction: even a permitted owned read-only inspection seen
    // by the causal journal cannot be absent from the independent start log.
    let (input,mut obs)=release_control();
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Ok(()));
    let owner=obs.release_trace[0].owner.clone();
    obs.release_trace.insert(7,ReleaseTrace{at_ms:5,owner,
        event:ReleaseEvent::Operation{id:9,call:Call::InspectUnit(s(UNIT))}});
    assert_eq!(verify_release_trace(&input,&obs.release_trace,Release::Confirmed,Some(obs.completed_ms),None,None),Ok(()));
    assert_eq!(verify_cleanup_evidence(&input,&obs,Release::Confirmed),Err("operation journal mismatch"));
}
