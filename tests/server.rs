//! `serve`: a real server on 127.0.0.1, asked with `std::net` like a browser
//! or curl would, with good requests and bad ones.

mod common;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use common::{fails, ok};

/// A server started by a program: its process, and the address it listens on.
struct Server {
    child: Child,
    address: String,
    /// What the server wrote on the error output after its address.
    log: std::sync::mpsc::Receiver<String>,
}

impl Server {
    fn start(code: &str) -> Server {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
            .args(["-e", code])
            .env("RYTHME_LANG", "en")
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut err = BufReader::new(child.stderr.take().unwrap());
        let mut first = String::new();
        err.read_line(&mut first).unwrap();
        let address = first
            .strip_prefix("Serving on http://")
            .and_then(|r| r.strip_suffix(" (Ctrl-C to stop)\n"))
            .unwrap_or_else(|| panic!("{first}"))
            .to_string();
        let (send, log) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in err.lines().map_while(Result::ok) {
                let _ = send.send(line);
            }
        });
        Server { child, address, log }
    }

    /// Sends these bytes, then reads the whole answer.
    fn ask(&self, request: &[u8]) -> String {
        let mut s = TcpStream::connect(&self.address).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        s.write_all(request).unwrap();
        let mut answer = Vec::new();
        let _ = s.read_to_end(&mut answer);
        String::from_utf8_lossy(&answer).into_owned()
    }

    fn get(&self, target: &str) -> String {
        self.ask(format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes())
    }

    /// The next line written on the error output.
    fn logged(&self) -> String {
        self.log.recv_timeout(Duration::from_secs(20)).unwrap()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

const APP: &str = r#"fn answer(r) =
  match r.path
    "/" -> "Hello!"
    "/show" -> to_json(r)
    "/page" -> "<p>hi</p>"
    "/teapot" -> {status: 418 headers: {"x-kind": "tea" "content-type": "text/x-tea"} body: "short and stout"}
    "/empty" -> {status: 204}
    "/accents" -> "café 日本"
    "/crash" -> 1 / 0
    "/wrong" -> 42
    "/field" -> {stauts: 404}
    _ -> {status: 404 body: "Nothing at {r.path}"}
  end
print(serve(0 answer))"#;

#[test]
fn answers_real_requests() {
    let s = Server::start(APP);
    let a = s.get("/");
    assert_eq!(a, "HTTP/1.1 200 OK\r\ncontent-type: text/plain; charset=utf-8\r\ncontent-length: 6\r\nconnection: close\r\n\r\nHello!");
    assert_eq!(s.logged(), "GET / 200");
    let a = s.ask(b"POST /show?name=Ada&city=S%C3%A3o+Paulo&flag HTTP/1.1\r\nHost: x\r\nX-Two: a\r\nx-two: b\r\nContent-Length: 11\r\n\r\nhello world");
    assert!(a.starts_with("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n"), "{a}");
    assert!(
        a.ends_with(r#"{"method": "POST", "path": "/show", "query": {"city": "São Paulo", "flag": "", "name": "Ada"}, "headers": {"content-length": "11", "host": "x", "x-two": "a, b"}, "body": "hello world"}"#),
        "{a}"
    );
    assert!(s.get("/page").contains("content-type: text/html; charset=utf-8\r\n"));
    let a = s.get("/teapot");
    assert!(a.starts_with("HTTP/1.1 418 I'm a teapot\r\nx-kind: tea\r\ncontent-type: text/x-tea\r\ncontent-length: 15\r\n"), "{a}");
    assert!(a.ends_with("\r\n\r\nshort and stout"));
    assert!(s.get("/empty").starts_with("HTTP/1.1 204 No Content\r\n"));
    let a = s.get("/accents");
    assert!(a.contains("content-length: 12\r\n") && a.ends_with("café 日本"), "{a}");
    let a = s.get("/a%20b/c");
    assert!(a.starts_with("HTTP/1.1 404 Not Found") && a.ends_with("Nothing at /a b/c"), "{a}");
    // HEAD: the headers of GET, without the body.
    let a = s.ask(b"HEAD / HTTP/1.0\r\n\r\n");
    assert!(a.ends_with("content-length: 6\r\nconnection: close\r\n\r\n"), "{a}");
    // A body announced with Expect: 100-continue, sent after the server says to go on.
    let mut c = TcpStream::connect(&s.address).unwrap();
    c.write_all(b"PUT /show HTTP/1.1\r\nContent-Length: 4\r\nExpect: 100-continue\r\n\r\n").unwrap();
    let mut buf = [0u8; 25];
    c.read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"HTTP/1.1 100 Continue\r\n\r\n");
    c.write_all(b"ping").unwrap();
    let mut rest = String::new();
    c.read_to_string(&mut rest).unwrap();
    assert!(rest.contains(r#""body": "ping""#), "{rest}");
}

#[test]
fn bad_requests_get_an_error_and_the_server_goes_on() {
    let s = Server::start(APP);
    let cases: &[(&[u8], &str)] = &[
        (b"hello\r\n\r\n", "400 Bad Request"),
        (b"GET / HTTP/1.1 extra\r\n\r\n", "400 Bad Request"),
        (b"GET relative HTTP/1.1\r\n\r\n", "400 Bad Request"),
        (b"GET / HTTP/3\r\n\r\n", "505 HTTP Version Not Supported"),
        (b"GET / HTTP/1.1\r\nno colon here\r\n\r\n", "400 Bad Request"),
        (b"GET /\xff\xfe HTTP/1.1\r\n\r\n", "400 Bad Request"),
        (b"\0\0\0\0\r\n\r\n", "400 Bad Request"),
        (b"POST / HTTP/1.1\r\nContent-Length: lots\r\n\r\n", "400 Bad Request"),
        (b"POST / HTTP/1.1\r\nContent-Length: 999999999999\r\n\r\n", "413 Content Too Large"),
        (b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nping\r\n0\r\n\r\n", "411 Length Required"),
        (b"POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\nshort", "400 Bad Request"),
    ];
    for (request, status) in cases {
        let mut c = TcpStream::connect(&s.address).unwrap();
        c.write_all(request).unwrap();
        // The client has said everything: the server sees the end of what it sends.
        c.shutdown(std::net::Shutdown::Write).unwrap();
        let mut a = String::new();
        c.read_to_string(&mut a).unwrap();
        assert!(a.starts_with(&format!("HTTP/1.1 {status}\r\n")), "{:?}: {a}", String::from_utf8_lossy(request));
        assert_eq!(s.logged(), *status);
    }
    // A head too large.
    let mut c = TcpStream::connect(&s.address).unwrap();
    let big = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(100_000));
    let _ = c.write_all(big.as_bytes());
    let mut a = Vec::new();
    let _ = c.read_to_end(&mut a);
    assert!(String::from_utf8_lossy(&a).starts_with("HTTP/1.1 431 "), "{}", String::from_utf8_lossy(&a));
    assert_eq!(s.logged(), "431 Request Header Fields Too Large");
    // A client that connects and leaves without a word.
    drop(TcpStream::connect(&s.address).unwrap());
    // The server still answers.
    assert!(s.get("/").ends_with("Hello!"));
    assert_eq!(s.logged(), "GET / 200");
}

#[test]
fn a_mistake_in_the_handler_answers_500_and_stops_the_program() {
    for (path, message) in [
        ("/crash", "error[E008]: division by zero"),
        ("/wrong", "the function given to `serve` must return a text or a record {status headers body}, but it returned Int 42"),
        ("/field", "a response has the fields `status`, `headers` and `body`, not `stauts`"),
    ] {
        let mut s = Server::start(APP);
        let a = s.get(path);
        assert!(a.starts_with("HTTP/1.1 500 Internal Server Error\r\n"), "{a}");
        let status = s.child.wait().unwrap();
        assert_eq!(status.code(), Some(1));
        assert_eq!(s.logged(), format!("GET {path} 500"));
        let rest: Vec<String> = s.log.iter().collect();
        assert!(rest.join("\n").contains(message), "{rest:?}");
    }
}

#[test]
fn a_port_already_used_gives_err() {
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    ok(
        &format!("match serve({port} fn(r) = \"hi\")\n  Ok(_) -> print(\"served\")\n  Err(e) -> print(e)\nend"),
        &format!("127.0.0.1:{port} is already used by another program: choose another port, or stop that program"),
    );
    let r = common::rythme(&["-e", "print(serve(\"nowhere:80:12\" fn(r) = \"hi\"))"]);
    assert!(r.stdout.starts_with("Err(\"cannot listen on nowhere:80:12: "), "{}", r.stdout);
}

#[test]
fn wrong_arguments() {
    fails("serve(70000 fn(r) = r)", "E023");
    fails("serve(-1 fn(r) = r)", "E023");
    fails("serve([8080] fn(r) = r)", "E005");
    fails("serve(8080 5)", "E005");
    fails("serve(8080 fn(a b) = a)", "E004");
    let out = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .args(["-e", "print(serve(0 fn(r) = \"hi\"))"])
        .env("RYTHME_SANDBOX", "1")
        .env("RYTHME_LANG", "en")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("not available in the sandbox"));
}

#[test]
fn the_example_server_answers() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/server.ry");
    // A free port, given back just before the example takes it.
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .args([path.to_str().unwrap(), &port.to_string()])
        .env("RYTHME_LANG", "en")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut err = BufReader::new(child.stderr.take().unwrap());
    let mut first = String::new();
    err.read_line(&mut first).unwrap();
    assert_eq!(first, format!("Serving on http://127.0.0.1:{port} (Ctrl-C to stop)\n"));
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.write_all(b"GET /words?text=to+be+or+not+to+be HTTP/1.1\r\n\r\n").unwrap();
    let mut a = String::new();
    c.read_to_string(&mut a).unwrap();
    let _ = child.kill();
    let _ = child.wait();
    assert!(a.ends_with(r#"{"be": 2, "not": 1, "or": 1, "to": 2}"#), "{a}");
}

#[test]
fn the_help_topic() {
    let r = common::rythme(&["help", "server"]);
    assert!(r.stdout.starts_with("A SMALL WEB SERVER"), "{}", r.stdout);
    let r = common::rythme(&["--lang", "fr", "help", "http"]);
    assert!(r.stdout.starts_with("UN PETIT SERVEUR WEB"), "{}", r.stdout);
}
