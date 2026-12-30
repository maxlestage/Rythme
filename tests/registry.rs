//! The registry of packages: `rythme search`, `info`, `add`, `install`,
//! `update`, `publish`, `yank`, `login` and `logout` against a fake registry
//! served on 127.0.0.1, which speaks the API v1 of `registry/src/api.rs`.

#![cfg(unix)]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const TOKEN: &str = "rythme_good_token_1234";

#[derive(Clone)]
struct Version {
    version: String,
    archive: Vec<u8>,
    /// The checksum the registry gives (the one of `archive`, unless a test changes it).
    checksum: String,
    yanked: bool,
}

#[derive(Default)]
struct State {
    /// name → (description, versions)
    packages: BTreeMap<String, (String, Vec<Version>)>,
    /// Every request: `METHOD path`, with `auth` when it had the token.
    log: Vec<String>,
    /// An answer for every PUT, instead of publishing: (status, code, message).
    refuse: Option<(u16, &'static str, &'static str)>,
    /// Archives received by PUT.
    received: Vec<Vec<u8>>,
    /// Every request answers 503.
    down: bool,
}

type Shared = Arc<Mutex<State>>;

fn sha256(bytes: &[u8]) -> String {
    format!("sha256:{}", rythme::sha256::hex(bytes))
}

fn json_text(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn package_json(name: &str, description: &str, versions: &[Version], full: bool) -> String {
    let mut sorted: Vec<&Version> = versions.iter().collect();
    sorted.sort_by(|a, b| b.version.cmp(&a.version));
    let latest = sorted.iter().find(|v| !v.yanked).map(|v| json_text(&v.version)).unwrap_or_else(|| "null".into());
    let mut out = format!(
        "{{\"name\":{},\"description\":{},\"latest\":{latest},\"license\":\"MIT\",\"repository\":null,\"keywords\":[\"math\"],\"authors\":[\"Ada\"]",
        json_text(name),
        json_text(description)
    );
    if full {
        let list: Vec<String> = sorted
            .iter()
            .map(|v| {
                format!(
                    "{{\"version\":{},\"checksum\":{},\"published_at\":\"2026-11-30T10:00:00Z\",\"yanked\":{},\"size\":{},\"archive\":\"/api/v1/packages/{name}/{}/archive\"}}",
                    json_text(&v.version),
                    json_text(&v.checksum),
                    v.yanked,
                    v.archive.len(),
                    v.version
                )
            })
            .collect();
        out.push_str(&format!(",\"owners\":[\"ada\"],\"versions\":[{}]", list.join(",")));
    }
    out.push('}');
    out
}

fn answer(stream: &mut TcpStream, status: u16, extra: &str, body: &[u8]) {
    let _ = write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n", body.len());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn error(stream: &mut TcpStream, status: u16, code: &str, message: &str) {
    answer(
        stream,
        status,
        "Content-Type: application/json\r\n",
        format!("{{\"error\":{},\"code\":\"{code}\"}}", json_text(message)).as_bytes(),
    );
}

fn handle(mut stream: TcpStream, state: &Shared) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut request = String::new();
    if reader.read_line(&mut request).is_err() {
        return;
    }
    let mut length = 0;
    let mut auth = false;
    let mut expect = false;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        let lower = line.to_ascii_lowercase();
        if let Some(v) = lower.strip_prefix("content-length:") {
            length = v.trim().parse().unwrap_or(0);
        }
        if lower.starts_with("authorization:") && line.trim_end().ends_with(&format!("Bearer {TOKEN}")) {
            auth = true;
        }
        expect |= lower.starts_with("expect: 100-continue");
    }
    if expect {
        let _ = write!(stream, "HTTP/1.1 100 Continue\r\n\r\n");
    }
    let mut body = vec![0; length];
    let _ = reader.read_exact(&mut body);
    let mut parts = request.split_whitespace();
    let (method, target) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("/").to_string());
    let mut s = state.lock().unwrap();
    s.log.push(format!("{method} {target}{}", if auth { " auth" } else { "" }));
    if s.down {
        return error(&mut stream, 503, "unavailable", "the registry cannot reach its storage right now: try again in a moment");
    }
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    let segments: Vec<&str> = path.trim_start_matches("/api/v1/packages").split('/').filter(|p| !p.is_empty()).collect();
    match (method.as_str(), segments.as_slice()) {
        ("GET", []) => {
            let q = query.split('&').find_map(|p| p.strip_prefix("q=")).unwrap_or("").replace("%20", " ");
            let words: Vec<&str> = q.split(' ').filter(|w| !w.is_empty()).collect();
            let found: Vec<String> = s
                .packages
                .iter()
                .filter(|(name, (description, _))| words.iter().all(|w| name.contains(w) || description.to_lowercase().contains(w)))
                .map(|(name, (description, versions))| package_json(name, description, versions, false))
                .collect();
            let body = format!("{{\"query\":{},\"count\":{},\"packages\":[{}]}}", json_text(&q), found.len(), found.join(","));
            answer(&mut stream, 200, "Content-Type: application/json\r\n", body.as_bytes());
        }
        ("GET", [name]) => match s.packages.get(*name) {
            Some((description, versions)) => {
                let body = package_json(name, description, versions, true);
                answer(&mut stream, 200, "Content-Type: application/json\r\n", body.as_bytes());
            }
            None => error(&mut stream, 404, "not_found", &format!("no package `{name}`")),
        },
        // The archive: a redirection to a signed link, as the real registry does, then the bytes.
        ("GET", [name, version, "archive"]) => {
            let found = s.packages.get(*name).and_then(|(_, vs)| vs.iter().find(|v| v.version == *version));
            match found {
                Some(_) => answer(&mut stream, 307, &format!("Location: /files/{name}/{version}\r\n"), b""),
                None => error(&mut stream, 404, "not_found", "no version"),
            }
        }
        ("GET", ["files", name, version]) => {
            let found = s.packages.get(*name).and_then(|(_, vs)| vs.iter().find(|v| v.version == *version));
            match found {
                Some(v) => answer(&mut stream, 200, "Content-Type: application/gzip\r\n", &v.archive.clone()),
                None => error(&mut stream, 404, "not_found", "no file"),
            }
        }
        ("PUT", [name, version]) => {
            if !auth {
                return error(&mut stream, 401, "unauthorized", "this API token is not valid, or it was revoked");
            }
            if let Some((status, code, message)) = s.refuse {
                return error(&mut stream, status, code, message);
            }
            if s.packages.get(*name).is_some_and(|(_, vs)| vs.iter().any(|v| v.version == *version)) {
                return error(&mut stream, 409, "version_exists", "already published, and a published version never changes");
            }
            s.received.push(body.clone());
            let checksum = sha256(&body);
            let entry = s.packages.entry(name.to_string()).or_insert_with(|| ("Published by a test".into(), Vec::new()));
            entry.1.push(Version { version: version.to_string(), archive: body, checksum: checksum.clone(), yanked: false });
            let reply = format!(
                "{{\"name\":\"{name}\",\"version\":\"{version}\",\"checksum\":\"{checksum}\",\"url\":\"http://registry.test/en/packages/{name}\",\"message\":\"published\"}}"
            );
            answer(&mut stream, 201, "Content-Type: application/json\r\n", reply.as_bytes());
        }
        ("POST", [name, version, action @ ("yank" | "unyank")]) => {
            if !auth {
                return error(&mut stream, 401, "unauthorized", "an API token is needed");
            }
            let yank = *action == "yank";
            match s.packages.get_mut(*name).and_then(|(_, vs)| vs.iter_mut().find(|v| v.version == *version)) {
                Some(v) => {
                    v.yanked = yank;
                    let body = format!("{{\"name\":\"{name}\",\"version\":\"{version}\",\"yanked\":{yank}}}");
                    answer(&mut stream, 200, "Content-Type: application/json\r\n", body.as_bytes());
                }
                None => error(&mut stream, 404, "not_found", "no version"),
            }
        }
        _ => error(&mut stream, 404, "not_found", "no such page"),
    }
}

/// A fake registry: its address and its state.
fn serve() -> (String, Shared) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let state: Shared = Arc::new(Mutex::new(State::default()));
    let shared = state.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            handle(stream, &shared);
        }
    });
    (format!("http://{addr}"), state)
}

struct Run {
    stdout: String,
    stderr: String,
    code: i32,
}

/// A folder removed at the end of the test, with its own `RYTHME_HOME`, and a fake registry.
struct Temp {
    root: PathBuf,
    url: String,
    state: Shared,
}

impl Temp {
    fn new(name: &str) -> Temp {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rythme-registry-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (url, state) = serve();
        Temp { root: dir.canonicalize().unwrap(), url, state }
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.join(p)
    }

    fn write(&self, files: &[(&str, &str)]) {
        for (p, text) in files {
            let path = self.path(p);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }

    fn read(&self, p: &str) -> String {
        std::fs::read_to_string(self.path(p)).unwrap()
    }

    fn command(&self, lang: &str, dir: &str, args: &[&str], env: &[(&str, &str)]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_rythme"));
        cmd.args(args)
            .current_dir(self.path(dir))
            .env("RYTHME_LANG", lang)
            .env("NO_COLOR", "1")
            .env("RYTHME_HOME", self.path("home"))
            .env("RYTHME_REGISTRY", &self.url)
            .env("RYTHME_INDEX", "")
            .env_remove("RYTHME_TOKEN");
        for (k, v) in env {
            cmd.env(k, v);
        }
        cmd
    }

    fn run_with(&self, lang: &str, dir: &str, args: &[&str], env: &[(&str, &str)], input: Option<&str>) -> Run {
        let mut cmd = self.command(lang, dir, args, env);
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().expect("run rythme");
        let mut stdin = child.stdin.take().unwrap();
        if let Some(text) = input {
            stdin.write_all(text.as_bytes()).unwrap();
        }
        drop(stdin);
        let out = child.wait_with_output().unwrap();
        Run {
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            code: out.status.code().unwrap_or(-1),
        }
    }

    fn rythme(&self, dir: &str, args: &[&str]) -> Run {
        self.run_with("en", dir, args, &[], None)
    }

    /// Adds a version of a package to the registry: an archive made with tar
    /// from these files (and a `rythme.toml` for it).
    fn release(&self, name: &str, version: &str, code: &str) {
        let dir = self.path(&format!("archives/{name}-{version}"));
        let toml = format!(
            "name = \"{name}\"\nversion = \"{version}\"\nentry = \"src/{name}.ry\"\ndescription = \"Vectors and numbers\"\nlicense = \"MIT\"\n"
        );
        for (p, text) in
            [("rythme.toml", toml.as_str()), (&format!("src/{name}.ry"), &format!("version = \"{version}\"\n")), ("src/vectors.ry", code)]
        {
            let path = dir.join(p);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let archive = tar_czf(&dir);
        let checksum = sha256(&archive);
        let mut s = self.state.lock().unwrap();
        let entry = s.packages.entry(name.to_string()).or_insert_with(|| ("Vectors and a few numbers".into(), Vec::new()));
        entry.1.push(Version { version: version.to_string(), archive, checksum, yanked: false });
    }

    fn set(&self, f: impl FnOnce(&mut State)) {
        f(&mut self.state.lock().unwrap());
    }

    fn version(&self, name: &str, version: &str) -> Version {
        let s = self.state.lock().unwrap();
        s.packages[name].1.iter().find(|v| v.version == version).unwrap().clone()
    }

    fn log(&self) -> Vec<String> {
        self.state.lock().unwrap().log.clone()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn tar_czf(dir: &Path) -> Vec<u8> {
    let out = Command::new("tar").args(["-czf", "-", "."]).current_dir(dir).output().expect("tar is needed by these tests");
    assert!(out.status.success());
    out.stdout
}

/// The paths of the files of a .tar.gz.
fn tar_list(archive: &[u8]) -> Vec<String> {
    let mut child = Command::new("tar").args(["-tzf", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(archive).unwrap();
    let out = child.wait_with_output().unwrap();
    let mut list: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().map(|l| l.trim_start_matches("./").to_string()).collect();
    list.retain(|l| !l.is_empty() && !l.ends_with('/'));
    list.sort();
    list
}

#[track_caller]
fn ok(r: &Run) {
    assert_eq!(r.code, 0, "stdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
}

const ADD: &str = "## Adds two numbers.\nfn add(a b) = a + b\n";

fn new_app(t: &Temp) {
    ok(&t.rythme("", &["new", "app"]));
    t.write(&[("app/src/main.ry", "use mathlib/vectors\nuse mathlib\nprint(vectors.add(1 2) mathlib.version)\n")]);
}

/// This `rythme.toml` with a dependency from the registry, `mathlib`.
fn with_mathlib(toml: &str) -> String {
    toml.replacen("[dependencies]\n", "[dependencies]\nmathlib = { version = \"^1.0.0\" }\n", 1)
}

#[test]
fn search_and_info_ask_the_registry() {
    let t = Temp::new("search");
    t.release("mathlib", "1.0.0", ADD);
    t.release("mathlib", "1.1.0", ADD);
    t.release("plot", "0.2.0", ADD);
    t.set(|s| s.packages.get_mut("plot").unwrap().0 = "Charts in the terminal".into());
    let r = t.rythme("", &["search", "vectors"]);
    ok(&r);
    let url = &t.url;
    assert!(r.stdout.starts_with("mathlib 1.1.0   Vectors and a few numbers\n"), "{}", r.stdout);
    assert!(r.stdout.contains(&format!("1 package(s) found for `vectors` in {url}")), "{}", r.stdout);
    assert!(r.stdout.contains("More about one: `rythme info mathlib`"), "{}", r.stdout);
    assert!(t.log().contains(&"GET /api/v1/packages?q=vectors&limit=100".to_string()), "{:?}", t.log());
    let r = t.rythme("", &["search"]);
    assert!(r.stdout.contains(&format!("2 package(s) in {url}")), "{}", r.stdout);

    let r = t.rythme("", &["info", "mathlib"]);
    ok(&r);
    for wanted in [
        "mathlib 1.1.0\nVectors and a few numbers\n",
        "  license",
        "MIT",
        "  owners",
        "ada",
        "  versions    1.1.0, 1.0.0",
        "rythme add mathlib",
        "Its page: ",
    ] {
        assert!(r.stdout.contains(wanted), "{wanted}: {}", r.stdout);
    }
    let r = t.rythme("", &["info", "nothing"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains(&format!("no package `nothing` on the registry {url}")), "{}", r.stderr);
    let r = t.rythme("", &["info", "../x"]);
    assert_eq!(r.code, 1);
    assert!(!t.log().iter().any(|l| l.contains("..")), "a bad name never reaches the registry");

    // For programs: the registry, and no index.
    let r = t.rythme("", &["info", "mathlib", "--format", "json"]);
    ok(&r);
    assert!(r.stdout.contains("\"index\":null,\"registry\":") && r.stdout.contains("\"owners\":[\"ada\"]"), "{}", r.stdout);
    assert!(r.stdout.contains("\"commit\":null"), "{}", r.stdout);
    let r = t.rythme("", &["search", "--format", "json", "plot"]);
    assert!(r.stdout.contains("\"name\":\"plot\"") && !r.stdout.contains("mathlib"), "{}", r.stdout);

    // Without the registry: a clear message.
    t.set(|s| s.down = true);
    let r = t.rythme("", &["search", "vectors"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("cannot reach its storage right now"), "{}", r.stderr);
    let r = t.run_with("en", "", &["search"], &[("RYTHME_REGISTRY", "http://127.0.0.1:9")], None);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("cannot reach the registry http://127.0.0.1:9") && r.stderr.contains("curl says:"), "{}", r.stderr);
    let r = t.run_with("en", "", &["search"], &[("RYTHME_REGISTRY", "http://example.com")], None);
    assert!(r.stderr.contains("is not the address of a registry") && r.stderr.contains("RYTHME_REGISTRY"), "{}", r.stderr);
}

#[test]
fn add_and_install_take_the_archive_after_checking_its_checksum() {
    let t = Temp::new("add");
    t.release("mathlib", "1.0.0", ADD);
    t.release("mathlib", "1.1.0", ADD);
    t.release("mathlib", "1.2.0", "fn add(a b) = 0\n");
    t.set(|s| s.packages.get_mut("mathlib").unwrap().1[2].yanked = true);
    new_app(&t);
    let r = t.rythme("app", &["add", "mathlib"]);
    ok(&r);
    // The withdrawn 1.2.0 is skipped.
    assert!(r.stdout.contains("✓ mathlib 1.1.0: ^1.1.0 from the registry (downloaded)"), "{}", r.stdout);
    assert!(r.stdout.contains("Added `mathlib = { version = \"^1.1.0\" }` to rythme.toml (1.1.0)"), "{}", r.stdout);
    let sum = t.version("mathlib", "1.1.0").checksum;
    let lock = t.read("app/rythme.lock");
    let entry = format!("[[package]]\nname = \"mathlib\"\nversion = \"1.1.0\"\nregistry = \"{}\"\nchecksum = \"{sum}\"\n", t.url);
    assert!(lock.contains(&entry), "{lock}");
    assert!(!lock.contains("git = "), "{lock}");
    assert_eq!(t.rythme("app", &["run"]).stdout, "3 1.1.0\n");
    ok(&t.rythme("app", &["check"]));

    // From the lock, with the package there: no request at all.
    let before = t.log().len();
    t.set(|s| s.down = true);
    let r = t.rythme("app", &["install"]);
    ok(&r);
    assert!(r.stdout.contains("✓ mathlib 1.1.0: ^1.1.0 from the registry (already there)"), "{}", r.stdout);
    assert_eq!(t.log().len(), before);
    t.set(|s| s.down = false);

    // A locked version is installed even once withdrawn, on another computer (no package there).
    t.set(|s| s.packages.get_mut("mathlib").unwrap().1[1].yanked = true);
    std::fs::remove_dir_all(t.path("home/packages")).unwrap();
    let r = t.rythme("app", &["install"]);
    ok(&r);
    assert!(r.stdout.contains("✓ mathlib 1.1.0: ^1.1.0 from the registry (downloaded)"), "{}", r.stdout);
    assert_eq!(t.read("app/rythme.lock"), lock);
    // `rythme update` takes the newest version that is not withdrawn.
    t.set(|s| s.packages.get_mut("mathlib").unwrap().1[1].yanked = false);
    t.release("mathlib", "1.3.0", ADD);
    let r = t.rythme("app", &["update"]);
    ok(&r);
    assert!(r.stdout.contains("mathlib 1.1.0 → 1.3.0"), "{}", r.stdout);
    assert_eq!(t.rythme("app", &["run"]).stdout, "3 1.3.0\n");

    // A range that nothing fits, and a package that is not there.
    let r = t.rythme("app", &["add", "mathlib@2"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains(&format!("no version of `mathlib` on the registry {} fits `^2`", t.url)), "{}", r.stderr);
    assert!(r.stderr.contains("1.2.0 (withdrawn)"), "{}", r.stderr);
    assert!(t.read("app/rythme.toml").contains("mathlib = { version = \"^1.1.0\" }"), "left as it was");
}

#[test]
fn an_archive_without_its_checksum_is_refused() {
    let t = Temp::new("checksum");
    t.release("mathlib", "1.0.0", ADD);
    new_app(&t);
    // The registry sends other bytes than those of its checksum.
    t.set(|s| s.packages.get_mut("mathlib").unwrap().1[0].archive.push(0));
    let r = t.rythme("app", &["add", "mathlib"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("the archive of `mathlib` 1.0.0 does not have its checksum"), "{}", r.stderr);
    assert!(r.stderr.contains("nothing was installed, and nothing of the package ran"), "{}", r.stderr);
    assert!(!t.read("app/rythme.toml").contains("\nmathlib = {"), "rythme.toml left as it was");
    assert!(!t.path("app/rythme.lock").exists());
    let installed = std::fs::read_dir(t.path("home/packages"))
        .map(|rd| rd.flatten().flat_map(|d| std::fs::read_dir(d.path()).into_iter().flatten()).count());
    assert_eq!(installed.unwrap_or(0), 0, "nothing left in the folder of packages");

    // A lock whose checksum the registry no longer gives.
    let good = tar_czf(&t.path("archives/mathlib-1.0.0"));
    t.set(|s| {
        let v = &mut s.packages.get_mut("mathlib").unwrap().1[0];
        v.archive = good.clone();
        v.checksum = sha256(&good);
    });
    ok(&t.rythme("app", &["add", "mathlib"]));
    let other = format!("sha256:{}", "ab".repeat(32));
    t.set(|s| s.packages.get_mut("mathlib").unwrap().1[0].checksum = other.clone());
    std::fs::remove_dir_all(t.path("home/packages")).unwrap();
    let r = t.rythme("app", &["install"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("the registry gives another checksum for `mathlib` 1.0.0 than `rythme.lock`"), "{}", r.stderr);
    assert!(r.stderr.contains(&other), "{}", r.stderr);
    t.set(|s| s.packages.get_mut("mathlib").unwrap().1[0].checksum = sha256(&good));

    // An archive with a link, or a path out of its folder: refused before anything is written.
    let dir = t.path("archives/evil");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("rythme.toml"), "name = \"evil\"\nversion = \"1.0.0\"\n").unwrap();
    std::os::unix::fs::symlink("/etc/passwd", dir.join("src/x.ry")).unwrap();
    let evil = tar_czf(&dir);
    t.set(|s| {
        s.packages.insert(
            "evil".into(),
            ("Evil".into(), vec![Version { version: "1.0.0".into(), checksum: sha256(&evil), archive: evil, yanked: false }]),
        );
    });
    let r = t.rythme("app", &["add", "evil"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("the archive of `evil` 1.0.0 is refused") && r.stderr.contains("is not a plain file"), "{}", r.stderr);
    std::fs::write(t.path("archives/x.ry"), "x = 1\n").unwrap();
    let up = Command::new("tar").args(["-czf", "-", "--absolute-names", "rythme.toml", "../x.ry"]).current_dir(&dir).output();
    if let Some(out) = up.ok().filter(|o| o.status.success()) {
        let bytes = out.stdout;
        t.set(|s| {
            s.packages.get_mut("evil").unwrap().1 =
                vec![Version { version: "1.0.0".into(), checksum: sha256(&bytes), archive: bytes, yanked: false }];
        });
        let r = t.rythme("app", &["add", "evil"]);
        assert_eq!(r.code, 1);
        assert!(r.stderr.contains("is refused") && r.stderr.contains("goes out of its folder"), "{}", r.stderr);
        assert!(!t.path("home/x.ry").exists() && !t.path("home/packages/x.ry").exists());
    }
}

fn shapes(t: &Temp) {
    t.write(&[
        ("shapes/rythme.toml", "name = \"shapes\"\nversion = \"0.1.0\"\ndescription = \"Circles and squares\"\nlicense = \"MIT\"\n"),
        ("shapes/src/main.ry", "print(1)\n"),
        ("shapes/src/circle.ry", "fn area(r) = 3 * r * r\n"),
        ("shapes/tests/circle_test.ry", "use shapes/circle\ntest \"area\" = assert_eq(circle.area(1) 3)\n"),
        ("shapes/README.md", "# shapes\n"),
        ("shapes/LICENSE", "MIT\n"),
        ("shapes/notes.txt", "not sent\n"),
        ("shapes/.secret/x.ry", "not sent\n"),
        ("shapes/rythme.lock", "\n"),
    ]);
}

#[test]
fn publish_sends_the_archive_with_the_token() {
    let t = Temp::new("publish");
    shapes(&t);
    // Without a token: nothing is sent.
    let r = t.rythme("shapes", &["publish"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains(&format!("no API token for the registry {}", t.url)), "{}", r.stderr);
    assert!(r.stderr.contains("`rythme login`"), "{}", r.stderr);
    assert!(!t.log().iter().any(|l| l.starts_with("PUT")));

    // --dry-run: the files it would send, and nothing sent.
    let r = t.rythme("shapes", &["publish", "--dry-run"]);
    ok(&r);
    for wanted in [
        "The archive shapes-0.1.0.tar.gz: 6 file(s)",
        "  LICENSE (4 bytes)",
        "  README.md (9 bytes)",
        "  rythme.toml (",
        "  src/circle.ry (",
        "  src/main.ry (",
        "  tests/circle_test.ry (",
        "  checksum: sha256:",
        "Nothing was sent (--dry-run)",
    ] {
        assert!(r.stdout.contains(wanted), "{wanted}: {}", r.stdout);
    }
    assert!(!r.stdout.contains("notes.txt") && !r.stdout.contains(".secret") && !r.stdout.contains("rythme.lock"), "{}", r.stdout);
    assert!(!t.log().iter().any(|l| l.starts_with("PUT")));

    // A wrong token: the registry refuses it.
    let r = t.run_with("en", "shapes", &["publish"], &[("RYTHME_TOKEN", "rythme_wrong_token")], None);
    assert_eq!(r.code, 1);
    assert!(
        r.stderr.contains("refused the API token") && r.stderr.contains("the registry says: this API token is not valid"),
        "{}",
        r.stderr
    );

    // rythme login: from the standard input, kept for the user only.
    let r = t.run_with("en", "", &["login", TOKEN], &[], None);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("never from the command line"), "{}", r.stderr);
    let r = t.run_with("en", "", &["login"], &[], Some(&format!("{TOKEN}\n")));
    ok(&r);
    let file = t.path("home/credentials.toml");
    assert!(r.stdout.contains("Token kept for") && r.stdout.contains("credentials.toml"), "{}", r.stdout);
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(t.read("home/credentials.toml").contains(&format!("\"{}\" = \"{TOKEN}\"", t.url)));
    assert_eq!(t.run_with("en", "", &["login"], &[], Some("two words\n")).code, 1);

    let r = t.rythme("shapes", &["publish"]);
    ok(&r);
    assert!(r.stdout.contains("✓ Published `shapes` 0.1.0 on") && r.stdout.contains("/en/packages/shapes"), "{}", r.stdout);
    assert!(t.log().contains(&"PUT /api/v1/packages/shapes/0.1.0 auth".to_string()), "{:?}", t.log());
    let sent = t.state.lock().unwrap().received[0].clone();
    assert_eq!(
        tar_list(&sent),
        ["LICENSE", "README.md", "rythme.sig", "rythme.toml", "src/circle.ry", "src/main.ry", "tests/circle_test.ry"]
    );
    // And anyone can add it.
    ok(&t.rythme("", &["new", "user"]));
    let r = t.rythme("user", &["add", "shapes"]);
    ok(&r);
    assert!(r.stdout.contains("✓ shapes 0.1.0: ^0.1.0 from the registry (downloaded, signed)"), "{}", r.stdout);

    // Every refusal of the registry, with its message.
    let r = t.rythme("shapes", &["publish"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("`shapes` 0.1.0 is already published on") && r.stderr.contains("raise `version`"), "{}", r.stderr);
    let cases: &[(u16, &str, &str, &str)] = &[
        (403, "forbidden", "you are not an owner of `shapes`", "only its owners publish"),
        (413, "too_big", "the archive of `shapes` 0.2.0 is too large for the registry", "at most 10 MB"),
        (422, "manifest", "refused `shapes` 0.2.0", "fix `rythme.toml` as it says"),
        (503, "unavailable", "cannot reach its storage right now", "try again in a moment"),
        (429, "", "too many requests to the registry", "wait a minute"),
        (400, "unsafe_entry", "refused the request for `shapes` 0.2.0", "the registry says: refused"),
    ];
    t.write(&[(
        "shapes/rythme.toml",
        "name = \"shapes\"\nversion = \"0.2.0\"\ndescription = \"Circles and squares\"\nlicense = \"MIT\"\n",
    )]);
    for (status, code, message, help) in cases {
        t.set(|s| s.refuse = Some((*status, code, "refused by the test")));
        let r = t.rythme("shapes", &["publish"]);
        assert_eq!(r.code, 1, "{status}");
        assert!(r.stderr.contains(message) && r.stderr.contains(help), "{status}: {}", r.stderr);
        assert!(r.stderr.contains("the registry says: refused by the test"), "{status}: {}", r.stderr);
    }
    // In other languages too.
    t.set(|s| s.refuse = Some((403, "forbidden", "not yours")));
    let r = t.run_with("fr", "shapes", &["publish"], &[], None);
    assert!(
        r.stderr.contains("vous n'êtes pas propriétaire de `shapes`") && r.stderr.contains("le registre dit : not yours"),
        "{}",
        r.stderr
    );
    let r = t.run_with("de", "shapes", &["publish"], &[], None);
    assert!(r.stderr.contains("shapes") && !r.stderr.contains("you are not an owner"), "{}", r.stderr);

    // Problems of rythme.toml: listed before anything is sent.
    t.set(|s| s.refuse = None);
    t.write(&[("shapes/rythme.toml", "name = \"shapes\"\nversion = \"0.3.0\"\n"), ("shapes/src/far.ry", "x = 1\n")]);
    t.write(&[("other/rythme.toml", "name = \"other\"\nversion = \"0.1.0\"\n")]);
    std::fs::write(
        t.path("shapes/rythme.toml"),
        "name = \"shapes\"\nversion = \"0.3.0\"\n\n[dependencies]\nother = { path = \"../other\" }\n",
    )
    .unwrap();
    let r = t.rythme("shapes", &["publish"]);
    assert_eq!(r.code, 1);
    for wanted in [
        "`rythme.toml` has no `description`",
        "the registry shows it, and needs it",
        "has no `license`",
        "cannot use a folder of this computer",
    ] {
        assert!(r.stderr.contains(wanted), "{wanted}: {}", r.stderr);
    }
    assert!(!r.stderr.contains("repository"), "a registry needs no repository: {}", r.stderr);
    assert_eq!(t.state.lock().unwrap().received.len(), 1);

    // rythme logout forgets the token.
    let r = t.rythme("", &["logout"]);
    ok(&r);
    assert!(r.stdout.contains("Logged out of") && !file.exists(), "{}", r.stdout);
    assert!(t.rythme("", &["logout"]).stdout.contains("No token was kept for"));
}

/// The signature of `rythme publish`: made with a key that stays with the author, kept by
/// `rythme.lock`, so that nobody else can give the next version.
#[test]
fn only_the_author_makes_the_next_version() {
    let t = Temp::new("signed");
    shapes(&t);
    let token = [("RYTHME_TOKEN", TOKEN)];
    let publish = |home: &str, version: &str| {
        let toml = t.read("shapes/rythme.toml");
        let lines: Vec<String> =
            toml.lines().map(|l| if l.starts_with("version") { format!("version = \"{version}\"") } else { l.to_string() }).collect();
        t.write(&[("shapes/rythme.toml", &format!("{}\n", lines.join("\n")))]);
        let home = t.path(home).display().to_string();
        let r = t.run_with("en", "shapes", &["publish"], &[token[0], ("RYTHME_HOME", &home)], None);
        ok(&r);
        r.stdout
    };
    // The first time, a key is made, for its owner only; then it is the same one.
    let first = publish("author", "0.1.0");
    assert!(first.contains("The key that signs your packages was made") && first.contains("author/signing.key"), "{first}");
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(t.path("author/signing.key")).unwrap().permissions().mode() & 0o777, 0o600);
    let key = first.split("signed with your key: ").nth(1).unwrap().lines().next().unwrap().to_string();
    assert!(key.starts_with("ed25519:") && key.len() == 72, "{key}");
    // The secret one is shown nowhere.
    let secret = t.read("author/signing.key").lines().last().unwrap().trim_start_matches("ed25519-secret:").to_string();
    assert!(secret.len() == 64 && !first.contains(&secret), "{first}");

    ok(&t.rythme("", &["new", "user"]));
    ok(&t.rythme("user", &["add", "shapes"]));
    assert!(t.read("user/rythme.lock").contains(&format!("\nkey = \"{key}\"\n")), "{}", t.read("user/rythme.lock"));

    // The same author: the next version is taken.
    let second = publish("author", "0.1.1");
    assert!(second.contains(&key) && !second.contains("was made"), "{second}");
    ok(&t.rythme("user", &["update"]));
    assert!(t.read("user/rythme.lock").contains("version = \"0.1.1\""));

    // `rythme audit`: right, then a file of the package changed, then it is no longer there.
    let r = t.rythme("user", &["audit"]);
    ok(&r);
    assert_eq!(r.stdout, format!("✓ shapes 0.1.1: signed by its author, {key}\n"));
    let home = t.path("home/packages");
    let mut dirs = vec![home.clone()];
    let mut circles = Vec::new();
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            if e.path().is_dir() {
                dirs.push(e.path());
            } else if e.path().ends_with("src/circle.ry") && e.path().display().to_string().contains("0.1.1") {
                circles.push(e.path());
            }
        }
    }
    let [circle] = circles.as_slice() else { panic!("{circles:?}") };
    let kept = std::fs::read(circle).unwrap();
    std::fs::write(circle, "print(\"changed\")\n").unwrap();
    let r = t.rythme("user", &["audit"]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.starts_with("✗ shapes 0.1.1: its files are not those that its author signed\n    "), "{}", r.stdout);
    assert!(r.stderr.contains("1 package is not what `rythme.lock` says"), "{}", r.stderr);
    std::fs::write(circle, kept).unwrap();
    ok(&t.rythme("user", &["audit"]));
    let lock = t.read("user/rythme.lock");
    t.write(&[("user/rythme.lock", &lock.replace("version = \"0.1.1\"", "version = \"0.1.9\""))]);
    let r = t.rythme("user", &["audit"]);
    assert!(r.code == 1 && r.stdout == "✗ shapes 0.1.9: not installed: run `rythme install`\n", "{}", r.stdout);
    t.write(&[("user/rythme.lock", &lock)]);
    ok(&t.rythme("", &["new", "alone"]));
    assert_eq!(t.rythme("alone", &["audit"]).stdout, "This project uses no package that was downloaded.\n");
    assert_eq!(t.rythme("alone", &["audit", "shapes"]).code, 2);

    // Someone else with the token (or the registry itself): refused, and the project stays as it was.
    let other = publish("someone", "0.1.2");
    assert!(!other.contains(&key), "{other}");
    let before = t.read("user/rythme.lock");
    let r = t.rythme("user", &["update"]);
    assert_eq!(r.code, 1);
    for wanted in ["`shapes` 0.1.2 is not signed by the author of the version in `rythme.lock`", &key, "delete the entry of `shapes`"] {
        assert!(r.stderr.contains(wanted), "{wanted}: {}", r.stderr);
    }
    assert_eq!(t.read("user/rythme.lock"), before);
    // Without a signature: refused too.
    t.release("shapes", "0.1.3", "x = 1\n");
    let r = t.run_with("fr", "user", &["update"], &[], None);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("aucune signature"), "{}", r.stderr);

    // An archive changed after its signature, with the checksum that suits it.
    let dir = t.path("changed");
    std::fs::create_dir_all(&dir).unwrap();
    let mut open = Command::new("tar").args(["-x", "-z", "-f", "-"]).current_dir(&dir).stdin(Stdio::piped()).spawn().unwrap();
    open.stdin.take().unwrap().write_all(&t.version("shapes", "0.1.1").archive).unwrap();
    assert!(open.wait().unwrap().success());
    std::fs::write(dir.join("src/circle.ry"), "print(\"changed\")\n").unwrap();
    let archive = tar_czf(&dir);
    t.set(|s| {
        let versions = &mut s.packages.get_mut("shapes").unwrap().1;
        versions.retain(|v| v.version == "0.1.1");
        versions[0].checksum = sha256(&archive);
        versions[0].archive = archive;
    });
    ok(&t.rythme("", &["new", "another"]));
    let r = t.rythme("another", &["add", "shapes"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("its files are not those that its author signed"), "{}", r.stderr);

    // The key of a continuous integration, in a variable; and one that is not a key.
    let text = t.read("author/signing.key");
    let ci = t.path("ci").display().to_string();
    t.write(&[("shapes/rythme.toml", &t.read("shapes/rythme.toml").replace("0.1.2", "0.2.0"))]);
    let r = t.run_with("en", "shapes", &["publish"], &[token[0], ("RYTHME_HOME", &ci), ("RYTHME_SIGNING_KEY", &text)], None);
    ok(&r);
    assert!(r.stdout.contains(&key) && !t.path("ci/signing.key").exists(), "{}", r.stdout);
    let r = t.run_with("en", "shapes", &["publish"], &[token[0], ("RYTHME_SIGNING_KEY", "abc")], None);
    assert!(r.code == 1 && r.stderr.contains("RYTHME_SIGNING_KEY is not a key") && !r.stderr.contains("abc"), "{}", r.stderr);
}

#[test]
fn yank_withdraws_a_version() {
    let t = Temp::new("yank");
    t.release("mathlib", "1.0.0", ADD);
    t.release("mathlib", "1.1.0", ADD);
    let r = t.rythme("", &["yank", "mathlib@1.1.0"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no API token for the registry"), "{}", r.stderr);
    let token = [("RYTHME_TOKEN", TOKEN)];
    let r = t.run_with("en", "", &["yank", "mathlib@1.1.0"], &token, None);
    ok(&r);
    assert!(r.stdout.contains("Withdrew `mathlib` 1.1.0") && r.stdout.contains("still install it"), "{}", r.stdout);
    assert!(t.version("mathlib", "1.1.0").yanked);
    assert!(t.rythme("", &["info", "mathlib"]).stdout.contains("1.1.0 (withdrawn), 1.0.0"));
    let r = t.run_with("en", "", &["yank", "mathlib@1.1.0", "--undo"], &token, None);
    ok(&r);
    assert!(r.stdout.contains("`mathlib` 1.1.0 is back on"), "{}", r.stdout);
    assert!(!t.version("mathlib", "1.1.0").yanked);
    let r = t.run_with("en", "", &["yank", "mathlib@9.9.9"], &token, None);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("`mathlib` 9.9.9 is not on the registry"), "{}", r.stderr);
    assert_eq!(t.rythme("", &["yank", "mathlib"]).code, 2);
    assert_eq!(t.rythme("", &["yank", "mathlib@1.0.0", "--now"]).code, 2);
    let r = t.run_with("en", "", &["yank", "mathlib@one"], &token, None);
    assert!(r.stderr.contains("`one` is not a version of semantic versioning"), "{}", r.stderr);
}

#[test]
fn the_registry_of_rythme_toml_and_an_index_instead() {
    let t = Temp::new("choice");
    t.release("mathlib", "1.0.0", ADD);
    new_app(&t);
    // `registry` in rythme.toml wins over RYTHME_REGISTRY.
    let toml = t.read("app/rythme.toml").replace("entry = ", &format!("registry = \"{}/\"\nentry = ", t.url));
    t.write(&[("app/rythme.toml", &toml)]);
    let r = t.run_with("en", "app", &["add", "mathlib"], &[("RYTHME_REGISTRY", "https://nowhere.invalid")], None);
    ok(&r);
    assert!(t.read("app/rythme.lock").contains(&format!("registry = \"{}\"\n", t.url)));
    for (more, wanted) in [
        ("registry = \"http://example.com\"\n", "is not the address of a registry"),
        ("registry = \"https://example.com\"\nindex = \"../folder\"\n", "give a `registry` or an `index`, not both"),
        ("registri = \"https://example.com\"\n", "did you mean `registry`?"),
    ] {
        t.write(&[("bad/rythme.toml", &format!("name = \"bad\"\nversion = \"0.1.0\"\n{more}")), ("bad/src/main.ry", "print(1)\n")]);
        let r = t.rythme("bad", &["run"]);
        assert_eq!(r.code, 1, "{more}");
        assert!(r.stderr.contains(wanted), "{more}: {}", r.stderr);
    }
    // A package index chosen by RYTHME_INDEX is used as before, instead of the registry.
    t.write(&[("folder/packages/.keep", "")]);
    let folder = t.path("folder").display().to_string();
    let r = t.run_with("en", "", &["search"], &[("RYTHME_INDEX", &folder), ("RYTHME_REGISTRY", "")], None);
    ok(&r);
    assert!(r.stdout.contains(&format!("0 package(s) in {folder}")), "{}", r.stdout);
    // ... unless RYTHME_REGISTRY is set too.
    let r = t.run_with("en", "", &["search"], &[("RYTHME_INDEX", &folder), ("RYTHME_REGISTRY", &t.url)], None);
    assert!(r.stdout.contains(&format!("1 package(s) in {}", t.url)), "{}", r.stdout);
}

#[test]
fn without_a_registry_the_message_says_what_works() {
    let t = Temp::new("none");
    new_app(&t);
    let none = [("RYTHME_REGISTRY", "")];
    let toml = t.read("app/rythme.toml");
    for args in [
        &["search", "vectors"][..],
        &["info", "mathlib"],
        &["add", "mathlib"],
        &["login"],
        &["logout"],
        &["publish", "--dry-run"],
        &["publish"],
        &["yank", "mathlib@1.0.0"],
    ] {
        let r = t.run_with("en", "app", args, &none, None);
        assert_eq!(r.code, 1, "{args:?}: {}", r.stderr);
        for part in [
            "error[E025]: there is no public registry of packages for now",
            "mathlib = { git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }",
            "tools = { path = \"../tools\" }",
            "registry = \"https://packages.example.org\"",
            "RYTHME_REGISTRY",
            "rythme help packages",
        ] {
            assert!(r.stderr.contains(part), "{args:?}: {part}\n{}", r.stderr);
        }
    }
    assert_eq!(t.read("app/rythme.toml"), toml, "`rythme add` changed nothing");
    assert!(!t.path("home/credentials.toml").exists(), "no token was kept");

    // For programs: the same diagnostic, and no registry.
    for args in [&["search", "vectors", "--format", "json"][..], &["info", "mathlib", "--format", "json"]] {
        let r = t.run_with("en", "", args, &none, None);
        assert_eq!(r.code, 1, "{args:?}");
        assert!(
            r.stdout.contains("\"registry\":null") && r.stdout.contains("there is no public registry of packages for now"),
            "{}",
            r.stdout
        );
    }

    // A dependency with a range of versions: at its line of rythme.toml.
    t.write(&[("app/rythme.toml", &with_mathlib(&toml))]);
    for command in ["install", "update"] {
        let r = t.run_with("en", "app", &[command], &none, None);
        assert_eq!(r.code, 1, "{command}");
        assert!(
            r.stderr.contains("there is no public registry of packages for now") && r.stderr.contains("--> rythme.toml:"),
            "{}",
            r.stderr
        );
    }
    assert!(t.log().is_empty(), "no registry was asked");

    // In every language.
    for (lang, wanted) in [
        ("fr", "il n'y a pas de registre public des paquets pour l'instant"),
        ("es", "por ahora no hay un registro público de paquetes"),
        ("de", "zurzeit gibt es keine öffentliche Registry für Pakete"),
        ("pt", "por enquanto não há um registro público de pacotes"),
        ("it", "per ora non c'è un registro pubblico dei pacchetti"),
        ("zh", "目前没有公共的包注册表"),
        ("ja", "今のところ、パッケージの公開レジストリはない"),
    ] {
        let r = t.run_with(lang, "", &["search"], &none, None);
        assert!(r.stderr.contains(wanted) && r.stderr.contains("https://packages.example.org"), "{lang}: {}", r.stderr);
    }
}

#[test]
fn the_registry_of_rythme_lock_and_the_tokens_kept_still_work() {
    let t = Temp::new("lock");
    t.release("mathlib", "1.0.0", ADD);
    new_app(&t);
    t.write(&[("app/rythme.toml", &with_mathlib(&t.read("app/rythme.toml")))]);
    ok(&t.rythme("app", &["install"]));
    t.release("mathlib", "1.1.0", ADD);
    let lock = t.read("app/rythme.lock");
    let none = [("RYTHME_REGISTRY", "")];

    // Already downloaded, then from the registry that rythme.lock names: the same version.
    ok(&t.run_with("en", "app", &["install"], &none, None));
    std::fs::remove_dir_all(t.path("home/packages")).unwrap();
    let r = t.run_with("en", "app", &["install"], &none, None);
    ok(&r);
    assert!(r.stdout.contains("mathlib 1.0.0: ^1.0.0 from the registry (downloaded)"), "{}", r.stdout);
    assert_eq!(t.read("app/rythme.lock"), lock);
    // A newer version needs a registry that is chosen.
    let r = t.run_with("en", "app", &["update"], &none, None);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("there is no public registry of packages for now"), "{}", r.stderr);
    assert_eq!(t.read("app/rythme.lock"), lock);

    // A token kept for an address is used when that address is chosen again.
    ok(&t.run_with("en", "", &["login"], &[], Some(&format!("{TOKEN}\n"))));
    ok(&t.rythme("", &["yank", "mathlib@1.1.0"]));
    assert!(t.version("mathlib", "1.1.0").yanked);
}
