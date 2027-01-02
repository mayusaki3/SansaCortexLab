//! Fixed local HTTP fixture, not a product client or server parser.
//! One private directory and UnixListener; no TCP listener or shell.
//! All waits are bounded. Record actual request bytes before scripted replies.
use std::fs::{self,DirBuilder};
use std::io::{self,Read,Write};
use std::os::unix::{fs::DirBuilderExt,net::{UnixListener,UnixStream}};
use std::path::{Path,PathBuf};
use std::sync::{Arc,atomic::{AtomicBool,AtomicU64,Ordering}};
use std::thread::{self,JoinHandle};
use std::time::{Duration,Instant};
use super::contract::LIMIT;

static SERIAL:AtomicU64=AtomicU64::new(0);
const OUTER:Duration=Duration::from_secs(3);
const IO_LIMIT:Duration=Duration::from_millis(600);
const HEADER_LIMIT:usize=16384;

#[derive(Clone, Debug)]
pub struct Reply {
    pub status:u16, pub declared:Option<usize>, pub fragments:Vec<Vec<u8>>,
    pub location:Option<String>, pub delay_ms:u64, pub fragment_delay_ms:u64, pub close_without_response:bool,
}
impl Reply {
    pub fn normal(body:Vec<u8>)->Self {
        Self{status:200,declared:Some(body.len()),fragments:vec![body],location:None,
            delay_ms:0,fragment_delay_ms:0,close_without_response:false}
    }
}
#[derive(Debug,Clone)]
pub struct Captured {
    pub method:String, pub path:String, pub version:String, pub body:Vec<u8>,
    pub raw_head:Vec<u8>,
}
/// A fixture error is not an expected product rejection.
#[derive(Debug)]
pub struct ServerLog {
    pub requests:Vec<Captured>, pub errors:Vec<String>, pub response_write_errors:usize,
    /// Actual bytes accepted by each socket write, including HTTP headers.
    pub response_bytes:Vec<Vec<u8>>,
    /// Actual accepted write offsets and times, per response, in call order.
    pub writes:Vec<Vec<AcceptedWrite>>,
}
#[derive(Debug)]
pub struct AcceptedWrite { pub at_ms:u128, pub offset:usize, pub bytes:Vec<u8> }
pub struct Server {
    dir:PathBuf, path:PathBuf, stop:Arc<AtomicBool>, worker:Option<JoinHandle<ServerLog>>,
}

/// Receive the exact HTTP/1 request line and content-length body. The fixed mock
/// protocol uses length-framed requests; unsupported framing is a fixture
/// mismatch, not a successful product test. No unbounded allocations.
fn read_request(stream:&mut UnixStream)->io::Result<Captured> {
    stream.set_read_timeout(Some(IO_LIMIT))?;
    stream.set_write_timeout(Some(IO_LIMIT))?;
    let deadline=Instant::now()+IO_LIMIT;
    let mut head=Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        if head.len()>=HEADER_LIMIT || Instant::now()>=deadline {
            return Err(io::Error::other("header bound/deadline"));
        }
        let mut b=[0u8;1];
        stream.read_exact(&mut b)?;head.push(b[0]);
    }
    let text=std::str::from_utf8(&head).map_err(io::Error::other)?;
    let mut lines=text.split("\r\n");
    let mut words=lines.next().unwrap_or("").split_whitespace();
    let method=words.next().ok_or_else(||io::Error::other("method"))?.to_owned();
    let path=words.next().ok_or_else(||io::Error::other("path"))?.to_owned();
    let version=words.next().ok_or_else(||io::Error::other("version"))?.to_owned();
    if words.next().is_some() {return Err(io::Error::other("request line"));}
    let mut length=None;
    for line in lines.filter(|s|!s.is_empty()) {
        let (k,v)=line.split_once(':').ok_or_else(||io::Error::other("header"))?;
        if k.eq_ignore_ascii_case("content-length") {
            if length.is_some(){return Err(io::Error::other("duplicate length"));}
            length=Some(v.trim().parse::<usize>().map_err(io::Error::other)?);
        }
        if k.eq_ignore_ascii_case("transfer-encoding"){return Err(io::Error::other("unsupported request framing"));}
    }
    let n=length.unwrap_or(0);
    if n>LIMIT {return Err(io::Error::other("request body bound"));}
    let mut body=vec![0;n];let mut off=0;
    while off<n {
        if Instant::now()>=deadline{return Err(io::Error::other("body deadline"));}
        let k=stream.read(&mut body[off..])?;
        if k==0 {return Err(io::Error::other("truncated request"));}
        off+=k;
    }
    Ok(Captured{method,path,version,body,raw_head:head})
}
/// Absolute bounded write; using nonblocking writes avoids an unbounded
/// write_all when a slow client drains only small amounts.
fn write_bounded(stream:&mut UnixStream,bytes:&[u8],deadline:Instant,stop:&AtomicBool,actual:&mut Vec<u8>,writes:&mut Vec<AcceptedWrite>,origin:Instant)->io::Result<()> {
    let mut off=0;
    while off<bytes.len() {
        if Instant::now()>=deadline || stop.load(Ordering::Acquire) {return Err(io::Error::other("response write cutoff"));}
        match stream.write(&bytes[off..]) {
            Ok(0)=>return Err(io::Error::other("response write zero")),
            Ok(n)=>{writes.push(AcceptedWrite{at_ms:origin.elapsed().as_millis(),offset:actual.len(),bytes:bytes[off..off+n].to_vec()});actual.extend_from_slice(&bytes[off..off+n]);off+=n;},
            Err(e) if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(2)),
            Err(e)=>return Err(e),
        }
    }
    Ok(())
}
fn respond(stream:&mut UnixStream,reply:&Reply,stop:&AtomicBool,actual:&mut Vec<u8>,writes:&mut Vec<AcceptedWrite>,origin:Instant)->io::Result<()> {
    let until=Instant::now()+Duration::from_millis(reply.delay_ms);
    while Instant::now()<until {
        if stop.load(Ordering::Acquire){return Ok(());}
        thread::sleep(Duration::from_millis(2));
    }
    if reply.close_without_response{return Ok(());}
    // Content-Length, or connection close framing if omitted.
    let mut head=format!("HTTP/1.1 {} fixture\r\nConnection: close\r\nContent-Type: application/json\r\n",reply.status);
    if let Some(n)=reply.declared {head.push_str(&format!("Content-Length: {n}\r\n"));}
    if let Some(location)=&reply.location {head.push_str(&format!("Location: {location}\r\n"));}
    head.push_str("\r\n");stream.set_nonblocking(true)?;
    let deadline=Instant::now()+IO_LIMIT;
    write_bounded(stream,head.as_bytes(),deadline,stop,actual,writes,origin)?;
    for (i,fragment) in reply.fragments.iter().enumerate() {
        if i>0 {thread::sleep(Duration::from_millis(reply.fragment_delay_ms));}
        write_bounded(stream,fragment,deadline,stop,actual,writes,origin)?;
    }
    Ok(())
}
impl Server {
    /// Bind only a generated, 0700, non-existing directory. No externally
    /// supplied location. Refuse rather than delete an existing path.
    pub fn start(replies:Vec<Reply>)->io::Result<Self>{
        if replies.is_empty() || replies.iter().any(|r|r.delay_ms>1000 || r.fragment_delay_ms>10 || r.fragments.len()>64 || r.fragments.iter().map(Vec::len).sum::<usize>()>4*LIMIT) {
            return Err(io::Error::other("invalid wire fixture"));
        }
        let id=SERIAL.fetch_add(1,Ordering::Relaxed);
        let dir=std::env::temp_dir().join(format!("scl-i03-{}-{id}",std::process::id()));
        DirBuilder::new().mode(0o700).create(&dir)?;
        let path=dir.join("s.sock");
        let listener=match UnixListener::bind(&path){
            Ok(l)=>l,Err(e)=>{let _=fs::remove_dir(&dir);return Err(e);}
        };
        if let Err(e)=listener.set_nonblocking(true) {
            drop(listener);let _=fs::remove_file(&path);let _=fs::remove_dir(&dir);return Err(e);
        }
        let stop=Arc::new(AtomicBool::new(false));
        let worker_stop=stop.clone();
        let worker=thread::spawn(move||{
            let origin=Instant::now();let deadline=origin+OUTER;
            let mut log=ServerLog{requests:vec![],errors:vec![],response_write_errors:0,response_bytes:vec![],writes:vec![]};
            // After client returns, drain already queued attempts rather than
            // silently accepting a retry. The outer bound is always enforced.
            let mut stopping=None;
            while Instant::now()<deadline {
                if worker_stop.load(Ordering::Acquire) {
                    let end=stopping.get_or_insert_with(||Instant::now()+Duration::from_millis(25));
                    if Instant::now()>=*end {break;}
                }
                match listener.accept() {
                    Ok((mut stream,_))=>{
                        match read_request(&mut stream) {
                            Ok(req)=>{
                                let i=log.requests.len();log.requests.push(req);
                                log.response_bytes.push(vec![]);log.writes.push(vec![]);
                                if let Some(reply)=replies.get(i) {
                                    if respond(&mut stream,reply,&worker_stop,&mut log.response_bytes[i],&mut log.writes[i],origin).is_err(){log.response_write_errors+=1;}
                                } else {
                                    log.errors.push("unexpected extra request".into());
                                    let _=stream.set_nonblocking(true);
                                    let _=write_bounded(&mut stream,b"HTTP/1.1 500 fixture\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",Instant::now()+IO_LIMIT,&worker_stop,&mut log.response_bytes[i],&mut log.writes[i],origin);
                                }
                            }
                            Err(e)=>log.errors.push(e.to_string()),
                        }
                    }
                    Err(e) if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(2)),
                    Err(e)=>{log.errors.push(e.to_string());break;}
                }
            }
            log
        });
        Ok(Self{dir,path,stop,worker:Some(worker)})
    }
    pub fn path(&self)->&Path {&self.path}
    /// Completes bounded worker shutdown and removes only the owned socket
    /// and directory. Test caller may then inspect captured real requests.
    pub fn finish(mut self)->ServerLog {
        self.stop.store(true,Ordering::Release);
        self.worker.take().expect("fixture worker").join().expect("fixture panic")
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true,Ordering::Release);
        if let Some(worker)=self.worker.take() {let _=worker.join();}
        let _=fs::remove_file(&self.path);
        let _=fs::remove_dir(&self.dir);
    }
}
