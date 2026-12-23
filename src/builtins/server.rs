//! A small web server: `serve(port handler)` answers each request made to
//! the port with what the function `handler` gives for it. The request is a
//! record `{method path query headers body}`, the answer a text or a record
//! `{status headers body}`: the handler is an ordinary function, which a test
//! can call without any server.
//!
//! HTTP/1.1 over `std::net`, one request at a time and one request per
//! connection (`connection: close`): enough to learn, to make a small tool or
//! a demonstration, not for many users at once. What a client sends is
//! never trusted: a request that is not valid HTTP, too large or too slow gets
//! an answer with its error code (400, 408, 411, 413, 431, 505), and the server
//! goes on. A mistake in the handler stops the program, like everywhere in
//! Rythme, after answering 500. Ctrl-C stops the server.

use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use super::terminal::{browser, sandbox};
use super::*;

/// The largest head of a request (its first line and its headers), in bytes.
const MAX_HEAD: usize = 64 * 1024;
/// The largest body of a request, in bytes.
const MAX_BODY: usize = 10 * 1024 * 1024;
/// How long a client may take to send its request, or to read the answer.
const PATIENCE: Duration = Duration::from_secs(10);

pub(super) fn serve(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    crate::io::show_held();
    let address = match &a[0] {
        Value::Int(p) if (0..=65535).contains(p) => format!("127.0.0.1:{p}"),
        Value::Int(p) => {
            return Err(invalid(t!("a port goes from 0 to 65535, not {p}", "un port va de 0 à 65535, pas {p}"), span));
        }
        Value::Text(s) => s.to_string(),
        v => {
            let got = v.describe();
            return Err(Diagnostic::error(
                "E005",
                t!(
                    "`serve` needs a port, like 8080, or an address, like \"0.0.0.0:8080\", not {got}",
                    "`serve` a besoin d'un port, comme 8080, ou d'une adresse, comme \"0.0.0.0:8080\", pas {got}"
                ),
            )
            .at(span)
            .help(usage("serve"))
            .boxed());
        }
    };
    let handler = func(a, 1, "serve", span)?;
    given_arity("serve", &handler, 1, span)?;
    if cfg!(target_arch = "wasm32") {
        return Ok(it.err(text_value(browser("serve"))));
    }
    if it.sandboxed {
        return Ok(it.err(text_value(sandbox("serve"))));
    }
    let listener = match TcpListener::bind(&address) {
        Ok(l) => l,
        Err(e) => return Ok(it.err(text_value(bind_message(&e, &address)))),
    };
    let at = listener.local_addr().map_or(address, |a| a.to_string());
    crate::io::err_line(&t!("Serving on http://{at} (Ctrl-C to stop)", "Serveur sur http://{at} (Ctrl-C pour arrêter)"));
    for stream in listener.incoming() {
        // A connection that failed before it was accepted: the next one.
        let Ok(stream) = stream else { continue };
        answer(it, &handler, stream, span)?;
    }
    Ok(it.ok(Value::Unit))
}

fn bind_message(e: &std::io::Error, address: &str) -> String {
    match e.kind() {
        std::io::ErrorKind::AddrInUse => t!(
            "{address} is already used by another program: choose another port, or stop that program",
            "{address} est déjà utilisé par un autre programme : choisissez un autre port, ou arrêtez ce programme"
        ),
        std::io::ErrorKind::PermissionDenied => t!(
            "permission denied to listen on {address}: the ports below 1024 need special rights, choose one like 8080",
            "permission refusée pour écouter sur {address} : les ports en dessous de 1024 demandent des droits spéciaux, choisissez-en un comme 8080"
        ),
        _ => t!("cannot listen on {address}: {e}", "impossible d'écouter sur {address} : {e}"),
    }
}

/// A request read from a client.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Request {
    pub method: String,
    pub path: String,
    pub query: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// What went wrong with a request: the status of the answer (0: none, the
/// client left without asking anything).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Bad(pub u16);

/// Answers one connection.
fn answer(it: &mut Interp, handler: &Value, mut stream: TcpStream, span: Span) -> Fallible<()> {
    let _ = stream.set_read_timeout(Some(PATIENCE));
    let _ = stream.set_write_timeout(Some(PATIENCE));
    let request = match read_request(&mut stream) {
        Ok(r) => r,
        Err(Bad(0)) => return Ok(()),
        Err(Bad(status)) => {
            let _ = write_response(&mut stream, &plain(status), false);
            drain(&mut stream);
            crate::io::err_line(&format!("{status} {}", reason(status)));
            return Ok(());
        }
    };
    let head = request.method == "HEAD";
    let line = format!("{} {}", request.method, request.path);
    let value = request_value(request);
    let response = match call_given1(it, "serve", handler, value, span).and_then(|v| response(&v, span)) {
        Ok(r) => r,
        Err(e) => {
            let _ = write_response(&mut stream, &plain(500), false);
            crate::io::err_line(&format!("{line} 500"));
            return Err(e);
        }
    };
    let _ = write_response(&mut stream, &response, head);
    crate::io::err_line(&format!("{line} {}", response.status));
    Ok(())
}

/// The position of the end of the head (the empty line), and its length.
fn end_of_head(buf: &[u8]) -> Option<(usize, usize)> {
    let crlf = buf.windows(4).position(|w| w == b"\r\n\r\n").map(|i| (i, 4));
    let lf = buf.windows(2).position(|w| w == b"\n\n").map(|i| (i, 2));
    match (crlf, lf) {
        (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// Reads a request from `stream`.
pub(crate) fn read_request(stream: &mut (impl Read + Write)) -> Result<Request, Bad> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    let (end, sep) = loop {
        if let Some(found) = end_of_head(&buf) {
            break found;
        }
        if buf.len() > MAX_HEAD {
            return Err(Bad(431));
        }
        match stream.read(&mut chunk) {
            Ok(0) if buf.is_empty() => return Err(Bad(0)),
            Ok(0) => return Err(Bad(400)),
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                return Err(Bad(if buf.is_empty() { 0 } else { 408 }))
            }
            Err(_) => return Err(Bad(0)),
        }
    };
    if end > MAX_HEAD {
        return Err(Bad(431));
    }
    let head = std::str::from_utf8(&buf[..end]).map_err(|_| Bad(400))?;
    let mut lines = head.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l));
    let first = lines.next().unwrap_or("");
    let mut parts = first.split(' ');
    let (Some(method), Some(target), Some(version), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return Err(Bad(400));
    };
    if method.is_empty() || !method.bytes().all(|b| b.is_ascii_uppercase() || b == b'-') {
        return Err(Bad(400));
    }
    match version {
        "HTTP/1.0" | "HTTP/1.1" => {}
        v if v.starts_with("HTTP/") && v[5..].split('.').all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) => {
            return Err(Bad(505))
        }
        _ => return Err(Bad(400)),
    }
    if !target.starts_with('/') || target.bytes().any(|b| b.is_ascii_control()) {
        return Err(Bad(400));
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let path = path.split('#').next().unwrap_or(path);
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        let Some((name, value)) = line.split_once(':') else { return Err(Bad(400)) };
        if name.is_empty() || !name.bytes().all(is_token) {
            return Err(Bad(400));
        }
        let name = name.to_ascii_lowercase();
        let value = value.trim_matches([' ', '\t']).to_string();
        // A header given twice: its values, separated by commas (RFC 9110, 5.3).
        match headers.iter_mut().find(|(n, _)| *n == name) {
            Some((_, v)) => {
                v.push_str(", ");
                v.push_str(&value);
            }
            None => headers.push((name, value)),
        }
    }
    let header = |n: &str| headers.iter().find(|(h, _)| h == n).map(|(_, v)| v.as_str());
    if header("transfer-encoding").is_some() {
        return Err(Bad(411));
    }
    let length = match header("content-length") {
        None => 0,
        Some(v) => v.parse::<usize>().map_err(|_| Bad(400))?,
    };
    if length > MAX_BODY {
        return Err(Bad(413));
    }
    let mut body = buf[end + sep..].to_vec();
    if body.len() < length && header("expect").is_some_and(|v| v.eq_ignore_ascii_case("100-continue")) {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    while body.len() < length {
        match stream.read(&mut chunk) {
            Ok(0) => return Err(Bad(400)),
            Ok(n) => body.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => return Err(Bad(408)),
            Err(_) => return Err(Bad(0)),
        }
    }
    body.truncate(length);
    Ok(Request { method: method.to_string(), path: path_decode(path), query: query.to_string(), headers, body })
}

/// The characters of a header name (a "token" of RFC 9110).
fn is_token(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}

/// A path with its `%xx` decoded (`+` stays a `+` in a path).
fn path_decode(s: &str) -> String {
    let raw = s.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' && i + 2 < raw.len() && raw[i + 1].is_ascii_hexdigit() && raw[i + 2].is_ascii_hexdigit() {
            let hex = |b: u8| (b as char).to_digit(16).unwrap_or(0) as u8;
            bytes.push(hex(raw[i + 1]) * 16 + hex(raw[i + 2]));
            i += 3;
        } else {
            bytes.push(raw[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The request as a Rythme value: `{method path query headers body}`, with
/// the query and the headers as dicts of texts (names of headers in lower case).
fn request_value(r: Request) -> Value {
    let query = r
        .query
        .split('&')
        .filter(|piece| !piece.is_empty())
        .map(|piece| {
            let (name, value) = piece.split_once('=').unwrap_or((piece, ""));
            (text_value(super::web::query_decode(name)), text_value(super::web::query_decode(value)))
        })
        .collect();
    let headers = r.headers.into_iter().map(|(k, v)| (text_value(k), text_value(v))).collect();
    let mut rec = Record::new();
    rec.set(Rc::from("method"), text_value(r.method));
    rec.set(Rc::from("path"), text_value(r.path));
    rec.set(Rc::from("query"), Value::dict(query));
    rec.set(Rc::from("headers"), Value::dict(headers));
    rec.set(Rc::from("body"), text_value(String::from_utf8_lossy(&r.body).into_owned()));
    Value::Record(Rc::new(rec))
}

/// An answer to send.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// The answer of an error: its code and its name, as text.
fn plain(status: u16) -> Response {
    Response { status, headers: Vec::new(), body: format!("{status} {}\n", reason(status)) }
}

/// The answer given by the handler: a text, or a record `{status headers body}`
/// (each field may be left out: 200, no headers, an empty body).
fn response(v: &Value, span: Span) -> Fallible<Response> {
    let r = match v {
        Value::Text(s) => return Ok(Response { status: 200, headers: Vec::new(), body: s.to_string() }),
        Value::Record(r) => r,
        other => {
            let got = other.describe();
            return Err(invalid(
                t!(
                    "the function given to `serve` must return a text or a record {{status headers body}}, but it returned {got}",
                    "la fonction donnée à `serve` doit renvoyer un texte ou un enregistrement {{status headers body}}, mais elle a renvoyé {got}"
                ),
                span,
            ));
        }
    };
    let mut out = Response { status: 200, headers: Vec::new(), body: String::new() };
    for (field, value) in r.iter() {
        match &**field {
            "status" => match value {
                Value::Int(n) if (100..=599).contains(n) => out.status = *n as u16,
                other => {
                    let got = other.repr();
                    return Err(invalid(
                        t!(
                            "the status of a response is a whole number from 100 to 599, like 200 or 404, not {got}",
                            "le statut d'une réponse est un nombre entier de 100 à 599, comme 200 ou 404, pas {got}"
                        ),
                        span,
                    ));
                }
            },
            "headers" => {
                out.headers = super::http::headers(std::slice::from_ref(value), 0, "serve", span)?;
                if out.headers.iter().any(|(k, v)| k.is_empty() || !k.bytes().all(is_token) || v.chars().any(char::is_control)) {
                    return Err(invalid(
                        t!(
                            "a header of a response cannot hold a line break or a control character, and its name is a word without `:` or space",
                            "un en-tête de réponse ne peut pas contenir de retour à la ligne ni de caractère de contrôle, et son nom est un mot sans `:` ni espace"
                        ),
                        span,
                    ));
                }
            }
            "body" => match value {
                Value::Text(s) => out.body = s.to_string(),
                other => {
                    let got = other.describe();
                    return Err(invalid(
                        t!(
                            "the body of a response is a text, not {got}: `to_json(value)` or `text(value)` makes one",
                            "le corps d'une réponse est un texte, pas {got} : `to_json(valeur)` ou `text(valeur)` en fait un"
                        ),
                        span,
                    ));
                }
            },
            other => {
                return Err(invalid(
                    t!(
                        "a response has the fields `status`, `headers` and `body`, not `{other}`",
                        "une réponse a les champs `status`, `headers` et `body`, pas `{other}`"
                    ),
                    span,
                ));
            }
        }
    }
    Ok(out)
}

/// The type of a body that does not say it: HTML if it starts with `<`, JSON
/// with `{` or `[`, plain text otherwise.
fn content_type(body: &str) -> &'static str {
    match body.trim_start().chars().next() {
        Some('<') => "text/html; charset=utf-8",
        Some('{' | '[') => "application/json",
        _ => "text/plain; charset=utf-8",
    }
}

/// The bytes of an answer (without its body for `HEAD`).
pub(crate) fn response_bytes(r: &Response, head: bool) -> Vec<u8> {
    let mut out = format!("HTTP/1.1 {} {}\r\n", r.status, reason(r.status));
    let given = |name: &str| r.headers.iter().any(|(k, _)| k.eq_ignore_ascii_case(name));
    if !given("content-type") {
        out.push_str(&format!("content-type: {}\r\n", content_type(&r.body)));
    }
    for (k, v) in &r.headers {
        if !k.eq_ignore_ascii_case("content-length") && !k.eq_ignore_ascii_case("connection") {
            out.push_str(&format!("{k}: {v}\r\n"));
        }
    }
    let no_body = head || r.status < 200 || r.status == 204 || r.status == 304;
    out.push_str(&format!("content-length: {}\r\nconnection: close\r\n\r\n", if no_body && !head { 0 } else { r.body.len() }));
    let mut bytes = out.into_bytes();
    if !no_body {
        bytes.extend_from_slice(r.body.as_bytes());
    }
    bytes
}

fn write_response(stream: &mut TcpStream, r: &Response, head: bool) -> std::io::Result<()> {
    stream.write_all(&response_bytes(r, head))?;
    stream.flush()?;
    // What the client still sends is not read: close only the writing side
    // first, so that it gets the whole answer.
    let _ = stream.shutdown(std::net::Shutdown::Write);
    Ok(())
}

/// Reads a little of what the client still sends after an error, before
/// closing: closing with unread bytes would reset the connection, and the
/// client could lose the answer.
fn drain(stream: &mut TcpStream) {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let mut buf = [0u8; 8192];
    let mut left: usize = 1024 * 1024;
    while left > 0 {
        match stream.read(&mut buf) {
            Ok(n) if n > 0 => left = left.saturating_sub(n),
            _ => break,
        }
    }
}

/// The name of a status code.
fn reason(status: u16) -> &'static str {
    match status {
        100 => "Continue",
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        410 => "Gone",
        411 => "Length Required",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        418 => "I'm a teapot",
        422 => "Unprocessable Content",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        505 => "HTTP Version Not Supported",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A client that sends `input` and keeps what the server writes.
    struct Fake {
        input: std::io::Cursor<Vec<u8>>,
        written: Vec<u8>,
    }

    impl Read for Fake {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.input.read(buf)
        }
    }

    impl Write for Fake {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.written.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn parse(raw: &[u8]) -> Result<Request, Bad> {
        read_request(&mut Fake { input: std::io::Cursor::new(raw.to_vec()), written: Vec::new() })
    }

    #[test]
    fn requests() {
        let r = parse(b"GET /hello%20world?name=Ada&x=1 HTTP/1.1\r\nHost: localhost\r\nX-A: 1\r\nx-a: 2\r\n\r\n").unwrap();
        assert_eq!(r.method, "GET");
        assert_eq!(r.path, "/hello world");
        assert_eq!(r.query, "name=Ada&x=1");
        assert_eq!(r.headers, vec![("host".into(), "localhost".into()), ("x-a".into(), "1, 2".into())]);
        assert!(r.body.is_empty());
        let r = parse(b"POST /api HTTP/1.0\nContent-Length: 5\n\nhello and more").unwrap();
        assert_eq!((r.method.as_str(), r.body.as_slice()), ("POST", &b"hello"[..]));
    }

    #[test]
    fn bad_requests() {
        assert_eq!(parse(b""), Err(Bad(0)));
        assert_eq!(parse(b"GET / HTTP/1.1\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"hello\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"GET  / HTTP/1.1\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"get / HTTP/1.1\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"GET nowhere HTTP/1.1\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"GET / HTTP/2.0\r\n\r\n"), Err(Bad(505)));
        assert_eq!(parse(b"GET / FTP/1.0\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"GET / HTTP/1.1\r\nno colon\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"GET / HTTP/1.1\r\nbad name: x\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"GET /\xff HTTP/1.1\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n"), Err(Bad(400)));
        assert_eq!(parse(b"POST / HTTP/1.1\r\nContent-Length: 99999999999\r\n\r\n"), Err(Bad(413)));
        assert_eq!(parse(b"POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\nshort"), Err(Bad(400)));
        assert_eq!(parse(b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n"), Err(Bad(411)));
        let huge = [b"GET / HTTP/1.1\r\nX: ".as_slice(), &vec![b'a'; MAX_HEAD + 10]].concat();
        assert_eq!(parse(&huge), Err(Bad(431)));
    }

    #[test]
    fn expect_continue() {
        let mut fake = Fake {
            input: std::io::Cursor::new(b"PUT / HTTP/1.1\r\nContent-Length: 2\r\nExpect: 100-continue\r\n\r\nok".to_vec()),
            written: Vec::new(),
        };
        // The body is already there: no need to ask for it.
        assert_eq!(read_request(&mut fake).unwrap().body, b"ok");
        assert!(fake.written.is_empty());
        let mut fake = Fake { input: std::io::Cursor::new(b"PUT / HTTP/1.1\r\nContent-Length: 0\r\n\r\n".to_vec()), written: Vec::new() };
        assert!(read_request(&mut fake).is_ok());
    }

    #[test]
    fn responses() {
        let r = Response { status: 200, headers: Vec::new(), body: "hé".into() };
        assert_eq!(
            String::from_utf8(response_bytes(&r, false)).unwrap(),
            "HTTP/1.1 200 OK\r\ncontent-type: text/plain; charset=utf-8\r\ncontent-length: 3\r\nconnection: close\r\n\r\nhé"
        );
        assert_eq!(
            String::from_utf8(response_bytes(&r, true)).unwrap(),
            "HTTP/1.1 200 OK\r\ncontent-type: text/plain; charset=utf-8\r\ncontent-length: 3\r\nconnection: close\r\n\r\n"
        );
        let r = Response { status: 404, headers: vec![("Content-Type".into(), "text/css".into())], body: "<p>".into() };
        assert_eq!(
            String::from_utf8(response_bytes(&r, false)).unwrap(),
            "HTTP/1.1 404 Not Found\r\nContent-Type: text/css\r\ncontent-length: 3\r\nconnection: close\r\n\r\n<p>"
        );
        assert_eq!(content_type(" <html>"), "text/html; charset=utf-8");
        assert_eq!(content_type("[1]"), "application/json");
        assert_eq!(content_type(""), "text/plain; charset=utf-8");
        assert_eq!(plain(431).body, "431 Request Header Fields Too Large\n");
    }
}
