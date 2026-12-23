//! `BEHIND_PROXY`: the headers of a proxy (`X-Forwarded-*`) are
//! trusted only when it says so. The real server, started with and without it.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

struct Server {
    child: Child,
    port: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The registry in memory on a free port, with this value of `BEHIND_PROXY`.
fn start(behind_proxy: Option<&str>) -> Server {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rythme-registry"));
    cmd.env("PORT", port.to_string()).env_remove("NUAGE_URL").env_remove("SITE_URL").env_remove("BEHIND_PROXY");
    if let Some(v) = behind_proxy {
        cmd.env("BEHIND_PROXY", v);
    }
    let child = cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let server = Server { child, port };
    for _ in 0..200 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return server;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("the registry did not start");
}

impl Server {
    /// A request as a proxy passes it on, from this visitor, which wrote another address itself.
    fn request(&self, visitor: &str, method: &str, path: &str, cookie: &str, body: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: localhost:{}\r\nUser-Agent: Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0\r\n\
             X-Forwarded-Proto: https\r\nX-Forwarded-Host: packages.example.org\r\nX-Forwarded-For: 198.51.100.7, {visitor}\r\nCookie: {cookie}\r\n\
             Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.port,
            body.len()
        )
        .unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        String::from_utf8_lossy(&answer).into_owned()
    }

    /// Signs up, and gives the page of the account, which lists the session with its address.
    fn sign_up(&self) -> String {
        let form = "name=ada&email=ada%40example.com&password=a+long+password&password_confirmation=a+long+password";
        let answer = self.request("203.0.113.42", "POST", "/en/signup", "", form);
        let line = answer.lines().find(|l| l.to_ascii_lowercase().starts_with("set-cookie:"));
        let cookie = line.unwrap_or_else(|| panic!("no session: {answer}"))["set-cookie:".len()..].trim();
        assert!(cookie.contains("; Secure"), "{cookie}");
        self.request("203.0.113.42", "GET", "/en/account", cookie.split(';').next().unwrap(), "")
    }

    /// The home page, whose links for search engines have the public address.
    fn home(&self) -> String {
        self.request("203.0.113.42", "GET", "/en/", "", "")
    }

    /// Is a form of this visitor refused, with too many requests?
    fn refuses(&self, visitor: &str) -> bool {
        self.request(visitor, "POST", "/en/logout", "", "").starts_with("HTTP/1.1 429")
    }
}

#[test]
fn a_proxy_is_trusted_only_with_behind_proxy() {
    let server = start(Some("1"));
    let page = server.sign_up();
    assert!(page.contains("203.0.113.*"), "the address that the proxy added: {page}");
    assert!(!page.contains("198.51.100"), "never the one that the visitor wrote: {page}");
    assert!(server.home().contains("https://packages.example.org/en/"), "the public address, as the proxy says it");
    // The limits are for each visitor.
    assert!((0..40).any(|_| server.refuses("203.0.113.42")));
    assert!(!server.refuses("192.0.2.1"));

    for value in [None, Some("0"), Some("")] {
        let server = start(value);
        let page = server.sign_up();
        assert!(page.contains("127.0.0.*"), "{value:?}: {page}");
        assert!(!page.contains("203.0.113") && !page.contains("198.51.100"), "{value:?}: {page}");
        let home = server.home();
        assert!(
            home.contains(&format!("http://localhost:{}/en/", server.port)) && !home.contains("packages.example.org"),
            "{value:?}: {home}"
        );
        // Another address in the header is no way around the limits.
        assert!((0..40).any(|_| server.refuses("203.0.113.42")), "{value:?}");
        assert!(server.refuses("192.0.2.1"), "{value:?}");
    }
}
