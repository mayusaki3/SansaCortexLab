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
fn complete(f:&ReleaseFacts)->bool {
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
pub fn check_release(trace:&[TimedEvent],owner:&Owner,expected:Release,cause:Option<Error>,
    start:u64,deadline:u64,require_stop:bool,late:Option<u64>,proof:Option<u64>,next:Option<&Ref>) {
    assert!(!trace.is_empty() && start<deadline);
    assert!(trace.windows(2).all(|w|w[0].at_ms<=w[1].at_ms));
    assert!(trace.iter().all(|e|&e.owner==owner && e.at_ms>=start));
    assert_eq!(trace[0].at_ms,start);
    assert_eq!(trace[0].event,ReleaseEvent::CleanupStarted{deadline_ms:deadline});
    let(mut stop,mut facts,mut socket,mut reservation,mut accepted,mut ready,mut reported,mut begun)=(false,false,false,false,false,false,false,false);
    let mut observed_late=vec![];
    let mut observed_proofs=vec![];
    for row in &trace[1..] {
        match &row.event {
            ReleaseEvent::CleanupStarted{..}=>panic!("duplicate grace allocation"),
            ReleaseEvent::StopRequested=>{assert!(!reported && row.at_ms<=deadline);stop=true;},
            ReleaseEvent::LateStart=>{
                assert!(!accepted&&!reported&&(!require_stop||stop));
                observed_late.push(row.at_ms);
                stop=false; facts=false; socket=false; reservation=false;
            },
            ReleaseEvent::Proof(f)=>{
                if complete(f) {observed_proofs.push(row.at_ms);}
                if !reported {
                    assert!(!accepted);
                    facts=complete(f)&&(!require_stop||stop);
                    socket=false;reservation=false;
                }
            },
            ReleaseEvent::SocketRemoved=>{assert!(facts&&!accepted&&!reported);socket=true;},
            ReleaseEvent::ReservationReleased=>{assert!(facts&&!accepted&&!reported);reservation=true;},
            ReleaseEvent::ProofAccepted=>{
                assert!(facts&&socket&&reservation&&!accepted&&!reported);
                assert!(row.at_ms<deadline);accepted=true;
            },
            ReleaseEvent::Ready=>{assert!(accepted&&!reported&&!ready&&row.at_ms<deadline);ready=true;},
            ReleaseEvent::Reported(r,c)=>{
                assert!(!reported);assert_eq!((*r,*c),(expected,cause));
                if expected==Release::Confirmed {assert!(accepted&&ready&&row.at_ms<deadline);}
                else {assert!(!accepted&&!ready&&row.at_ms<=deadline);}
                if require_stop {assert!(stop);}
                reported=true;
            },
            ReleaseEvent::NextBegin(op)=>{
                assert!(accepted&&ready&&!begun);
                assert_eq!(Some(op),next);begun=true;
            }
        }
    }
    assert!(reported);
    assert_eq!(observed_late,late.into_iter().collect::<Vec<_>>());
    if let Some(t)=proof {assert!(observed_proofs.contains(&t),"complete proof stimulus missing");}
    if expected==Release::Unknown {assert!(!begun);}
    assert_eq!(begun,next.is_some());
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
