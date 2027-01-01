//! Constructors for trusted fixture settings and independent injected facts.
//! They neither execute the system under test nor decide acceptance.
use super::contract::*;

pub fn identity() -> Identity {
    let approved=Manifest{version:s(BUILD),distribution:s("fixture-linux-x86_64"),sha:s(SHA_ABC)};
    Identity{approved:approved.clone(),actual:Some(approved)}
}
pub fn file() -> FileStimulus {
    FileStimulus{trusted_root:s(MODEL_ROOT),path:s(MODEL),components:vec![
        Node{path:s("/trusted"),kind:NodeKind::Directory,writable:false},
        Node{path:s(MODEL_ROOT),kind:NodeKind::Directory,writable:false},
        Node{path:s(MODEL),kind:NodeKind::Regular,writable:false}],
        in_progress:false,read_ok:true,bytes:b"abc".to_vec(),expected_sha:s(SHA_ABC)}
}
pub fn resources() -> Resources {
    Resources{cpu_ok:Some(true),dependencies_ok:Some(true),gpu:false,
        available_ram:Some(5*GIB),available_disk:Some(2*GIB),required_disk:GIB}
}
pub fn host() -> Host {
    Host{user_manager:true,cgroup_v2:true,memory_controller:true,dedicated_slice:true,
        user:s(USER),privileged:false,effective_limits:true,credentials:vec![]}
}
pub fn start() -> StartInput {
    StartInput{host:host(),unit:s(UNIT),existing:UnitStatus::Absent,model:s(MODEL),socket:s(SOCKET),
        external_text:s("production condition"),external_env:vec![],
        trusted_environment:vec![(s("LANG"),s("C.UTF-8")),(s("LC_ALL"),s("C.UTF-8"))],
        remaining_ms:900_000,
        requested_supervisor_ms:900_000,memory_budget:4*GIB}
}
pub fn packet(status:u16,body:&str,at_ms:u64)->Packet { Packet{status,body:body.as_bytes().to_vec(),at_ms} }
pub fn props() -> String {
    format!(r#"{{"model_path":"{MODEL}","build_info":"{BUILD}","default_generation_settings":{{"n_ctx":2048}},"total_slots":1}}"#)
}
pub fn load() -> LoadInput {
    LoadInput{health:vec![packet(200,r#"{"status":"ok"}"#,10)],props:Some(packet(200,&props(),20)),
        deadline_ms:100,invocation:Some(s(INVOCATION)),cgroup:Some(s(SLICE)),job_terminal:true,
        cli_success:true,expected_invocation:s(INVOCATION)}
}
pub fn http(api:Api) -> HttpInput {
    HttpInput{api,socket:s(SOCKET),external_url:None,external_path:None,proxy_environment:None,
        redirect:None,disconnect:false,remaining_ms:100}
}
/// Independent valid JSON with a precisely sized ASCII body. The size check
/// is on decoded bytes; unknown padding is deliberately not semantic content.
pub fn body_bytes(n:usize)->Vec<u8> {
    let head=b"{\"status\":\"ok\",\"padding\":\"";
    let tail=b"\"}";
    assert!(n>=head.len()+tail.len());
    let mut out=head.to_vec();out.extend(vec![b'x';n-head.len()-tail.len()]);out.extend(tail);out
}
pub fn body(n:usize)->BodyInput {
    BodyInput{request:false,status:200,content_length:Some(n),chunks:vec![body_bytes(n)],stream_error:false}
}
pub fn settings()->String {
    r#"{"n_ctx":2048,"n_predict":384,"stream":false,"cache_prompt":false,"ignore_eos":false,"stop":[],"temperature":0}"#.into()
}
/// Template/props/completion wire shape follows the pinned server documentation;
/// mock recipe and values are not claims about a real GGUF model.
pub fn completion_json(content:&str)->String {
    format!(r#"{{"model":"fixture-m1","generation_settings":{},"stop_type":"eos","truncated":false,"content":"{}","tokens_evaluated":4}}"#,settings(),content)
}
pub fn completion() -> CompletionInput {
    CompletionInput{expected_alias:s("fixture-m1"),expected_tokens:vec![1,10,11,2],
        expected_ctx:2048,expected_n_predict:384,raw:completion_json("result").into_bytes()}
}
pub fn json(api:Api)->JsonInput {
    let raw=match api {
        Api::Health=>s(r#"{"status":"ok"}"#),
        Api::Props=>props(),
        Api::ApplyTemplate=>s(r#"{"prompt":"fixed prompt"}"#),
        Api::Tokenize=>s(r#"{"tokens":[1,10,11,2]}"#),
        Api::Completion=>completion_json("result")};
    JsonInput{api,raw:raw.into_bytes()}
}
pub fn token_json(ids:&[u32])->Vec<u8> {
    format!(r#"{{"tokens":[{}]}}"#,ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",")).into_bytes()
}
pub fn infer()->InferInput {
    InferInput{recipe:Recipe{template:s("fixture-template-v1"),reserved:vec![s("<fixture-bos>"),s("<fixture-eos>"),s("<fixture-role>")],
        bos:1,eos:2,add_special:false,parse_special:true,vocab_size:1000},
        actual_template:s("fixture-template-v1"),system:s("A_ONLY_SYSTEM"),user:s("SHARED_CONDITIONS"),
        previous_private:s("PRIOR_PRIVATE_A"),api_prompt:s("fixture-rendered-prompt"),
        tokenize_json:token_json(&[1,10,11,2]),ctx:2048,output:384}
}
pub fn proof()->Proof {
    Proof{scope:Some(s(SLICE)),owner_matches:true,parent_exists:true,leaf_exists:true,
        service_exists:true,start_job_done:true,stop_job_done:true,pending_start:false,
        cgroup_events:Some(b"populated 0\nfrozen 0\n".to_vec()),live_children:vec![],
        clients_done:true,socket_removed:true,reservation_released:true,cli_success:true,at_ms:50}
}
pub fn timing(api:Api)->TimingInput {
    TimingInput{api,started_ms:10,deadline_ms:100,response_ms:Some(99),cancelled_ms:None,
        disconnected:false,stop_ack:true,proof:Some(proof())}
}
pub fn session()->SessionInput {
    SessionInput{first:Session{model:s("m1"),unit:s(UNIT),socket:s(SOCKET),invocation:s(INVOCATION),pid:101,
        activity_id:1,operation_id:3,scope:s(SLICE)},
        next:Session{model:s("m1"),unit:s("scl-fixture-2.service"),socket:s("/work/activity-1/op-2.sock"),
            invocation:s("fixture-invocation-2"),pid:102,activity_id:1,operation_id:4,scope:s(SLICE)},
        first_proof:Some(proof()),preexisting_pid:false,preexisting_socket:false,preexisting_invocation:false,
        first_initiated_ms:0,first_grace_ms:60_000}
}
pub fn cleanup()->CleanupInput {
    CleanupInput{owned_unit:s(UNIT),owned_scope:s(SLICE),owned_socket:s(SOCKET),
        activity_id:1,operation_id:3,invocation:s(INVOCATION),initial_cause:None,
        unrelated_unit:s("unrelated.service"),unrelated_scope:s("/other.slice"),unrelated_socket:s("/other.sock"),
        stop_ack:true,supervisor_failed:false,cli_waiting:false,http_waiting:false,
        proof_events:vec![proof()],initiated_ms:0,grace_ms:60_000,
        socket_cleanup_ok:true,reservation_cleanup_ok:true,late_start_ms:None}
}
pub fn measure()->MeasureInput {
    MeasureInput{available_ram:Some(5*GIB),swap_max:Some(0),oom_kill_delta:Some(0),http_failed:false,
        peak_bytes:Some(2*GIB),swap_bytes:Some(0),elapsed_ms:Some(123),cached_bytes:Some(4096),
        recording_ok:true,raw_error:s("RAW_PRIVATE_OS_ERROR")}
}
