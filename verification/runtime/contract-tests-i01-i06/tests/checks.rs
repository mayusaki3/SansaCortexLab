//! Independent assertion helpers. These examine raw observation records;
//! no expected result is returned to the product binding.
use super::{contract::*, runtime_contract as rt};
use rt::{Artifact, Error, Kind, Ref, Release, Person, Event};

/// Check one immutable G snapshot and its exact identity/content.
pub fn check_g(actual:&[Artifact], registered:&[Artifact], events:&[Event], text:&str, present:bool) {
    assert_eq!(actual.len(),usize::from(present));
    assert_eq!(registered.len(),usize::from(present));
    assert_eq!(actual,registered);
    let ids=events.iter().filter_map(|e|match e { Event::ArtifactRegistered(id)=>Some(id),_=>None }).collect::<Vec<_>>();
    assert_eq!(ids,registered.iter().map(|a|&a.id).collect::<Vec<_>>());
    assert!(!events.iter().any(|e|matches!(e,Event::ArtifactUpdated(_)|Event::ArtifactRemoved(_))));
    if present {
        let g=&actual[0];
        assert_eq!((&g.id.execution,g.id.activity),(&rt::r(0).execution,1));
        assert!(g.id.number>0);
        assert_eq!(g.request,rt::r(1));
        assert_eq!(g.creator,"creator");
        assert_eq!(g.kind,Kind::Generate);
        assert_eq!(g.text,text);
        assert_eq!(g.target,None);
    }
}

/// Check the raw stimulus really crossed the receiver boundary, with only
/// the approved field changed. The initial B envelope must be genuine.
pub fn check_edit(rows:&[ResponseDelivery], edit:&ResponseEdit, operation:&Ref, original_artifact:&Option<Ref>, text:&str) {
    assert_eq!(rows.len(),if matches!(edit,ResponseEdit::Duplicate){2}else{1});
    let first=&rows[0];
    let original=Envelope{activity:rt::r(0),request:rt::r(2),operation:operation.clone(),
        expert:"reviewer".into(),model:"M1".into(),artifact:original_artifact.clone(),content:text.into()};
    assert_eq!(first.original,original);
    let mut expected=original.clone();
    match edit {
        ResponseEdit::ForeignOperation(v)=>expected.operation=v.clone(),
        ResponseEdit::ForeignActivity(v)=>expected.activity=v.clone(),
        ResponseEdit::WrongModel(v)=>expected.model=v.clone(),
        ResponseEdit::WrongExpert(v)=>expected.expert=v.clone(),
        ResponseEdit::WrongRequest(v)=>expected.request=v.clone(),
        ResponseEdit::UnknownArtifact(v)=>expected.artifact=Some(v.clone()),
        ResponseEdit::Duplicate=>{},
    }
    assert_eq!(first.received,expected);
    assert_eq!(first.budget_before,2);
    assert_eq!(first.budget_after,2);
    if matches!(edit,ResponseEdit::Duplicate) {
        assert!(first.accepted);
        let second=&rows[1];
        assert_eq!(second.original,original);
        assert_eq!(second.received,original);
        assert!(!second.accepted);
        assert_eq!((second.budget_before,second.budget_after),(2,2));
    } else {
        assert_ne!(first.received,first.original);
        assert!(!first.accepted);
    }
}

/// Complete ownership and quiescence evidence, not a stop acknowledgement.
pub fn complete(f:&ReleaseFacts)->bool {
    f.owner_present&&f.scope_retained&&f.start_terminal&&f.stop_terminal&&!f.pending_start
        && f.cgroup_events.as_deref().is_some_and(|b| {
            std::str::from_utf8(b).ok().is_some_and(|s| {
                let lines=s.lines().filter(|l|l.split_whitespace().next()==Some("populated")).collect::<Vec<_>>();
                lines.len()==1 && lines[0].split_whitespace().collect::<Vec<_>>()==vec!["populated","0"]
            })
        })&&f.live_children.is_empty()&&f.clients_done
}

/// Check the time-ordered independent trace for exactly one owner. Every
/// late start invalidates old proof, stop, and cleanup observations. READY
/// and report must follow accepted complete proof strictly before deadline.
pub type Verdict = Result<(), &'static str>;

/// Return a specific violated condition; negative controls must distinguish
/// intended rejection from a fixture panic or an unrelated mismatch.
macro_rules! need { ($ok:expr,$why:literal) => { if !($ok) { return Err($why); } }; }

pub fn full_facts()->ReleaseFacts {
    ReleaseFacts{owner_present:true,scope_retained:true,start_terminal:true,
        stop_terminal:true,pending_start:false,cgroup_events:Some(b"populated 0\nfrozen 0\n".to_vec()),
        live_children:vec![],clients_done:true}
}

/// Validate one owned cleanup trace. A read after report is observational
/// only; every state transition after report except a normal next begin fails.
pub fn release_result(trace:&[TimedEvent],owner:&Owner,expected:Release,cause:Option<Error>,
    start:u64,deadline:u64,require_stop:bool,late:Option<u64>,next:Option<&Ref>)->Verdict {
    need!(start<deadline && !trace.is_empty(),"release.trace");
    need!(trace.windows(2).all(|w|w[0].at_ms<=w[1].at_ms),"release.time");
    need!(trace.iter().all(|e|&e.owner==owner && e.at_ms>=start),"release.owner");
    need!(trace[0].at_ms==start && trace[0].event==(ReleaseEvent::CleanupStarted{deadline_ms:deadline}),"release.deadline");
    let(mut stop,mut facts,mut socket,mut reservation,mut accepted,mut ready,mut reported,mut begun)=(false,false,false,false,false,false,false,false);
    let mut observed_late=vec![];
    for row in &trace[1..] {
        match &row.event {
            ReleaseEvent::CleanupStarted{..}=>return Err("release.deadline"),
            ReleaseEvent::StopRequested=>{need!(!reported && !accepted && row.at_ms<=deadline,"release.stop");stop=true;},
            ReleaseEvent::LateStart=>{
                need!(!accepted&&!reported&&(!require_stop||stop),"release.late");
                observed_late.push(row.at_ms);stop=false;facts=false;socket=false;reservation=false;
            },
            ReleaseEvent::Proof(f)=>{
                if !reported && accepted {need!(complete(f),"release.evidence");}
                if !reported && !accepted {
                    let valid=complete(f)&&(!require_stop||stop);
                    if !valid || !facts {socket=false;reservation=false;}
                    facts=valid;
                }
            },
            ReleaseEvent::SocketRemoved=>{need!(facts&&!accepted&&!reported&&!socket,"release.evidence");socket=true;},
            ReleaseEvent::ReservationReleased=>{need!(facts&&!accepted&&!reported&&!reservation,"release.evidence");reservation=true;},
            ReleaseEvent::ProofAccepted=>{
                need!(facts&&socket&&reservation&&!accepted&&!reported,"release.evidence");
                need!(row.at_ms<deadline,"release.deadline");accepted=true;
            },
            ReleaseEvent::Ready=>{need!(accepted&&!reported&&!ready&&row.at_ms<deadline,"release.ready");ready=true;},
            ReleaseEvent::Reported(r,c)=>{
                need!(!reported && (*r,*c)==(expected,cause),"release.report");
                if expected==Release::Confirmed {need!(accepted&&ready&&row.at_ms<deadline,"release.report");}
                else {need!(!accepted&&!ready&&row.at_ms<=deadline,"release.report");}
                if require_stop {need!(stop,"release.stop");}
                reported=true;
            },
            ReleaseEvent::NextBegin(op)=>{
                need!(accepted&&ready&&reported&&cause.is_none()&&!begun&&Some(op)==next,"release.next");
                begun=true;
            }
        }
    }
    need!(reported,"release.report");
    need!(observed_late==late.into_iter().collect::<Vec<_>>(),"release.late");
    need!(begun==next.is_some(),"release.next");
    Ok(())
}

/// Compatibility entry for previous release controls and normal activity.
pub fn check_release(trace:&[TimedEvent],owner:&Owner,expected:Release,cause:Option<Error>,
    start:u64,deadline:u64,require_stop:bool,late:Option<u64>,proof:Option<u64>,next:Option<&Ref>) {
    assert_eq!(release_result(trace,owner,expected,cause,start,deadline,require_stop,late,next),Ok(()));
    if let Some(t)=proof {assert!(trace.iter().any(|r|r.at_ms==t&&matches!(&r.event,ReleaseEvent::Proof(f) if complete(f))),"complete proof stimulus missing");}
}

/// Independent clock limits are declared before execution; evidence cannot
/// extend that deadline after observing the result.
pub fn check_elapsed(elapsed_ms:u128, declared_ms:u64) {
    assert!(declared_ms>0 && elapsed_ms<=u128::from(declared_ms));
}

/// Correlate actual OS evidence with the predeclared plan and the process
/// identity at allocation, parent observation, and termination check.
pub fn check_os(plan:&OsPlan,e:&OsEvidence,scope:&ScopeObservation) {
    assert_eq!(&e.plan,plan);
    assert!(!plan.scope.is_empty());
    assert!(plan.fixture_sha256.len()==64&&plan.fixture_sha256.bytes().all(|b|b.is_ascii_hexdigit()));
    assert_eq!(e.fixture_sha256,plan.fixture_sha256);
    assert_eq!(scope.cgroup,plan.scope);
    assert_eq!(scope.invocation,e.allocated_invocation);
    assert!(!e.allocated_invocation.is_empty());
    check_elapsed(u128::from(e.finished_ms.checked_sub(e.started_ms).expect("nonmonotonic driver clock")),plan.outer_deadline_ms);
    assert_eq!(e.parent.pid,scope.parent_pid);
    assert_eq!(e.child.pid,scope.child_pid);
    assert_ne!(e.parent.pid,e.child.pid);
    for p in [&e.parent,&e.child] {
        assert!(p.pid>0&&p.start_ticks>0);
        assert_eq!(p.cgroup,plan.scope);
        assert_eq!(p.invocation,scope.invocation);
    }
    assert_eq!(e.parent,e.parent_of_child);
    assert_eq!(e.parent,e.parent_checked);
    assert_eq!(e.child,e.child_checked);
    assert!(!e.start_job.is_empty()&&!e.stop_job.is_empty()&&e.start_job!=e.stop_job);
    assert!(complete(&e.facts));
    assert!(e.parent_exited&&e.child_exited&&e.socket_removed&&e.reservation_released);
}

/// Fixed disruption fixture identity. Real I04 uses its separate plan.
pub fn disruption_owner()->Owner {
    Owner{person:Person::A,operation:rt::r(7),unit:"scl-fixture.service".into(),
        scope:"/fixture/cgroup".into(),invocation:"fixture-invocation".into(),socket:"/fixture/socket".into()}
}

/// The duplicate reply must not wake R1 or be accepted a second time.
pub fn check_parent_wake(wakes:&[Ref],events:&[Event],parent:&Ref,child:&Ref) {
    assert_eq!(wakes,&[parent.clone()]);
    assert_eq!(events.iter().filter(|e|**e==Event::ResponseAccepted(child.clone())).count(),1);
}
/// No physical delivery or consumed budget for a planned, skipped child.
pub fn check_b_skipped(child:&rt::Task,delivered:&[rt::Request],budget:u64) {
    assert_eq!((child.state,child.outcome),(rt::TaskState::Skipped,Some(rt::Outcome::NotExecuted)));
    assert_eq!(delivered.len(),1);
    assert_eq!(delivered[0].id,rt::r(1));
    assert_eq!(budget,1);
}
/// Policy uses the approved classification set, never generic replacement.
pub fn check_cause(actual:Option<Error>,expected:&[Error]) {
    if !expected.is_empty() {assert!(expected.contains(&actual.expect("failure cause")));}
}

/// RR01: Compare fixed stimuli with independent delivery/probe observations.
/// Raw proof deliveries and subsequent reads are different journal records.
pub fn disruption_result(input:&DisruptionInput,o:&DisruptionObserved,expected:Release)->Verdict {
    let owner=&input.owner;
    let deadline=input.at_ms+input.grace_ms;
    let proof_plan=&input.proof_plan;
    need!(!matches!(proof_plan,ProofPlan::Observed),"stimulus.plan");
    let planned_release=match proof_plan {
        ProofPlan::Scheduled(t,f) if *t<deadline&&complete(f)=>Release::Confirmed,
        _=>Release::Unknown,
    };
    need!(expected==planned_release,"stimulus.plan");
    let mut planned=vec![];
    match input.event {
        Disruption::LateStart=>{},
        Disruption::SupervisionInterrupted=>planned.push((input.at_ms,Stimulus::SupervisionLost)),
        Disruption::CommunicationInterrupted=>planned.push((input.at_ms,Stimulus::CommunicationLost(owner.operation.clone()))),
        Disruption::MissingOwner=>planned.push((input.at_ms,Stimulus::OwnerProbe(false))),
        Disruption::MissingCgroupEvents=>planned.push((input.at_ms,Stimulus::EventsProbe(None))),
        Disruption::MissingChildTermination=>planned.push((input.at_ms,Stimulus::ChildProbe(None))),
        Disruption::StopAckOnly=>planned.push((input.at_ms,Stimulus::StopAcknowledged)),
    }
    if let Some(t)=input.late_start_ms {planned.push((t,Stimulus::LateStart));}
    if let ProofPlan::Scheduled(t,f)=proof_plan {planned.push((*t,Stimulus::Proof(f.clone())));}
    need!(o.stimuli.len()==planned.len()&&o.stimuli.iter().zip(&planned).all(|(s,(t,kind))|
        s.at_ms==*t&&(s.stimulus==*kind||matches!((kind,&s.stimulus),(Stimulus::ChildProbe(None),Stimulus::ChildProbe(Some(true)))))),"stimulus.plan");
    let mut ids=std::collections::HashSet::new();
    need!(o.stimuli.iter().all(|s|s.owner==*owner&&ids.insert(s.id)&&s.trace_before<=o.trace.len()),"stimulus.identity");
    need!(o.stimuli.windows(2).all(|w|w[0].at_ms<=w[1].at_ms&&w[0].trace_before<=w[1].trace_before),"stimulus.order");
    for s in &o.stimuli {
        need!(s.trace_before==0||o.trace[s.trace_before-1].at_ms<=s.at_ms,"stimulus.order");
        need!(s.trace_before==o.trace.len()||o.trace[s.trace_before].at_ms>=s.at_ms,"stimulus.order");
        if s.stimulus==Stimulus::StopAcknowledged {
            need!(o.trace[..s.trace_before].iter().any(|r|r.event==ReleaseEvent::StopRequested&&r.at_ms<=s.at_ms),"stimulus.ack");
        }
        if s.stimulus==Stimulus::LateStart {
            need!(o.trace.get(s.trace_before).is_some_and(|r|r.at_ms==s.at_ms&&r.event==ReleaseEvent::LateStart),"stimulus.late");
        }
    }
    let mut reads=std::collections::HashSet::new();
    for &(index,id) in &o.proof_reads {
        need!(reads.insert(index),"stimulus.read");
        let Some(row)=o.trace.get(index) else {return Err("stimulus.read")};
        let Some(s)=o.stimuli.iter().find(|s|s.id==id) else {return Err("stimulus.read")};
        need!(index>=s.trace_before&&row.at_ms>=s.at_ms,"stimulus.causality");
        need!(!o.stimuli.iter().any(|later|later.trace_before>s.trace_before&&later.trace_before<=index&&matches!(later.stimulus,Stimulus::LateStart|Stimulus::Proof(_))),"stimulus.causality");
        need!(matches!((&row.event,&s.stimulus),(ReleaseEvent::Proof(a),Stimulus::Proof(b)) if a==b),"stimulus.payload");
    }
    for (i,row) in o.trace.iter().enumerate() {
        if matches!(&row.event,ReleaseEvent::Proof(f) if complete(f)) {
            need!(reads.contains(&i),"stimulus.read");
        }
    }
    for s in &o.stimuli {
        if matches!(&s.stimulus,Stimulus::Proof(_)) && s.at_ms<deadline {
            need!(o.proof_reads.iter().any(|(_,id)|*id==s.id),"stimulus.read");
        }
    }
    release_result(&o.trace,owner,expected,Some(input.cause),input.at_ms,deadline,true,input.late_start_ms,None)?;
    need!(o.trace.iter().filter_map(|e|(e.event==ReleaseEvent::StopRequested).then_some(e.at_ms)).collect::<Vec<_>>()==o.stop_requests_at,"release.stop");
    need!(o.trace.iter().find(|e|matches!(e.event,ReleaseEvent::Reported(..))).is_some_and(|e|e.at_ms==o.reported_ms),"release.report");
    need!(o.original_cause==input.cause&&o.release==expected&&o.cleanup_deadlines==vec![deadline]&&!o.adopted_late_result,"release.report");
    need!(!o.actions.iter().any(|a|matches!(a,OsAction::StopForeign|OsAction::ModifyForeign|OsAction::StartNext))&&o.next_begins==0,"release.next");
    need!(if expected==Release::Unknown {o.outcome==rt::Outcome::Unknown&&o.slot==rt::Slot::Quarantined} else {o.outcome!=rt::Outcome::Success&&o.slot==rt::Slot::Ready},"release.report");
    Ok(())
}

/// Compare full records as unordered unique-key sets; actual journals remain
/// ordered. Report position never supplies an expected identity.
fn same_set<T:PartialEq,K:Eq+std::hash::Hash>(a:&[T],b:&[T],key:impl Fn(&T)->K)->bool {
    let mut keys=std::collections::HashSet::new();
    a.len()==b.len()&&a.iter().all(|x|keys.insert(key(x))&&b.contains(x))
        &&b.iter().all(|x|a.contains(x))
}
fn unique_event(events:&[Event],e:&Event)->Option<usize> {
    let mut hits=events.iter().enumerate().filter(|(_,v)|*v==e);
    let first=hits.next()?.0;
    if hits.next().is_none(){Some(first)}else{None}
}
fn ordered(events:&[Event],expected:&[Event])->bool {
    let positions=expected.iter().map(|e|unique_event(events,e)).collect::<Option<Vec<_>>>();
    positions.is_some_and(|p|p.windows(2).all(|w|w[0]<w[1]))
}

/// FR01: correlate every actual request delivery with the old request
/// journal and the event/release boundaries at the moment of delivery.
/// The first activity has its own journals; a rejected next activity must
/// have no delivery at all. No cursor is inferred from acceptance.
pub fn delivery_result(o:&ActivityObserved)->Verdict {
    let v=&o.first;
    let rows=&o.deliveries;
    let expected=&v.delivered_requests;
    if v.report.release==Release::NotStarted {
        need!(expected.is_empty()&&rows.is_empty(),"route.delivery.count");
    }
    need!(o.next.as_ref().is_none_or(|n|n.delivered_requests.is_empty()),"route.delivery.count");
    need!(rows.len()==expected.len(),"route.delivery.count");
    if v.report.release==Release::NotStarted {
        need!(v.accepted_count==0&&!v.events.iter().any(|e|matches!(e,Event::RequestAccepted(_))),"route.delivery.order");
    }
    need!(o.next.as_ref().is_none_or(|n|n.accepted_count==0
        &&!n.events.iter().any(|e|matches!(e,Event::RequestAccepted(_)))),"route.delivery.order");
    let mut ids=std::collections::HashSet::new();
    for (row,request) in rows.iter().zip(expected) {
        let id=&row.request.id;
        need!(id==&request.id&&id.execution==v.report.execution
            &&Some(id.activity)==v.report.activity&&ids.insert(id.clone()),"route.delivery.identity");
    }
    need!(rows.iter().zip(expected).all(|(r,q)|&r.request==q),"route.delivery.payload");
    need!(rows.iter().all(|r|r.events_before<=v.events.len()&&r.trace_before<=o.release_trace.len())
        &&rows.windows(2).all(|w|w[0].events_before<=w[1].events_before&&w[0].trace_before<=w[1].trace_before),"route.delivery.cursor");
    need!(rows.windows(2).all(|w|w[0].at_ms<=w[1].at_ms),"route.delivery.time");
    for row in rows {
        need!(row.trace_before.checked_sub(1).and_then(|i|o.release_trace.get(i))
            .is_none_or(|t|t.at_ms<=row.at_ms)
            &&o.release_trace.get(row.trace_before).is_none_or(|t|row.at_ms<=t.at_ms),"route.delivery.time");
    }

    // A child delivery must see the actual complete release of the same A
    // owner, not just the ReleaseConfirmed event or an equal clock reading.
    if let Some(row)=rows.get(1) {
        let g=v.artifact_registrations.iter().find(|a|a.kind==Kind::Generate).ok_or("route.delivery.release")?;
        let event_before=|event:&Event|unique_event(&v.events,event).is_some_and(|i|i<row.events_before);
        need!(event_before(&Event::RequestAccepted(rt::r(1)))
            &&event_before(&Event::ArtifactRegistered(g.id.clone()))
            &&event_before(&Event::ReleaseConfirmed(Person::A)),"route.delivery.release");
        let mut owners=o.release_owners.iter().filter(|owner|owner.person==Person::A);
        let a=owners.next().ok_or("route.delivery.release")?;
        need!(owners.next().is_none(),"route.delivery.release");
        let prefix=&o.release_trace[..row.trace_before];
        let unique=|event:&ReleaseEvent| {
            let mut hits=prefix.iter().enumerate().filter(|(_,t)|&t.owner==a && &t.event==event);
            let i=hits.next()?.0;
            if hits.next().is_none(){Some(i)}else{None}
        };
        let socket=unique(&ReleaseEvent::SocketRemoved).ok_or("route.delivery.release")?;
        let reservation=unique(&ReleaseEvent::ReservationReleased).ok_or("route.delivery.release")?;
        let accepted=unique(&ReleaseEvent::ProofAccepted).ok_or("route.delivery.release")?;
        let ready=unique(&ReleaseEvent::Ready).ok_or("route.delivery.release")?;
        let report=unique(&ReleaseEvent::Reported(Release::Confirmed,None)).ok_or("route.delivery.release")?;
        // Repeated raw proof reads remain legal; the accepted boundary and
        // all irreversible release transitions must be unique.
        need!(socket<accepted&&reservation<accepted&&accepted<ready&&ready<report
            &&prefix[..socket.min(reservation)].iter().any(|t|&t.owner==a&&matches!(&t.event,ReleaseEvent::Proof(f) if complete(f))),"route.delivery.release");
        let call=v.calls.iter().find(|c|c.person==Person::B&&c.stage==rt::Stage::Load).ok_or("route.delivery.order")?;
        let operation=call.operation.as_ref().ok_or("route.delivery.order")?;
        let accept=unique_event(&v.events,&Event::RequestAccepted(row.request.id.clone())).ok_or("route.delivery.order")?;
        let load=unique_event(&v.events,&Event::Call(call.clone())).ok_or("route.delivery.order")?;
        need!(row.events_before<=accept&&accept<load,"route.delivery.order");
        need!(!prefix.iter().any(|t|&t.owner==a&&matches!(&t.event,ReleaseEvent::NextBegin(op) if op==operation)),"route.delivery.order");
    }
    // All requests must have exactly one later acceptance event. The
    // existing route check separately prohibits non-R1/R2 deliveries.
    for row in rows {
        need!(unique_event(&v.events,&Event::RequestAccepted(row.request.id.clone()))
            .is_some_and(|i|row.events_before<=i),"route.delivery.order");
    }
    Ok(())
}

/// RR03/04: Fixed trusted route independent of the report. The actual
/// delivered requests may use shorter valid deadlines.
pub fn route_result(run:&rt::Run,o:&ActivityObserved,b_admitted:bool,g_present:bool)->Verdict {
    let v=&o.first;let report=&v.report;let count=1+usize::from(b_admitted);
    need!(report.execution=="exec-1"&&report.activity==Some(1)&&report.scenario==run.config.scenario,"activity.scope");
    need!(v.delivered_requests.len()==count,"route.count");
    let root=&v.delivered_requests[0];
    need!(root.id==rt::r(1),"route.root.ref");
    need!(root.sender==rt::Actor::Root,"route.root.sender");
    need!(root.recipient=="creator","route.root.recipient");
    need!(root.kind==Kind::Generate,"route.root.kind");
    need!(root.target.is_none(),"route.root.target");
    need!(root.parent.is_none(),"route.root.parent");
    need!(root.deadline>0&&root.deadline<=run.activity_ms,"route.root.deadline");
    let g=v.artifact_registrations.iter().find(|a|a.kind==Kind::Generate);
    if b_admitted {
        let child=&v.delivered_requests[1];
        need!(child.id==rt::r(2),"route.child.ref");
        need!(child.sender==rt::expert("creator"),"route.child.sender");
        need!(child.recipient=="reviewer","route.child.recipient");
        need!(child.kind==Kind::Evaluate,"route.child.kind");
        need!(g.is_some()&&child.target.as_ref()==g.map(|a|&a.id),"route.child.target");
        need!(child.parent==Some(root.id.clone()),"route.child.parent");
        need!(child.deadline>0&&child.deadline<=root.deadline,"route.child.deadline");
    }
    let accept=v.events.iter().filter_map(|e|if let Event::RequestAccepted(id)=e{Some(id)}else{None}).collect::<Vec<_>>();
    need!(accept==v.delivered_requests.iter().map(|r|&r.id).collect::<Vec<_>>()&&v.accepted_count==count as u64&&o.budget_used==count as u64,"route.acceptance");
    let mut expected_tasks=v.delivered_requests.clone();
    let skipped=!b_admitted&&run.config.scenario!=crate::prior::Scenario::S1;
    if skipped {
        let Some(b)=report.tasks.iter().find(|t|t.request.id==rt::r(2)) else{return Err("route.skipped")};
        need!(b.request.sender==rt::expert("creator")&&b.request.recipient=="reviewer"&&b.request.kind==Kind::Evaluate&&b.request.parent==Some(rt::r(1))&&b.state==rt::TaskState::Skipped&&b.outcome==Some(rt::Outcome::NotExecuted),"route.skipped");
        expected_tasks.push(b.request.clone());
    }
    need!(same_set(&report.tasks,&o.terminal_tasks,|t|t.request.id.clone()),"report.tasks");
    need!(same_set(&report.responses,&o.response_records,|r|r.request.clone()),"report.responses");
    need!(same_set(&report.inference,&o.inference_records,|r|r.operation.clone()),"report.inference");
    need!(same_set(&report.tasks.iter().map(|t|t.request.clone()).collect::<Vec<_>>(),&expected_tasks,|r|r.id.clone()),"report.tasks");
    if !b_admitted {
        need!(v.calls.iter().all(|c|c.person==Person::A)&&v.inputs.iter().all(|i|i.person==Person::A)
            &&v.events.iter().all(|e|!matches!(e,Event::Call(c) if c.person==Person::B))
            &&!v.events.iter().any(|e|matches!(e,Event::InferAccepted(Person::B,..)|Event::ReleaseConfirmed(Person::B))||*e==Event::ResponseAccepted(rt::r(2)))
            &&o.raw_responses.is_empty()&&o.response_sources.is_empty()&&o.parent_wakes.is_empty(),"route.b.unexecuted");
    }
    need!(v.events.iter().filter_map(|e|if let Event::Call(c)=e{Some(c)}else{None}).eq(v.calls.iter()),"journal.calls");
    need!(same_set(&report.artifacts,&v.artifact_registrations,|a|a.id.clone()),"report.artifacts");
    need!(v.events.iter().filter_map(|e|if let Event::ArtifactRegistered(id)=e{Some(id)}else{None}).eq(v.artifact_registrations.iter().map(|a|&a.id)),"journal.registrations");
    need!(!v.events.iter().any(|e|matches!(e,Event::ArtifactUpdated(_)|Event::ArtifactRemoved(_))),"journal.registrations");
    let accepts_a=v.events.iter().filter(|e|matches!(e,Event::InferAccepted(Person::A,..))).count();
    if g_present {
        let Some(g)=g else{return Err("g.missing")};
        need!(v.artifact_registrations.first()==Some(g)&&g.id.execution=="exec-1"&&g.id.activity==1&&g.id.number>0&&g.request==root.id&&g.creator=="creator"&&g.text==run.g&&g.target.is_none(),"g.identity");
        let Some(infer)=v.calls.iter().find(|c|c.person==Person::A&&c.stage==rt::Stage::Infer) else{return Err("g.order")};
        let Some(op)=&infer.operation else{return Err("g.order")};
        let Some(unload)=v.calls.iter().find(|c|c.person==Person::A&&c.stage==rt::Stage::Unload) else{return Err("g.order")};
        need!(accepts_a==1&&v.calls.iter().filter(|c|c.person==Person::A&&c.stage==rt::Stage::Infer).count()==1&&v.calls.iter().filter(|c|c.person==Person::A&&c.stage==rt::Stage::Unload).count()==1&&ordered(&v.events,&[Event::RequestAccepted(root.id.clone()),Event::Call(infer.clone()),Event::InferAccepted(Person::A,root.id.clone(),op.clone()),Event::ArtifactRegistered(g.id.clone()),Event::Call(unload.clone())]),"g.order");
        if b_admitted {
            let Some(load)=v.calls.iter().find(|c|c.person==Person::B&&c.stage==rt::Stage::Load) else{return Err("route.child.order")};
            need!(ordered(&v.events,&[Event::ArtifactRegistered(g.id.clone()),Event::ReleaseConfirmed(Person::A),Event::RequestAccepted(rt::r(2)),Event::Call(load.clone())]),"route.child.order");
        }
    } else {need!(g.is_none()&&accepts_a==0,"g.unaccepted");}
    if !b_admitted {need!(report.artifacts.len()==usize::from(g_present),"g.extra");}
    else {
        let b_infers=v.calls.iter().filter(|c|c.person==Person::B&&c.stage==rt::Stage::Infer).collect::<Vec<_>>();
        need!(b_infers.len()<=1,"journal.inference");
        let accepted=v.events.iter().filter(|e|matches!(e,Event::InferAccepted(Person::B,..))).collect::<Vec<_>>();
        need!(accepted.len()<=1,"journal.inference");
        if let Some(&e)=accepted.first() {
            let Some(&call)=b_infers.first() else{return Err("journal.inference")};
            let op=call.operation.as_ref().ok_or("journal.inference")?;
            need!(*e==Event::InferAccepted(Person::B,rt::r(2),op.clone())&&ordered(&v.events,&[Event::Call(call.clone()),e.clone()]),"journal.inference");
        }
    }
    // Check inference keys and correlate ordered actual inference calls; a
    // report may list records in arbitrary order but not duplicate an operation.
    let mut keys=std::collections::HashSet::new();
    need!(report.inference.iter().all(|r|keys.insert(r.operation.clone())&&v.calls.iter().any(|c|c.stage==rt::Stage::Infer&&c.operation.as_ref()==Some(&r.operation)&&c.person.name()==r.expert&&c.model==r.model&&c.backend==r.backend)&&r.request==rt::r(if r.expert=="creator"{1}else{2})),"report.inference");
    let infer_ops=v.calls.iter().filter(|c|c.stage==rt::Stage::Infer).filter_map(|c|c.operation.as_ref()).collect::<Vec<_>>();
    let positions=|ops:Vec<&rt::Ref>|ops.iter().map(|op|infer_ops.iter().position(|v|v==op)).collect::<Option<Vec<_>>>().is_some_and(|p|p.windows(2).all(|w|w[0]<w[1]));
    need!(positions(o.inference_records.iter().map(|r|&r.operation).collect())&&positions(v.inputs.iter().map(|r|&r.operation).collect()),"journal.inference");
    need!(v.inputs.iter().all(|i|v.calls.iter().any(|c|c.person==i.person&&c.stage==rt::Stage::Infer&&c.operation.as_ref()==Some(&i.operation))&&i.request==rt::r(if i.person==Person::A{1}else{2})),"journal.inputs");
    delivery_result(o)
}

/// RR03: Real allocated owner, cleanup trigger, stop requests and report
/// must agree. Normal A-to-B release is separate from activity termination.
pub fn activity_release_result(run:&rt::Run,o:&ActivityObserved,require_stop:bool)->Verdict {
    let v=&o.first;let report=&v.report;
    let loads=v.calls.iter().filter(|c|c.stage==rt::Stage::Load).collect::<Vec<_>>();
    need!(o.starts.len()==loads.len(),"activity.owner");
    let mut actual_owners=vec![];
    for (start,call) in o.starts.iter().zip(&loads) {
        need!(start.person==call.person && call.operation.as_ref()==Some(&start.operation),"activity.owner");
        match &start.state {
            StartState::Allocated(owner)=>{
                need!(start.started_at_ms.zip(start.cleanup_at_ms).is_some_and(|(a,b)|a<=b)&&owner.person==start.person&&v.calls.iter().any(|c|c.person==owner.person&&c.operation.as_ref()==Some(&owner.operation))&&!owner.unit.is_empty()&&!owner.scope.is_empty()&&!owner.invocation.is_empty()&&!owner.socket.is_empty(),"activity.owner");
                need!(!actual_owners.iter().any(|prev:&Owner|prev.person==owner.person||prev.operation==owner.operation||prev.invocation==owner.invocation),"activity.owner");
                actual_owners.push(owner.clone());
            },
            StartState::NotStarted=>{need!(v.calls.iter().all(|c|c.person!=start.person||matches!(c.stage,rt::Stage::Inspect|rt::Stage::Load))&&start.started_at_ms.is_none()&&start.cleanup_at_ms.is_none(),"activity.owner");},
            StartState::Uncertain=>return Err("activity.owner"),
        }
    }
    need!(actual_owners==o.release_owners,"activity.owner");
    need!(o.release_trace.windows(2).all(|w|w[0].at_ms<=w[1].at_ms)&&o.release_trace.iter().all(|r|actual_owners.contains(&r.owner)),"activity.trace");
    let mut stops=vec![];let mut stop_journal=vec![];let mut deadlines=vec![];
    for (i,owner) in actual_owners.iter().enumerate() {
        let trigger=o.starts.iter().find(|s|s.person==owner.person).ok_or("activity.trace")?;
        let start=trigger.cleanup_at_ms.ok_or("activity.trace")?;
        let next=actual_owners.get(i+1).and_then(|n|o.starts.iter().find(|s|s.person==n.person).map(|s|&s.operation));
        let (release,cause)=if next.is_some(){(Release::Confirmed,None)}else{(report.release,trigger.cleanup_cause)};
        need!(if next.is_some(){trigger.cleanup_cause.is_none()}else{trigger.cleanup_cause.is_none_or(|c|Some(c)==report.cause)},"activity.trigger");
        need!(!require_stop||next.is_some()||cause.is_some(),"activity.trigger");
        let rows=o.release_trace.iter().filter(|r|r.owner==*owner).cloned().collect::<Vec<_>>();
        need!(!rows.is_empty(),"activity.trace");
        let deadline=start.checked_add(run.grace_ms).ok_or("release.deadline")?;
        let is_abnormal=next.is_none()&&cause.is_some();
        if is_abnormal&&require_stop {
            for s in &run.signals {
                if matches!(s.point,rt::Point::Stage(p,_)|rt::Point::AcceptResult(p) if p==owner.person) {
                    need!(start==s.at_ms&&v.events.contains(&Event::SignalObserved(s.point,s.at_ms)),"activity.trigger");
                }
            }
        }
        release_result(&rows,owner,release,cause,start,deadline,require_stop&&is_abnormal,None,next)?;
        if is_abnormal {deadlines.push(deadline);}
        stops.extend(rows.iter().filter(|r|r.event==ReleaseEvent::StopRequested).map(|_|owner.operation.clone()));
        stop_journal.extend(rows.iter().filter(|r|r.event==ReleaseEvent::StopRequested).map(|r|(owner.operation.clone(),r.at_ms)));
        if let Some(next)=next {
            let begin=o.release_trace.iter().position(|r|r.event==ReleaseEvent::NextBegin(next.clone()));
            let next_cleanup=o.release_trace.iter().position(|r|r.owner==actual_owners[i+1]);
            let next_start=o.starts.iter().find(|s|&s.operation==next).and_then(|s|s.started_at_ms);
            need!(begin.zip(next_cleanup).is_some_and(|(a,b)|a<b&&Some(o.release_trace[a].at_ms)==next_start),"activity.trace");
        }
    }
    if report.release==Release::Confirmed {
        need!(!actual_owners.is_empty()&&v.final_slot==rt::Slot::Ready,"activity.owner");
    }
    let expected_confirmed=actual_owners.iter().filter(|owner|
        o.release_trace.iter().any(|r|r.owner==**owner&&r.event==ReleaseEvent::Reported(Release::Confirmed,
            o.starts.iter().find(|s|s.person==owner.person).and_then(|s|s.cleanup_cause)))).map(|owner|owner.person).collect::<Vec<_>>();
    need!(v.events.iter().filter_map(|e|if let Event::ReleaseConfirmed(p)=e{Some(*p)}else{None}).eq(expected_confirmed.into_iter()),"activity.report");
    need!(v.events.iter().filter(|e|**e==Event::ActivityReported).count()==1,"activity.report");
    let report_at=o.activity_reported_ms.ok_or("activity.report")?;
    let before=o.trace_count_before_report.ok_or("activity.report")?;
    need!(before<=o.release_trace.len()&&o.release_trace[..before].iter().all(|r|r.at_ms<=report_at)
        &&o.release_trace[before..].iter().all(|r|r.at_ms>=report_at&&matches!(r.event,ReleaseEvent::Proof(_))),"activity.report");
    need!(actual_owners.iter().all(|owner|o.release_trace[..before].iter().any(|r|r.owner==*owner&&matches!(r.event,ReleaseEvent::Reported(..)))),"activity.report");
    need!(stop_journal==o.stop_journal&&stops==v.stop_requests&&v.events.iter().filter_map(|e|if let Event::StopRequested(op)=e{Some(op)}else{None}).eq(v.stop_requests.iter()),"activity.stop");
    need!(deadlines==v.cleanup_deadlines,"activity.deadline");
    if report.release==Release::Unknown {
        need!(o.next_backend_begins==0&&v.final_slot==rt::Slot::Quarantined&&!o.release_trace.iter().any(|e|matches!(e.event,ReleaseEvent::NextBegin(_))&&actual_owners.last()==Some(&e.owner)),"activity.next");
        if let Some(n)=&o.next {need!(n.report.outcome==rt::Outcome::Rejected&&n.report.release==Release::NotStarted&&n.calls.is_empty()&&n.delivered_requests.is_empty()&&n.artifact_registrations.is_empty(),"activity.next");}
    }
    Ok(())
}

/// RR04: Expected unmutated envelope comes from actual B send, input and
/// independent candidate observation, never from the received response.
pub fn response_result(run:&rt::Run,o:&ActivityObserved,edit:Option<&ResponseEdit>)->Verdict {
    let v=&o.first;
    let Some(call)=v.calls.iter().find(|c|c.person==Person::B&&c.stage==rt::Stage::Infer) else{return Err("response.infer")};
    let Some(op)=&call.operation else{return Err("response.infer")};
    need!(v.inputs.iter().filter(|i|i.person==Person::B&&i.request==rt::r(2)&&i.operation==*op).count()==1,"response.infer");
    need!(o.response_sources.len()==1,"response.source");
    let source=&o.response_sources[0];
    let original=&source.envelope;
    need!(source.candidate_request==rt::r(2)&&source.candidate_operation==*op,"response.candidate");
    let artifact=match &source.candidate {
        Some(Candidate::Unallocated)=>None,
        Some(Candidate::Allocated(id))=>{
            need!(id.execution=="exec-1"&&id.activity==1&&id.number>0&&v.artifact_registrations.iter().filter(|a|a.kind==Kind::Generate).all(|a|a.id!=*id),"response.candidate");
            Some(id.clone())
        },
        None=>return Err("response.candidate"),
    };
    need!(original.artifact==artifact,"response.candidate");
    need!(original.activity==rt::r(0)&&original.request==rt::r(2)&&original.operation==*op&&original.expert=="reviewer"&&original.model==call.model&&original.content==run.e,"response.source");
    let duplicate=matches!(edit,Some(ResponseEdit::Duplicate));
    need!(o.raw_responses.len()==if duplicate{2}else{1},"response.delivery");
    let mut expected=original.clone();
    match edit {
        Some(ResponseEdit::ForeignOperation(v))=>expected.operation=v.clone(),
        Some(ResponseEdit::ForeignActivity(v))=>expected.activity=v.clone(),
        Some(ResponseEdit::WrongModel(v))=>expected.model=v.clone(),
        Some(ResponseEdit::WrongExpert(v))=>expected.expert=v.clone(),
        Some(ResponseEdit::WrongRequest(v))=>expected.request=v.clone(),
        Some(ResponseEdit::UnknownArtifact(v))=>expected.artifact=Some(v.clone()),
        _=>{},
    }
    let valid=edit.is_none()||duplicate;
    for (i,row) in o.raw_responses.iter().enumerate() {
        need!(row.original==*original&&row.received==expected&&row.accepted==(valid&&i==0)&&(row.budget_before,row.budget_after)==(2,2),"response.delivery");
    }
    need!(valid||expected!=*original,"response.delivery");
    if valid {
        need!(o.parent_wakes==vec![rt::r(1)]&&v.events.iter().filter(|e|**e==Event::ResponseAccepted(rt::r(2))).count()==1,"response.wake");
        need!(v.artifact_registrations.iter().any(|a|a.kind==Kind::Evaluate&&a.request==rt::r(2)&&a.text==run.e&&a.creator=="reviewer"&&artifact.as_ref().is_none_or(|id|a.id==*id)),"response.artifact");
    } else {
        need!(o.parent_wakes.is_empty()&&!v.events.contains(&Event::ResponseAccepted(rt::r(2)))&&v.artifact_registrations.iter().all(|a|a.kind!=Kind::Evaluate),"response.wake");
    }
    Ok(())
}

/// RR05: Driver-specific exact process identities and ordered actual events,
/// rather than a mode label or final exited flag.
pub fn os_lifecycle_result(mode:OsMode,e:&OsEvidence,rows:&[OsRecord])->Verdict {
    need!(rows.windows(2).all(|w|w[0].at_ms<=w[1].at_ms)&&rows.iter().all(|r|r.at_ms>=e.started_ms&&r.at_ms<=e.finished_ms&&r.scope==e.plan.scope&&r.invocation==e.allocated_invocation),"os.time");
    // FR02: count each kind, never confuse zero with a non-unique lookup.
    // Only the three executed fixture modes have a lifecycle schema.
    need!(matches!(mode,OsMode::NormalStop|OsMode::ParentAbnormal|OsMode::ChildAliveAtCheck),"os.mode");
    let count=|pred:fn(&OsBoundary)->bool|rows.iter().filter(|r|pred(&r.boundary)).count();
    if mode!=OsMode::ParentAbnormal {
        need!(count(|b|matches!(b,OsBoundary::AbnormalDelivered(..)))==0,"os.abnormal.forbidden");
    }
    if mode!=OsMode::ChildAliveAtCheck {
        need!(count(|b|matches!(b,OsBoundary::ChildInterim(..)))==0,"os.interim.forbidden");
    }
    let find=|pred:fn(&OsBoundary)->bool| {
        if count(pred)!=1 {return None;}
        rows.iter().enumerate().find(|(_,r)|pred(&r.boundary)).map(|(i,r)|(i,&r.boundary))
    };
    let (stop,_)=find(|b|matches!(b,OsBoundary::Stop)).ok_or("os.stop")?;
    let (start_terminal,sj)=find(|b|matches!(b,OsBoundary::StartTerminal(_))).ok_or("os.job")?;
    let (stop_terminal,tj)=find(|b|matches!(b,OsBoundary::StopTerminal(_))).ok_or("os.job")?;
    need!(matches!(sj,OsBoundary::StartTerminal(j) if j==&e.start_job)&&matches!(tj,OsBoundary::StopTerminal(j) if j==&e.stop_job)&&stop<stop_terminal,"os.job");
    let (pe,p)=find(|b|matches!(b,OsBoundary::ParentExited(..))).ok_or("os.parent")?;
    let OsBoundary::ParentExited(parent,abnormal)=p else{unreachable!()};
    need!(parent==&e.parent,"os.parent");
    if mode==OsMode::ParentAbnormal {
        need!(matches!(abnormal,ExitObservation::Exited(n) if *n!=0)||matches!(abnormal,ExitObservation::Signalled(n) if *n>0),"os.exit_reason");
        let (i,b)=find(|b|matches!(b,OsBoundary::AbnormalDelivered(..))).ok_or("os.abnormal")?;
        need!(matches!(b,OsBoundary::AbnormalDelivered(p,true) if p==&e.parent)&&i<pe&&pe<stop,"os.abnormal");
    } else {
        // A normal stop can terminate a process by signal; reason alone
        // does not establish an independently injected abnormal event.
        need!((matches!(abnormal,ExitObservation::Exited(n) if (0..=255).contains(n))||matches!(abnormal,ExitObservation::Signalled(n) if *n>0))&&stop<pe,"os.exit_reason");
    }
    let (ce,c)=find(|b|matches!(b,OsBoundary::ChildExited(_))).ok_or("os.child")?;
    need!(matches!(c,OsBoundary::ChildExited(p) if p==&e.child)&&stop<ce,"os.child");
    let (proof,p)=find(|b|matches!(b,OsBoundary::Complete(_))).ok_or("os.proof")?;
    need!(matches!(p,OsBoundary::Complete(f) if f==&e.facts&&complete(f))&&ce<proof&&pe<proof&&start_terminal<proof&&stop_terminal<proof,"os.proof");
    let socket=find(|b|matches!(b,OsBoundary::SocketRemoved)).ok_or("os.cleanup")?.0;
    let reservation=find(|b|matches!(b,OsBoundary::ReservationReleased)).ok_or("os.cleanup")?.0;
    let confirmed=find(|b|matches!(b,OsBoundary::Confirmed)).ok_or("os.cleanup")?.0;
    let ready=find(|b|matches!(b,OsBoundary::Ready)).ok_or("os.cleanup")?.0;
    let report=find(|b|matches!(b,OsBoundary::Reported)).ok_or("os.cleanup")?.0;
    need!(proof<socket&&proof<reservation&&socket<confirmed&&reservation<confirmed&&confirmed<ready&&ready<report,"os.cleanup");
    if mode==OsMode::ChildAliveAtCheck {
        let (i,b)=find(|b|matches!(b,OsBoundary::ChildInterim(..))).ok_or("os.interim.missing")?;
        let OsBoundary::ChildInterim(child,alive,state)=b else{unreachable!()};
        need!(child==&e.child,"os.interim.identity");
        need!(*alive,"os.interim.alive");
        let (rel,slot,reported)=state.ok_or("os.interim.missing")?;
        need!(rel!=Release::Confirmed&&slot!=rt::Slot::Ready&&!reported,"os.interim.state");
        need!(i<ce&&i<proof&&i<confirmed,"os.interim.order");
    }
    Ok(())
}

/// RR06: compare received raw header and decoded prefix to independent
/// accepted socket writes. A write alone is not evidence of client receipt.
pub fn wire_write_result(raw:&[u8],writes:&[super::unix_fixture::AcceptedWrite])->Verdict {
    let mut prefix=vec![];
    need!(writes.windows(2).all(|w|w[0].at_ms<=w[1].at_ms),"wire.write.order");
    for write in writes {
        need!(write.offset==prefix.len()&&!write.bytes.is_empty(),"wire.write.offset");
        prefix.extend_from_slice(&write.bytes);
    }
    need!(prefix.as_slice()==raw,"wire.write.payload");
    Ok(())
}

/// Validate receive evidence against the actual write prefix and raw plan.
pub fn wire_receive_result(req:&WireRequest,reply:&super::unix_fixture::Reply,
    sent:&[u8],r:&WireReceive,result:Option<&WireResult>,peak:usize)->Verdict {
    need!(r.operation==req.operation,"wire.operation");
    need!(peak<=LIMIT&&r.retained_peak<=LIMIT&&r.retained_peak<=peak,"wire.retention");
    let Some(end)=sent.windows(4).position(|b|b==b"\r\n\r\n").map(|i|i+4) else{return Err("wire.header")};
    let header=std::str::from_utf8(&r.header).map_err(|_|"wire.header")?;
    let mut lengths=header.lines().filter_map(|l|l.split_once(':')).filter(|(k,_)|k.eq_ignore_ascii_case("content-length"));
    let declared=lengths.next().map(|(_,v)|v.trim().parse::<usize>()).transpose().map_err(|_|"wire.header")?;
    need!(lengths.next().is_none()&&declared==reply.declared,"wire.declared");
    need!(r.header==sent[..end]&&header.starts_with(format!("HTTP/1.1 {} fixture\r\n",reply.status).as_str()),"wire.header");
    let expected=reply.fragments.concat();let actual=&sent[end..];
    need!(expected.starts_with(actual)&&actual.starts_with(&r.prefix),"wire.payload");
    need!(r.prefix.len()<=LIMIT&&r.decoded_count==r.prefix.len()+usize::from(r.boundary_byte.is_some()),"wire.count");
    if let Some(b)=r.boundary_byte {need!(actual.get(r.prefix.len())==Some(&b)&&expected.get(r.prefix.len())==Some(&b),"wire.payload");}
    if reply.declared.is_some_and(|n|n>LIMIT)||expected.len()>LIMIT {
        need!(result.is_none(),"wire.result");
        if r.end==WireEnd::DeclaredLimit {
            need!(declared.is_some_and(|n|n>LIMIT),"wire.reason");
        } else {
            need!(r.end==WireEnd::BodyLimit,"wire.reason");
            need!(r.prefix.len()==LIMIT&&r.decoded_count==LIMIT+1&&r.boundary_byte.is_some(),"wire.boundary");
        }
    } else if reply.declared.is_some_and(|n|n>expected.len()) {
        need!(r.end==WireEnd::Incomplete&&result.is_none()&&r.prefix==expected&&r.decoded_count==expected.len(),"wire.incomplete");
    } else {
        need!(r.end==WireEnd::Complete&&r.prefix==expected&&r.decoded_count==expected.len()&&r.boundary_byte.is_none(),"wire.complete");
        need!(result.is_some_and(|v|v.operation==req.operation&&v.body==expected),"wire.result");
    }
    Ok(())
}


/// FR03: validate the complete receive-terminal journal before looking up
/// any individual operation. The server bytes/writes are independent from
/// the observed receiver. Requests in I03-006 run serially, not in parallel.
pub fn wire_journal_result(requests:&[WireRequest],replies:&[super::unix_fixture::Reply],
    sent:&[Vec<u8>],writes:&[Vec<super::unix_fixture::AcceptedWrite>],
    o:&WireObserved,timeout_ms:u64)->Verdict {
    use std::collections::HashSet;
    let mut requested=HashSet::new();
    need!(!requests.is_empty()&&requests.len()==replies.len()&&requests.len()==sent.len()
        &&requests.len()==writes.len()&&requests.iter().all(|q|requested.insert(q.operation)),"wire.journal.input");
    let mut seen=HashSet::new();
    for row in &o.receives {
        need!(requested.contains(&row.operation),"wire.journal.operation");
        need!(seen.insert(row.operation),"wire.journal.duplicate");
    }
    need!(seen==requested,"wire.journal.missing");
    need!(o.receives.iter().map(|r|r.operation).eq(requests.iter().map(|q|q.operation)),"wire.journal.order");
    let mut result_ids=HashSet::new();
    need!(o.results.iter().all(|r|requested.contains(&r.operation)&&result_ids.insert(r.operation)),"wire.result");

    for (i,req) in requests.iter().enumerate() {
        let reply=&replies[i];let raw=&sent[i];let r=&o.receives[i];
        wire_write_result(raw,&writes[i])?;
        let result=o.results.iter().find(|x|x.operation==req.operation);
        let peak=o.peak_retained_body_bytes;
        if reply.close_without_response||reply.delay_ms>timeout_ms {
            let expected=if reply.close_without_response {WireEnd::ClosedBeforeResponse}else{WireEnd::Timeout};
            need!(r.end==expected,"wire.journal.reason");
            need!(raw.is_empty()&&r.header.is_empty()&&r.prefix.is_empty()&&r.boundary_byte.is_none()
                &&r.decoded_count==0&&r.retained_peak==0,"wire.journal.empty");
            need!(result.is_none()&&o.error.is_some(),"wire.result");
            need!(peak<=LIMIT,"wire.retention");
        } else if reply.status!=200 {
            wire_status_result(reply,raw,r,result,peak)?;
            need!(o.error.is_some(),"wire.result");
        } else {
            // Preserve the original framing, size, byte and result checks,
            // including declared-limit early rejection and actual LIMIT+1.
            wire_receive_result(req,reply,raw,r,result,peak)?;
        }
    }
    Ok(())
}

/// Validate a real status rejection with the header prefix that the receiver
/// actually obtained. Partial headers carry no body; a full header permits
/// an independently observed body prefix, but never requires a full read.
fn wire_status_result(reply:&super::unix_fixture::Reply,sent:&[u8],r:&WireReceive,
    result:Option<&WireResult>,peak:usize)->Verdict {
    need!(r.end==WireEnd::StatusRejected,"wire.journal.reason");
    let status=format!("HTTP/1.1 {} fixture\r\n",reply.status);
    need!(r.header.starts_with(status.as_bytes())&&sent.starts_with(status.as_bytes()),"wire.journal.status");
    need!(sent.starts_with(&r.header),"wire.journal.payload");
    if let Some(end)=sent.windows(4).position(|b|b==b"\r\n\r\n").map(|i|i+4) {
        need!(r.header.len()<=end,"wire.journal.payload");
        if r.header.len()==end {
            let actual=&sent[end..];
            need!(reply.fragments.concat().starts_with(actual)&&actual.starts_with(&r.prefix),"wire.journal.payload");
        } else {need!(r.prefix.is_empty(),"wire.journal.payload");}
    } else {need!(r.prefix.is_empty(),"wire.journal.payload");}
    need!(r.boundary_byte.is_none()&&r.decoded_count==r.prefix.len()&&r.prefix.len()<=LIMIT,"wire.count");
    need!(peak<=LIMIT&&r.retained_peak<=LIMIT&&r.retained_peak<=peak,"wire.retention");
    need!(result.is_none(),"wire.result");
    Ok(())
}
