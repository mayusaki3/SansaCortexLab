//! RT-P03: isolated dependency API tests; not product Runtime code.

#[cfg(test)]
mod tests {
    use reqwest::blocking::{Client, Response};
    use serde::{Deserialize, Serialize};
    use sha2::{Digest, Sha256};
    use std::{
        fs::{self, DirBuilder},
        io::{self, Cursor, Read, Write},
        os::unix::{fs::DirBuilderExt, net::{UnixListener, UnixStream}},
        path::{Path, PathBuf},
        sync::atomic::{AtomicU64, Ordering},
        thread,
        time::{Duration, Instant},
    };

    const LIMIT: usize = 256 * 1024;
    static NEXT_SOCKET: AtomicU64 = AtomicU64::new(0);

    /// Only the required fields of the synthetic response; extra keys are allowed.
    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Fixture {
        model: String,
        content: String,
        truncated: bool,
    }

    /// Check the byte bound, UTF-8 and object shape before typed decoding.
    /// A direct typed decode rejects missing, duplicate and wrong-type required keys.
    fn parse(bytes: &[u8]) -> Result<Fixture, String> {
        if bytes.len() > LIMIT {
            return Err("size".into());
        }
        let input = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        if !input.trim_start().starts_with('{') {
            return Err("not object".into());
        }
        serde_json::from_str(input).map_err(|e| e.to_string())
    }

    /// Read at most one byte beyond the limit, including chunked responses.
    /// Incomplete or oversized bodies are not accepted.
    fn bounded_read(reader: impl Read) -> io::Result<Vec<u8>> {
        let mut body = Vec::new();
        reader.take((LIMIT + 1) as u64).read_to_end(&mut body)?;
        if body.len() > LIMIT {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "body exceeds limit"));
        }
        Ok(body)
    }

    /// SHA-256 of a bounded-chunk reader; no whole-file buffering.
    fn digest(mut reader: impl Read, chunk: usize) -> io::Result<String> {
        let mut hasher = Sha256::new();
        let mut bytes = vec![0; chunk];
        loop {
            let n = reader.read(&mut bytes)?;
            if n == 0 {
                break;
            }
            hasher.update(&bytes[..n]);
        }
        Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }

    /// Private test directory, deleted after the server and client terminate.
    struct SocketDir(PathBuf);
    impl SocketDir {
        fn new() -> Self {
            let id = NEXT_SOCKET.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("scl-p03-{}-{id}", std::process::id()));
            DirBuilder::new().mode(0o700).create(&dir).expect("private socket directory");
            Self(dir)
        }
    }
    impl Drop for SocketDir {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("remove socket directory");
        }
    }

    /// Construct the exact minimal-feature client using only a local socket.
    fn client(path: &Path, timeout: Duration) -> Client {
        Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .http1_only()
            .unix_socket(path.to_path_buf())
            .timeout(timeout)
            .build()
            .expect("fixed reqwest client")
    }

    /// Finite listener wait. None means the observation window expired.
    fn accept(listener: &UnixListener, duration: Duration) -> Option<UnixStream> {
        let end = Instant::now() + duration;
        loop {
            match listener.accept() {
                Ok((socket, _)) => return Some(socket),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    if Instant::now() >= end { return None; }
                    thread::sleep(Duration::from_millis(5));
                }
                Err(e) => panic!("accept: {e}"),
            }
        }
    }

    /// Only parses the expected synthetic HTTP/1 request, not a product HTTP parser.
    /// Reads header/body with explicit bounds and checks exact request line and body.
    fn check_request(socket: &mut UnixStream, line: &str, expected: &[u8]) {
        socket.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        socket.set_write_timeout(Some(Duration::from_secs(3))).unwrap();
        let mut header = Vec::new();
        while !header.ends_with(b"\r\n\r\n") {
            assert!(header.len() < 16 * 1024, "header limit");
            let mut byte = [0u8];
            socket.read_exact(&mut byte).unwrap();
            header.push(byte[0]);
        }
        let header = std::str::from_utf8(&header).unwrap();
        assert_eq!(header.lines().next(), Some(line));
        let length = header.lines().filter_map(|line| line.split_once(':'))
            .find(|(key, _)| key.eq_ignore_ascii_case("content-length"))
            .map(|(_, value)| value.trim().parse::<usize>().unwrap()).unwrap_or(0);
        assert_eq!(length, expected.len());
        let mut body = vec![0; length];
        socket.read_exact(&mut body).unwrap();
        assert_eq!(body, expected);
    }

    /// Construct a fixed mock response. Client code still uses reqwest's real parser.
    fn response(status: &str, extra: &str, declared: usize, body: &[u8]) -> Vec<u8> {
        let mut wire = format!("HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {declared}\r\n{extra}\r\n").into_bytes();
        wire.extend_from_slice(body);
        wire
    }

    /// Exercise one request against a private real UNIX socket.
    /// If watch is true, observe the listener after connection closure for any
    /// redirect or retry. All waits and I/O are finite and the server is joined.
    fn exercise<T>(
        line: &'static str, request: &'static [u8], wire: Vec<u8>,
        delay: Duration, timeout: Duration, watch: bool,
        run: impl FnOnce(Client) -> T,
    ) -> T {
        let dir = SocketDir::new();
        let path = dir.0.join("http.sock");
        let listener = UnixListener::bind(&path).unwrap();
        listener.set_nonblocking(true).unwrap();
        let server = thread::spawn(move || {
            let mut socket = accept(&listener, Duration::from_secs(5)).expect("client connected");
            check_request(&mut socket, line, request);
            if !delay.is_zero() {
                thread::sleep(delay);
            }
            if !wire.is_empty() {
                socket.write_all(&wire).expect("write fixture response");
            }
            drop(socket);
            if watch {
                assert!(accept(&listener, Duration::from_millis(350)).is_none(),
                        "unexpected additional connection");
            }
        });
        let result = run(client(&path, timeout));
        server.join().expect("fixture server completed");
        result
    }

    const NORMAL: Duration = Duration::from_secs(3);
    const ZERO: Duration = Duration::ZERO;
    const GET: &str = "GET /health HTTP/1.1";
    const URL: &str = "http://localhost/health";

    /// GET helper for the fixed health URI.
    fn get(client: Client) -> reqwest::Result<Response> {
        client.get(URL).send()
    }

    // RT-P03-API-01: Typed roundtrip, UTF-8 and unknown supplementary field.
    #[test]
    fn rt_p03_api_01_json_roundtrip() {
        let value = Fixture { model: "m".into(), content: "行灯".into(), truncated: false };
        assert_eq!(parse(&serde_json::to_vec(&value).unwrap()).unwrap(), value);
        assert_eq!(parse(r#"{"model":"m","content":"行灯","truncated":false,"extra":1}"#.as_bytes()).unwrap(), value);
    }

    // RT-P03-API-02: Missing required field.
    #[test]
    fn rt_p03_api_02_missing() {
        assert!(parse(br#"{"model":"m","content":"x"}"#).is_err());
    }

    // RT-P03-API-03: Duplicate required field.
    #[test]
    fn rt_p03_api_03_duplicate() {
        assert!(parse(br#"{"model":"m","content":"x","content":"y","truncated":false}"#).is_err());
    }

    // RT-P03-API-04: Wrong type and null.
    #[test]
    fn rt_p03_api_04_wrong_type() {
        for body in [br#"{"model":"m","content":3,"truncated":false}"#.as_slice(),
                     br#"{"model":"m","content":null,"truncated":false}"#] {
            assert!(parse(body).is_err());
        }
    }

    // RT-P03-API-05: Syntax, object shape and trailing object.
    #[test]
    fn rt_p03_api_05_bad_json() {
        for body in [br#"{"model":"m""#.as_slice(), br#"["m","x",false]"#,
                     br#"{"model":"m","content":"x","truncated":false}{}"#] {
            assert!(parse(body).is_err());
        }
    }

    // RT-P03-API-06: Invalid UTF-8.
    #[test]
    fn rt_p03_api_06_bad_utf8() {
        assert!(parse(b"{\"model\":\"m\",\"content\":\"\xff\",\"truncated\":false}").is_err());
    }

    // RT-P03-API-07: Exact JSON byte boundary and one byte above.
    #[test]
    fn rt_p03_api_07_json_limit() {
        let mut body = br#"{"model":"m","content":"x","truncated":false}"#.to_vec();
        body.resize(LIMIT, b' ');
        assert_eq!(parse(&body).unwrap().content, "x");
        body.push(b' ');
        assert!(parse(&body).is_err());
    }

    // RT-P03-API-08: FIPS SHA-256 known digests, including split reads.
    #[test]
    fn rt_p03_api_08_sha256() {
        assert_eq!(digest(Cursor::new(b""), 4).unwrap(),
                   "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        for chunk in [1, 2, 3, 8] {
            assert_eq!(digest(Cursor::new(b"abc"), chunk).unwrap(),
                       "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        }
    }

    // RT-P03-API-09: Real socket GET, HTTP/1.1.
    #[test]
    fn rt_p03_api_09_get() {
        exercise(GET, b"", response("200 OK", "", 2, b"ok"), ZERO, NORMAL, false, |c| {
            let r = get(c).unwrap();
            assert_eq!(r.status(), 200);
            assert_eq!(r.version(), reqwest::Version::HTTP_11);
            assert_eq!(bounded_read(r).unwrap(), b"ok");
        });
    }

    // RT-P03-API-10: Fixed POST path and JSON wire body.
    #[test]
    fn rt_p03_api_10_post() {
        const BODY: &[u8] = br#"{"prompt":"fixture"}"#;
        exercise("POST /completion HTTP/1.1", BODY,
            response("200 OK", "", 2, b"ok"), ZERO, NORMAL, false, |c| {
                let r = c.post("http://localhost/completion")
                    .header("content-type", "application/json").body(BODY.to_vec()).send().unwrap();
                assert_eq!(r.status(), 200);
                assert_eq!(r.version(), reqwest::Version::HTTP_11);
                assert_eq!(bounded_read(r).unwrap(), b"ok");
            });
    }

    // RT-P03-API-11: Redirect not followed.
    #[test]
    fn rt_p03_api_11_no_redirect() {
        exercise(GET, b"", response("302 Found", "Location: http://localhost/other\r\n", 0, b""),
            ZERO, NORMAL, true, |c| assert_eq!(get(c).unwrap().status(), 302));
    }

    // RT-P03-API-12: 503 must not be retried.
    #[test]
    fn rt_p03_api_12_no_retry_status() {
        exercise(GET, b"", response("503 Service Unavailable", "", 0, b""),
            ZERO, NORMAL, true, |c| assert_eq!(get(c).unwrap().status(), 503));
    }

    // RT-P03-API-13: Connection closes without response; no retry.
    #[test]
    fn rt_p03_api_13_no_retry_eof() {
        exercise(GET, b"", vec![], ZERO, NORMAL, true, |c| assert!(get(c).is_err()));
    }

    // RT-P03-API-14: Accepted request but no response before timeout.
    #[test]
    fn rt_p03_api_14_timeout() {
        exercise(GET, b"", vec![], Duration::from_millis(1200), Duration::from_millis(350),
            false, |c| assert!(get(c).unwrap_err().is_timeout()));
    }

    // RT-P03-API-15: Content-Length boundary using a bounded read.
    #[test]
    fn rt_p03_api_15_http_limit() {
        for length in [LIMIT, LIMIT + 1] {
            let body = vec![b'x'; length];
            exercise(GET, b"", response("200 OK", "", length, &body), ZERO, NORMAL, false, |c| {
                let answer = bounded_read(get(c).unwrap());
                if length == LIMIT {
                    assert_eq!(answer.unwrap().len(), LIMIT);
                } else {
                    assert_eq!(answer.unwrap_err().kind(), io::ErrorKind::InvalidData);
                }
            });
        }
    }

    // RT-P03-API-16: Chunked body exceeds the bound without Content-Length.
    #[test]
    fn rt_p03_api_16_chunked_limit() {
        let mut wire = format!("HTTP/1.1 200 OK\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n", LIMIT + 1).into_bytes();
        wire.extend(vec![b'x'; LIMIT + 1]);
        wire.extend_from_slice(b"\r\n0\r\n\r\n");
        exercise(GET, b"", wire, ZERO, NORMAL, false, |c| {
            assert_eq!(bounded_read(get(c).unwrap()).unwrap_err().kind(), io::ErrorKind::InvalidData);
        });
    }

    // RT-P03-API-17: Incomplete body must not become a valid response.
    #[test]
    fn rt_p03_api_17_truncated_body() {
        exercise(GET, b"", response("200 OK", "", 10, b"short"), ZERO, NORMAL, false, |c| {
            assert!(bounded_read(get(c).unwrap()).is_err());
        });
    }
}
