//! `rythme-compat`: a program that works with Rythme 4.0 works the same with
//! every later version. The programs and the projects of `tests/compat/` are
//! given to the `rythme` of this build, and what comes out is compared with
//! what the published 4.0.2 gave, kept in `tests/compat/recorded/`.
//!
//! What is compared, what may differ, how to add a program and how to say
//! that a difference is wanted: docs/COMPATIBILITY.md. In short:
//!
//! - `cargo test --release --test compat` compares;
//! - `RYTHME_COMPAT_ONLY=language/` keeps the cases whose name starts so;
//! - `RYTHME_COMPAT_PROGRAM=path/to/rythme` compares another program;
//! - `RYTHME_COMPAT_ACCEPT="4.1: why"` writes the differences found in
//!   `accepted.txt`, to be read again before they are committed;
//! - `tests/compat/record.sh path/to/rythme` writes `recorded/` again.
//!
//! `programs/since-4.1/` has what 4.1 added: its reference is the published
//! 5.0.0, written by `RYTHME_COMPAT_ONLY=since-4.1/ tests/compat/record.sh`.
//! `programs/since-5.0/` has what 5.0 added, `since-5.1/` what 5.1 added, and
//! `since-5.2/` what 5.2 added and what 5.3 made faster, written the same way
//! with the published 5.1.0 and 5.2.0. `since-5.3/` has the calls that 5.4 made
//! faster: its reference is the published 5.3.0. `since-5.4/` has what
//! `rythme verify` believes of loops and of decimal numbers since 5.5: its
//! reference is the published 5.4.0.
//!
//! A new way to run a program (another virtual machine, native code) is one
//! more line in [`ENGINES`].

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

// ----- the ways to run a program ---------------------------------------------------

enum How {
    /// `rythme FILE ARGS`, with these words after `rythme`.
    Run(&'static [&'static str]),
    /// `rythme build FILE`, with these words more, then the program it made.
    Build(&'static [&'static str]),
}

struct Engine {
    name: &'static str,
    how: How,
    /// The suites it runs in a release build, and in a debug build (slower, and
    /// each program built is a copy of a much larger `rythme`).
    suites: &'static [&'static str],
    debug_suites: &'static [&'static str],
    /// Its programs show the warnings of the check again when they run.
    warnings: bool,
}

/// The first one is the reference: the others must give what it gives.
const ENGINES: &[Engine] = &[
    Engine { name: "vm", how: How::Run(&["run"]), suites: &[""], debug_suites: &[""], warnings: true },
    Engine {
        name: "built",
        how: How::Build(&[]),
        suites: &["examples/", "language/", "real/", "errors/"],
        debug_suites: &["real/"],
        warnings: false,
    },
];

// ----- files and folders -----------------------------------------------------------

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("compat")
}

fn program() -> PathBuf {
    match std::env::var_os("RYTHME_COMPAT_PROGRAM") {
        Some(p) => std::fs::canonicalize(&p).unwrap_or_else(|e| panic!("RYTHME_COMPAT_PROGRAM: {}: {e}", p.to_string_lossy())),
        None => PathBuf::from(env!("CARGO_BIN_EXE_rythme")),
    }
}

/// Every file under `dir`, as paths written with `/`, in alphabetical order.
fn files_under(dir: &Path) -> Vec<String> {
    fn walk(dir: &Path, before: &str, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = format!("{before}{}", e.file_name().to_string_lossy());
            if e.path().is_dir() {
                walk(&e.path(), &format!("{name}/"), out);
            } else {
                out.push(name);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, "", &mut out);
    out.sort();
    out
}

fn read(path: &Path) -> String {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    String::from_utf8_lossy(&bytes).replace("\r\n", "\n")
}

/// A folder of its own for each case, removed at the end.
struct Temp(PathBuf);

impl Temp {
    fn new() -> Temp {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rythme-compat-{}-{n}", std::process::id()));
        std::fs::create_dir_all(dir.join("work")).unwrap();
        std::fs::create_dir_all(dir.join("home")).unwrap();
        Temp(dir)
    }

    fn work(&self) -> PathBuf {
        self.0.join("work")
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        // git marks some of its files read-only, which Windows refuses to remove.
        fn make_writable(p: &Path) {
            if let Ok(meta) = std::fs::symlink_metadata(p) {
                let mut perms = meta.permissions();
                #[allow(clippy::permissions_set_readonly_false)]
                perms.set_readonly(false);
                let _ = std::fs::set_permissions(p, perms);
                if meta.is_dir() {
                    std::fs::read_dir(p).into_iter().flatten().flatten().for_each(|e| make_writable(&e.path()));
                }
            }
        }
        if std::fs::remove_dir_all(&self.0).is_err() {
            make_writable(&self.0);
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

// ----- one command -----------------------------------------------------------------

struct Ran {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// The longest time a command may take: far more than any needs.
const LIMIT: Duration = Duration::from_secs(120);

/// A command with the same surroundings on every computer: English, no
/// colors, a home of its own, no registry, no settings of git.
fn prepare(program: &Path, args: &[String], temp: &Temp, folder: &Path) -> Command {
    let home = temp.0.join("home");
    let mut c = Command::new(program);
    c.args(args).current_dir(folder);
    for name in
        ["RYTHME_REGISTRY", "RYTHME_INDEX", "RYTHME_TOKEN", "RYTHME_SANDBOX", "RYTHME_SCREENSHOT", "RYTHME_DOWNLOAD_URL", "RYTHME_NATIVE"]
    {
        c.env_remove(name);
    }
    c.env("RYTHME_LANG", "en").env("NO_COLOR", "1").env("RYTHME_HOME", home.join("rythme"));
    c.env("HOME", &home).env("XDG_CACHE_HOME", home.join("cache")).env("LOCALAPPDATA", home.join("cache"));
    c.env("GIT_CONFIG_NOSYSTEM", "1").env("NO_PROXY", "127.0.0.1").env("no_proxy", "127.0.0.1");
    c
}

fn finish(mut c: Command, temp: &Temp, input: &str) -> Ran {
    // Files rather than pipes: nothing blocks, whatever is written.
    let at = |name: &str| temp.0.join(name);
    std::fs::write(at("stdin"), input).unwrap();
    c.stdin(Stdio::from(File::open(at("stdin")).unwrap()));
    c.stdout(File::create(at("stdout")).unwrap()).stderr(File::create(at("stderr")).unwrap());
    let mut child = c.spawn().unwrap_or_else(|e| panic!("{c:?}: {e}"));
    let start = Instant::now();
    let code = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status.code();
        }
        if start.elapsed() > LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{c:?} did not end in {} seconds", LIMIT.as_secs());
        }
        std::thread::sleep(if start.elapsed() < Duration::from_millis(50) { Duration::from_micros(300) } else { Duration::from_millis(5) });
    };
    Ran { code, stdout: read(&at("stdout")), stderr: read(&at("stderr")) }
}

fn rythme(args: &[&str], temp: &Temp, folder: &Path, input: &str) -> Ran {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    finish(prepare(&program(), &args, temp, folder), temp, input)
}

// ----- what is kept of it ----------------------------------------------------------

type Lines = Vec<String>;

fn exit_line(r: &Ran) -> String {
    match r.code {
        Some(c) => format!("exit {c}"),
        None => "stopped by a signal".to_string(),
    }
}

/// A text, one line of the record for each of its lines.
fn text_lines(kind: &str, text: &str) -> Lines {
    let mut out: Lines = text.lines().map(|l| if l.is_empty() { format!("{kind}|") } else { format!("{kind}| {l}") }).collect();
    if !text.is_empty() && !text.ends_with('\n') {
        out.push(format!("{kind} without a new line at its end"));
    }
    out
}

/// The codes and the places of the messages for people, never their words:
/// `error[E008]: division by zero` then `  --> a.ry:1:13` is `error E008 a.ry:1:13`.
fn messages(text: &str) -> Lines {
    let mut out = Lines::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        for severity in ["error", "warning"] {
            let Some((code, _)) = line.strip_prefix(severity).and_then(|r| r.strip_prefix('[')).and_then(|r| r.split_once("]:")) else {
                continue;
            };
            // A message may take several lines: its place comes before the empty line after it.
            let mut place = String::new();
            while let Some(next) = lines.peek().filter(|l| !l.is_empty()) {
                if let Some(p) = next.trim_start().strip_prefix("--> ") {
                    place = format!(" {}", p.replace('\\', "/"));
                    break;
                }
                if next.trim_start().starts_with("= ") {
                    break;
                }
                lines.next();
            }
            out.push(format!("{severity} {code}{place}"));
        }
    }
    out
}

/// What a program did: its exit code, what it printed, the codes and the places of its messages.
fn behavior(r: &Ran) -> Lines {
    let mut out = vec![exit_line(r)];
    out.extend(text_lines("out", &r.stdout));
    out.extend(messages(&r.stderr));
    out
}

/// The document of `--format json`: the codes and the places, from start to end.
fn document(r: &Ran) -> Lines {
    let mut out = vec![exit_line(r)];
    let Some(json) = Json::read(&r.stdout) else {
        out.push("no JSON".into());
        out.extend(messages(&r.stderr));
        return out;
    };
    let place = |d: &Json| {
        let at = |end: &str| format!("{}:{}", d.at(&["range", end, "line"]).show(), d.at(&["range", end, "column"]).show());
        let file = d.at(&["file"]).show().replace('\\', "/");
        if matches!(d.at(&["range"]), Json::Null) {
            file
        } else {
            format!("{file}:{}-{}", at("start"), at("end"))
        }
    };
    out.push(format!("version {} ok {}", json.at(&["version"]).show(), json.at(&["ok"]).show()));
    if matches!(json.at(&["command"]), Json::Text(c) if c == "run") {
        out.extend(text_lines("out", &json.at(&["stdout"]).show()));
    }
    for t in json.at(&["tests"]).items() {
        let failure = t.at(&["failure"]);
        out.push(match t.at(&["passed"]) {
            Json::Bool(true) => format!("pass {} {}", place(t), t.at(&["name"]).show()),
            _ => format!("fail {} {}: {} {}", place(t), t.at(&["name"]).show(), failure.at(&["code"]).show(), place(failure)),
        });
    }
    for f in json.at(&["applied"]).items() {
        out.push(format!("applied {}", f.at(&["code"]).show()));
    }
    for d in json.at(&["diagnostics"]).items() {
        out.push(format!("{} {} {}", d.at(&["severity"]).show(), d.at(&["code"]).show(), place(d)));
    }
    out
}

/// Just enough JSON to read the documents of `rythme`: the test does not use
/// the code it tests to read what it gives.
enum Json {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

impl Json {
    fn read(text: &str) -> Option<Json> {
        let chars: Vec<char> = text.trim().chars().collect();
        let mut at = 0;
        let value = Json::value(&chars, &mut at)?;
        (at == chars.len()).then_some(value)
    }

    fn value(c: &[char], at: &mut usize) -> Option<Json> {
        let space = |at: &mut usize| {
            while c.get(*at).is_some_and(|x| x.is_whitespace()) {
                *at += 1;
            }
        };
        space(at);
        let value = match c.get(*at)? {
            open @ ('{' | '[') => {
                let map = *open == '{';
                let close = if map { '}' } else { ']' };
                let (mut list, mut pairs) = (Vec::new(), Vec::new());
                *at += 1;
                space(at);
                while *c.get(*at)? != close {
                    if map {
                        let Json::Text(key) = Json::value(c, at)? else { return None };
                        if *c.get(*at)? != ':' {
                            return None;
                        }
                        *at += 1;
                        pairs.push((key, Json::value(c, at)?));
                    } else {
                        list.push(Json::value(c, at)?);
                    }
                    if *c.get(*at)? == ',' {
                        *at += 1;
                        space(at);
                    }
                }
                *at += 1;
                if map {
                    Json::Map(pairs)
                } else {
                    Json::List(list)
                }
            }
            '"' => {
                let mut text = String::new();
                *at += 1;
                while *c.get(*at)? != '"' {
                    if c[*at] == '\\' {
                        *at += 1;
                        match *c.get(*at)? {
                            'u' => {
                                let hex = |from: usize| u16::from_str_radix(&c.get(from..from + 4)?.iter().collect::<String>(), 16).ok();
                                let mut units = vec![hex(*at + 1)?];
                                *at += 4;
                                if (0xD800..0xDC00).contains(&units[0]) {
                                    units.push(hex(*at + 3)?);
                                    *at += 6;
                                }
                                text.push_str(&String::from_utf16(&units).ok()?);
                            }
                            'n' => text.push('\n'),
                            't' => text.push('\t'),
                            'r' => text.push('\r'),
                            'b' => text.push('\u{8}'),
                            'f' => text.push('\u{c}'),
                            other => text.push(other),
                        }
                    } else {
                        text.push(c[*at]);
                    }
                    *at += 1;
                }
                *at += 1;
                Json::Text(text)
            }
            _ => {
                let start = *at;
                while c.get(*at).is_some_and(|x| x.is_alphanumeric() || matches!(x, '-' | '+' | '.')) {
                    *at += 1;
                }
                match c[start..*at].iter().collect::<String>().as_str() {
                    "null" => Json::Null,
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    "" => return None,
                    n => Json::Number(n.to_string()),
                }
            }
        };
        space(at);
        Some(value)
    }

    fn at(&self, path: &[&str]) -> &Json {
        path.iter().fold(self, |v, key| match v {
            Json::Map(pairs) => pairs.iter().find(|(k, _)| k == key).map_or(&Json::Null, |(_, v)| v),
            _ => &Json::Null,
        })
    }

    fn items(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            _ => &[],
        }
    }

    fn show(&self) -> String {
        match self {
            Json::Null => "null".into(),
            Json::Bool(b) => b.to_string(),
            Json::Number(t) | Json::Text(t) => t.clone(),
            _ => "?".into(),
        }
    }
}

// ----- the cases -------------------------------------------------------------------

/// What a case gave: each step with its lines.
struct Case {
    name: String,
    steps: Vec<(String, Lines)>,
}

/// What `cases.txt` says of a program.
#[derive(Default, Clone)]
struct Options {
    args: Vec<String>,
    input: String,
    /// It needs a window, or gives something else each time: it is not run.
    not_run: bool,
}

fn wanted(name: &str) -> bool {
    std::env::var("RYTHME_COMPAT_ONLY").map_or(true, |only| name.starts_with(&only))
}

/// The words of a line, where quotes keep the spaces.
fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let (mut quoted, mut any) = (false, false);
    for c in line.chars() {
        match c {
            '"' => (quoted, any) = (!quoted, true),
            ' ' if !quoted => {
                if any || !word.is_empty() {
                    out.push(std::mem::take(&mut word));
                }
                any = false;
            }
            c => word.push(c),
        }
    }
    if any || !word.is_empty() {
        out.push(word);
    }
    out
}

/// `cases.txt`: `FILE args WORDS...`, `FILE stdin TEXT` or `FILE not run`.
fn options() -> BTreeMap<String, Options> {
    let mut out: BTreeMap<String, Options> = BTreeMap::new();
    for line in read(&root().join("cases.txt")).lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (file, rest) = line.split_once(' ').unwrap_or_else(|| panic!("cases.txt: {line}"));
        assert!(root().join("programs").join(file).is_file(), "cases.txt: no program {file}");
        let entry = out.entry(file.to_string()).or_default();
        match rest.trim().split_once(' ') {
            Some(("args", args)) => entry.args = words(args),
            Some(("stdin", text)) => entry.input = text.replace("\\n", "\n"),
            Some(("not", "run")) => entry.not_run = true,
            _ => panic!("cases.txt: {line}"),
        }
    }
    out
}

/// Copies what a program needs in a new folder: the program, or the folder
/// of its suite that holds it (`examples/modules/`). Its path in there.
fn place_program(name: &str, temp: &Temp) -> String {
    let programs = root().join("programs");
    let mut parts = name.splitn(3, '/');
    let (suite, folder, rest) = (parts.next().unwrap(), parts.next().unwrap(), parts.next());
    let Some(rest) = rest else {
        std::fs::copy(programs.join(name), temp.work().join(folder)).unwrap();
        return folder.to_string();
    };
    copy_folder(&programs.join(suite).join(folder), &temp.work(), &|t| t);
    rest.to_string()
}

fn copy_folder(from: &Path, to: &Path, change: &dyn Fn(String) -> String) {
    for file in files_under(from) {
        let target = to.join(&file);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        match String::from_utf8(std::fs::read(from.join(&file)).unwrap()) {
            Ok(text) => std::fs::write(target, change(text)).unwrap(),
            Err(e) => std::fs::write(target, e.into_bytes()).unwrap(),
        }
    }
}

/// Runs a program of `programs/` in one of the ways of [`ENGINES`].
fn run_with(engine: &Engine, name: &str, o: &Options) -> Lines {
    let temp = Temp::new();
    let file = place_program(name, &temp);
    let folder = temp.work();
    let mut first: Vec<&str> = match engine.how {
        How::Run(words) => words.to_vec(),
        How::Build(words) => [&["build"], words].concat(),
    };
    first.push(&file);
    if matches!(engine.how, How::Run(_)) {
        first.extend(o.args.iter().map(String::as_str));
        return behavior(&rythme(&first, &temp, &folder, &o.input));
    }
    let output = temp.0.join(format!("program{}", std::env::consts::EXE_SUFFIX));
    let shown = output.to_string_lossy().into_owned();
    first.extend(["-o", &shown]);
    let built = rythme(&first, &temp, &folder, "");
    if built.code != Some(0) {
        // What it says is for the author: the program would have printed nothing.
        return behavior(&Ran { stdout: String::new(), ..built });
    }
    behavior(&finish(prepare(&output, &o.args, &temp, &folder), &temp, &o.input))
}

/// The other commands on a program: check, test, fmt, fix and doc.
fn tools(name: &str) -> Vec<(String, Lines)> {
    let temp = Temp::new();
    let file = place_program(name, &temp);
    let folder = temp.work();
    let source = read(&folder.join(&file));
    let mut out = Vec::new();
    let mut add = |step: &str, lines: Lines| out.push((step.to_string(), lines));

    let check = document(&rythme(&["check", "--format", "json", &file], &temp, &folder, ""));
    let clean = check.len() == 2;
    add("check", check);

    if source.lines().any(|l| l.starts_with("test \"")) {
        add("test", document(&rythme(&["test", "--format", "json", &file], &temp, &folder, "")));
    }

    // The code with its layout, `same` when it had it already; done twice, it changes nothing more.
    let same_or_text = |text: &str| if text == source { vec!["same".to_string()] } else { text_lines("text", text) };
    let fmt = rythme(&["fmt", "-"], &temp, &folder, &source);
    let mut lines = vec![exit_line(&fmt)];
    lines.extend(messages(&fmt.stderr));
    if fmt.code == Some(0) {
        lines.extend(same_or_text(&fmt.stdout));
        if fmt.stdout != source && rythme(&["fmt", "-"], &temp, &folder, &fmt.stdout).stdout != fmt.stdout {
            lines.push("fmt changes its own result".to_string());
        }
    }
    add("fmt", lines);

    if source.contains("## ") {
        let doc = rythme(&["doc", &file], &temp, &folder, "");
        let mut lines = vec![exit_line(&doc)];
        lines.extend(messages(&doc.stderr));
        // The help of the built-in functions comes last: its words may change.
        lines.extend(text_lines("text", doc.stdout.split("\n## Built-in functions mentioned\n").next().unwrap()));
        add("doc", lines);
    }

    if !clean {
        let fix = rythme(&["fix", "--format", "json", &file], &temp, &folder, "");
        let mut lines = document(&fix);
        lines.extend(same_or_text(&read(&folder.join(&file))));
        add("fix", lines);
    }
    out
}

/// `scenarios/NAME/`: a folder of files, and `steps.txt`, the commands to run in it.
fn scenario(name: &str) -> Case {
    let from = root().join("scenarios").join(name);
    let temp = Temp::new();
    let top = temp.work().canonicalize().unwrap();
    let plain = top.display().to_string();
    let plain = plain.strip_prefix(r"\\?\").unwrap_or(&plain).replace('\\', "/");
    let url = format!("file://{}{plain}", if plain.starts_with('/') { "" } else { "/" });
    copy_folder(&from, &top, &|t| t.replace("{DIR}", &plain).replace("{URL}", &url));
    std::fs::remove_file(top.join("steps.txt")).unwrap();
    let mut folder = top.clone();
    let mut steps = Vec::new();
    for line in read(&from.join("steps.txt")).lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
        // `rythme run a.ry < input.txt`
        let (rest, input) = match rest.split_once(" < ") {
            Some((rest, file)) => (rest, read(&folder.join(file))),
            None => (rest, String::new()),
        };
        let args = words(&rest.replace("{DIR}", &plain));
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let lines = match command {
            "cd" => {
                folder = top.join(rest);
                continue;
            }
            // `repo FOLDER TAG`: a git repository, with a commit that is the same on every computer.
            "repo" => {
                let dir = top.join(args[0]);
                git(&temp, &dir, &["init", "--quiet"]);
                git(&temp, &dir, &["add", "--all"]);
                git(&temp, &dir, &["commit", "--quiet", "--message", "work"]);
                git(&temp, &dir, &["tag", args[1]]);
                continue;
            }
            // `windows FILE`: as an editor of Windows saves it, with a mark at the start
            // and CRLF at the end of the lines. (git would change such a fixture.)
            "windows" => {
                let text = format!("\u{feff}{}", read(&folder.join(rest)).replace('\n', "\r\n"));
                std::fs::write(folder.join(rest), text).unwrap();
                continue;
            }
            // `replace FILE WITH`: the file gets the content of another one.
            "replace" => {
                std::fs::write(folder.join(args[0]), std::fs::read(folder.join(args[1])).unwrap()).unwrap();
                continue;
            }
            // A command: its exit code and its codes. `out rythme`: what it prints too, for a program.
            "rythme" | "out" | "json" => {
                let args = if command == "rythme" { &args[..] } else { &args[1..] };
                let r = rythme(args, &temp, &folder, &input);
                match command {
                    "json" => document(&r),
                    "out" => behavior(&r),
                    _ => behavior(&Ran { stdout: String::new(), ..r }),
                }
            }
            // `program NAME ARGS`: the program made by `rythme build`.
            "program" => {
                let made = folder.join(format!("{}{}", args[0], std::env::consts::EXE_SUFFIX));
                let args: Vec<String> = args[1..].iter().map(|a| a.to_string()).collect();
                behavior(&finish(prepare(&made, &args, &temp, &folder), &temp, &input))
            }
            "file" => match std::fs::read(folder.join(rest)) {
                Ok(b) => {
                    let mut text = String::from_utf8_lossy(&b).replace("\r\n", "\n").replace(&url, "<URL>");
                    for shown in [plain.replace('/', "\\\\"), plain.replace('/', "\\"), plain.clone()] {
                        text = text.replace(&shown, "<DIR>");
                    }
                    text_lines("text", &text)
                }
                Err(_) => vec!["no such file".into()],
            },
            "files" => files_under(&folder.join(rest)).into_iter().filter(|f| !f.contains(".git/")).map(|f| format!("file {f}")).collect(),
            _ => panic!("scenarios/{name}/steps.txt: {line}"),
        };
        steps.push((format!("{}. {line}", steps.len() + 1), lines));
    }
    Case { name: format!("scenarios/{name}"), steps }
}

fn git(temp: &Temp, folder: &Path, args: &[&str]) {
    let settings =
        ["user.name=Test", "user.email=test@example.com", "init.defaultBranch=main", "commit.gpgsign=false", "tag.gpgsign=false"];
    let mut all: Vec<String> = settings.iter().chain(&["core.autocrlf=false"]).flat_map(|s| ["-c".to_string(), s.to_string()]).collect();
    all.extend(args.iter().map(|a| a.to_string()));
    let mut c = prepare(Path::new("git"), &all, temp, folder);
    c.env("GIT_AUTHOR_DATE", "2026-01-01T12:00:00Z").env("GIT_COMMITTER_DATE", "2026-01-01T12:00:00Z");
    let r = finish(c, temp, "");
    assert_eq!(r.code, Some(0), "git {args:?}: {}", r.stderr);
}

/// `serve`, `http_get` and `http_post`, with this test at the other end.
fn web() -> Vec<Case> {
    let mut out = Vec::new();
    if wanted("web/serve") {
        let temp = Temp::new();
        std::fs::copy(root().join("web").join("serve.ry"), temp.work().join("serve.ry")).unwrap();
        // The program, and its address: in the first line that it writes, whatever the words around it.
        let start = || {
            let args = ["run", "serve.ry"].map(String::from);
            let mut c = prepare(&program(), &args, &temp, &temp.work());
            let mut child = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
            let mut errors = BufReader::new(child.stderr.take().unwrap());
            let mut line = String::new();
            errors.read_line(&mut line).unwrap();
            let address = line.split_once("http://").map(|(_, a)| a.split([' ', '/', '\r', '\n']).next().unwrap().to_string());
            (child, errors, address.unwrap_or_else(|| panic!("no address in {line:?}")))
        };
        let (mut child, mut errors, mut address) = start();
        let mut steps = Vec::new();
        for request in read(&root().join("web").join("requests.txt")).lines().filter(|l| !l.starts_with('#')) {
            let mut lines = ask(&address, request);
            // A mistake in the function given to `serve` answers 500 and stops the program: another one goes on.
            if lines[0] == "status 500" {
                let code = child.wait().unwrap().code();
                let mut stderr = String::new();
                let _ = errors.read_to_string(&mut stderr);
                lines.extend(behavior(&Ran { code, stdout: String::new(), stderr }));
                (child, errors, address) = start();
            }
            steps.push((request.to_string(), lines));
        }
        let _ = child.kill();
        let _ = child.wait();
        out.push(Case { name: "web/serve".into(), steps });
    }
    if wanted("web/requests") {
        if Command::new("curl").arg("--version").output().is_err() {
            eprintln!("curl is not installed: http_get and http_post are not compared");
            return out;
        }
        let temp = Temp::new();
        std::fs::copy(root().join("web").join("requests.ry"), temp.work().join("requests.ry")).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let received = std::sync::Arc::new(Mutex::new(Lines::new()));
        let log = received.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (head, body) = receive(BufReader::new(&stream));
                let first = head.lines().next().unwrap_or("").to_string();
                let mut log = log.lock().unwrap();
                log.push(format!("received {first}"));
                log.extend(head.lines().filter(|l| l.to_ascii_lowercase().starts_with("x-")).map(|l| format!("received {l}")));
                log.extend(text_lines("body", &body));
                let (status, answer) = if first.contains("/missing") { ("404 Not Found", "no") } else { ("200 OK", "hello é") };
                let _ = write!(&stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
            }
        });
        let r = rythme(&["run", "requests.ry", &address], &temp, &temp.work(), "");
        let steps = vec![("run".to_string(), behavior(&r)), ("requests".to_string(), received.lock().unwrap().clone())];
        out.push(Case { name: "web/requests".into(), steps });
    }
    out
}

/// The head and the body of an HTTP message.
fn receive(mut from: impl BufRead) -> (String, String) {
    let mut head = String::new();
    loop {
        let mut line = String::new();
        if from.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        head.push_str(&line);
    }
    let length = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok()));
    let mut body = vec![0; length.unwrap_or(0)];
    let _ = from.read_exact(&mut body);
    (head, String::from_utf8_lossy(&body).into_owned())
}

/// `METHOD PATH BODY`, asked to the program: the status, the kind and the body of its answer.
fn ask(address: &str, request: &str) -> Lines {
    let mut parts = request.splitn(3, ' ');
    let (method, path, body) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap_or(""));
    let stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    write!(&stream, "{method} {path} HTTP/1.1\r\nHost: {address}\r\nX-Test: yes\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
    let (head, body) = receive(BufReader::new(&stream));
    let status = head.split(' ').nth(1).unwrap_or("no answer").to_string();
    let mut out = vec![format!("status {status}")];
    out.extend(head.lines().filter(|l| l.to_ascii_lowercase().starts_with("content-type:")).map(str::to_ascii_lowercase));
    out.extend(text_lines("body", &body));
    out
}

/// What the language has: each line must still be there in a later version,
/// which may have more, or a function that takes more arguments (`null`: any number).
fn inventory() -> Lines {
    let temp = Temp::new();
    let r = rythme(&["help", "--format", "json"], &temp, &temp.work(), "");
    let json = Json::read(&r.stdout).expect("rythme help --format json");
    let mut out = Lines::new();
    for b in json.at(&["builtins"]).items() {
        let show = |key: &str| b.at(&[key]).show();
        out.push(format!("function {} {} {}", show("name"), show("min_args"), show("max_args")));
    }
    out.extend(json.at(&["keywords"]).items().iter().map(|k| format!("keyword {}", k.at(&["word"]).show())));
    out.extend(json.at(&["codes"]).items().iter().map(|c| format!("code {}", c.at(&["code"]).show())));
    for command in read(&root().join("commands.txt")).split_whitespace() {
        let r = rythme(&[command, "--help"], &temp, &temp.work(), "");
        out.push(format!("command {command}: {}", exit_line(&r)));
    }
    out
}

/// Does `work` for each item, on every core, and gives the results in order.
fn each_in_parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = items.get(i) else { return };
                let result = work(item);
                done.lock().unwrap().push((i, result));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}

fn program_names() -> Vec<String> {
    files_under(&root().join("programs")).into_iter().filter(|f| f.ends_with(".ry") && wanted(f)).collect()
}

fn programs() -> Vec<Case> {
    let options = options();
    each_in_parallel(&program_names(), |name| {
        let o = options.get(name).cloned().unwrap_or_default();
        let mut steps = Vec::new();
        if !o.not_run {
            steps.push(("run".to_string(), run_with(&ENGINES[0], name, &o)));
        }
        steps.extend(tools(name));
        Case { name: name.clone(), steps }
    })
}

fn scenarios() -> Vec<Case> {
    let mut names: Vec<String> = std::fs::read_dir(root().join("scenarios"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| wanted(&format!("scenarios/{n}")))
        .collect();
    names.sort();
    each_in_parallel(&names, |n| scenario(n))
}

// ----- the record ------------------------------------------------------------------

/// The results in a file: `== CASE`, `-- STEP`, then the lines of the step.
fn read_results(text: &str) -> BTreeMap<(String, String), Lines> {
    let mut out = BTreeMap::new();
    let (mut case, mut step) = (String::new(), String::new());
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("== ") {
            case = name.to_string();
        } else if let Some(name) = line.strip_prefix("-- ") {
            step = name.to_string();
            out.insert((case.clone(), step.clone()), Lines::new());
        } else if let Some(lines) = out.get_mut(&(case.clone(), step.clone())) {
            lines.push(line.to_string());
        }
    }
    out
}

fn recorded() -> BTreeMap<(String, String), Lines> {
    let mut out = BTreeMap::new();
    for file in files_under(&root().join("recorded")).iter().filter(|f| *f != "inventory.txt") {
        out.extend(read_results(&read(&root().join("recorded").join(file))));
    }
    assert!(out.len() > 1000, "tests/compat/recorded/ is missing: {} results", out.len());
    out
}

/// The system that made the record, as `linux-x86_64`.
fn recorded_on_this_system() -> bool {
    read(&root().join("recorded").join("inventory.txt")).lines().any(|l| l == format!("# system {}", system()))
}

fn system() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// Two lines are the same. On another system than the one of the record, the
/// last digits of a decimal number may differ (`sin`, `exp`... are computed by
/// the system).
fn same_line(a: &str, b: &str, other_system: bool) -> bool {
    if a == b {
        return true;
    }
    if !other_system {
        return false;
    }
    let cut = |s: &str| -> Vec<String> {
        let mut out = vec![String::new()];
        let mut number = false;
        for c in s.chars() {
            let digit = c.is_ascii_digit() || number && matches!(c, '.' | 'e' | '-');
            if digit != number {
                out.push(String::new());
                number = digit;
            }
            out.last_mut().unwrap().push(c);
        }
        out
    };
    let (a, b) = (cut(a), cut(b));
    a.len() == b.len()
        && a.iter().zip(&b).all(|(a, b)| {
            a == b
                || a.len().max(b.len()) >= 14
                    && matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(x), Ok(y)) if (x - y).abs() <= 1e-12 * x.abs().max(y.abs()))
        })
}

fn same(a: &[String], b: &[String], other_system: bool) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_line(a, b, other_system))
}

/// The lines that differ, each side with its sign.
fn difference(before: &[String], now: &[String]) -> String {
    let start = before.iter().zip(now).take_while(|(a, b)| a == b).count();
    let end = before[start..].iter().rev().zip(now[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    let mut out = String::new();
    for (sign, lines) in [("reference", &before[start..before.len() - end]), ("now      ", &now[start..now.len() - end])] {
        for line in lines.iter().take(12) {
            let _ = writeln!(out, "    {sign} {line}");
        }
        if lines.len() > 12 {
            let _ = writeln!(out, "    {sign} ... {} more line(s)", lines.len() - 12);
        }
        if lines.is_empty() {
            let _ = writeln!(out, "    {sign} (nothing here)");
        }
    }
    out
}

/// Compares the cases with the record. A difference that `accepted.txt` tells
/// is wanted, exactly as it is told; what it tells and is not seen is out of date.
fn compare(cases: &[Case], of_these: impl Fn(&str) -> bool) {
    static WRITING: Mutex<()> = Mutex::new(());
    let recorded = recorded();
    let accepted_file = root().join("accepted.txt");
    let accepted = read_results(&read(&accepted_file));
    let other_system = !recorded_on_this_system();
    let mut problems = Vec::new();
    let mut to_accept = String::new();
    let mut seen = std::collections::BTreeSet::new();
    for case in cases {
        for (step, now) in &case.steps {
            let key = (case.name.clone(), step.clone());
            seen.insert(key.clone());
            // `fix` is looked at only where `check` finds something, which may be new.
            let nothing = Lines::new();
            let Some(before) = recorded.get(&key).or((step == "fix").then_some(&nothing)) else {
                problems.push(format!("{} ({step}): not in the record: `tests/compat/record.sh` writes it", case.name));
                continue;
            };
            // Its first line says since when and why.
            let wanted = accepted.get(&key).map(|l| &l[1..]);
            if same(before, now, other_system) {
                if wanted.is_some() {
                    problems.push(format!("{} ({step}): as the reference again: remove it from accepted.txt", case.name));
                }
            } else if !wanted.is_some_and(|w| same(w, now, other_system)) {
                problems.push(format!("{} ({step}):\n{}", case.name, difference(before, now)));
                let _ = writeln!(to_accept, "== {}\n-- {step}\nwhy WHY\n{}", case.name, now.join("\n"));
            }
        }
    }
    let only = std::env::var_os("RYTHME_COMPAT_ONLY").is_some();
    for key in recorded.keys().filter(|(name, _)| of_these(name) && !only) {
        let clean = |case: &&Case| case.name == key.0 && case.steps.iter().any(|(s, l)| s == "check" && l[0] == "exit 0");
        let nothing_to_fix = key.1 == "fix" && cases.iter().any(|c| clean(&c));
        if !seen.contains(key) && !nothing_to_fix {
            problems.push(format!("{} ({}): no longer there", key.0, key.1));
        }
    }
    if let (Ok(why), false) = (std::env::var("RYTHME_COMPAT_ACCEPT"), to_accept.is_empty()) {
        assert!(why.contains(": "), "RYTHME_COMPAT_ACCEPT=\"4.1: why the result changed\"");
        // The test that wrote first stopped with the lock in its hand: it is still good.
        let _guard = WRITING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut text = read(&accepted_file);
        text.push_str(&to_accept.replace("\nwhy WHY\n", &format!("\nwhy {why}\n")));
        std::fs::write(&accepted_file, text).unwrap();
        panic!("differences written at the end of tests/compat/accepted.txt: read them before you commit them");
    }
    assert!(
        problems.is_empty(),
        "{} difference(s) with the reference (docs/COMPATIBILITY.md says what to do):\n\n{}",
        problems.len(),
        problems.join("\n")
    );
}

// ----- the tests -------------------------------------------------------------------

#[test]
fn programs_give_what_the_reference_gave() {
    compare(&programs(), |name| !name.starts_with("scenarios/") && !name.starts_with("web/"));
}

#[test]
fn projects_and_commands_give_what_the_reference_gave() {
    compare(&scenarios(), |name| name.starts_with("scenarios/"));
}

#[test]
fn the_web_functions_give_what_the_reference_gave() {
    compare(&web(), |name| name.starts_with("web/") && name != "web/requests");
}

/// Every way to run a program gives the same result (10.3 of the
/// specification of Rythme 5): today the virtual machine and the program made
/// by `rythme build`.
#[test]
fn every_engine_gives_the_same_result() {
    let recorded = recorded();
    let accepted = read_results(&read(&root().join("accepted.txt")));
    let other_system = !recorded_on_this_system();
    let options = options();
    for engine in &ENGINES[1..] {
        let suites = if cfg!(debug_assertions) { engine.debug_suites } else { engine.suites };
        let names: Vec<String> = program_names().into_iter().filter(|n| suites.iter().any(|s| n.starts_with(s))).collect();
        let problems: Vec<String> = each_in_parallel(&names, |name| {
            let o = options.get(name).cloned().unwrap_or_default();
            if o.not_run {
                return None;
            }
            let key = (name.clone(), "run".to_string());
            let kept =
                |lines: &[String]| -> Lines { lines.iter().filter(|l| engine.warnings || !l.starts_with("warning ")).cloned().collect() };
            let before = kept(accepted.get(&key).map(|l| &l[1..]).or(recorded.get(&key).map(|l| &l[..]))?);
            let now = kept(&run_with(engine, name, &o));
            (!same(&before, &now, other_system)).then(|| format!("{name}:\n{}", difference(&before, &now)))
        })
        .into_iter()
        .flatten()
        .collect();
        assert!(problems.is_empty(), "{}: {} difference(s):\n\n{}", engine.name, problems.len(), problems.join("\n"));
    }
}

/// Functions, keywords, codes and commands: none disappears.
#[test]
fn nothing_of_the_reference_is_gone() {
    let now = inventory();
    // `function map 2 2`: at least as few arguments as before, and at least as many.
    let still_there = |line: &str| {
        let counts = |l: &str| -> Option<(String, usize, usize)> {
            let [_, name, min, max] = l.strip_prefix("function ").map(|_| l.split(' ').collect::<Vec<_>>())?[..] else { return None };
            Some((name.to_string(), min.parse().ok()?, max.parse().unwrap_or(usize::MAX)))
        };
        match counts(line) {
            Some((name, min, max)) => now.iter().filter_map(|n| counts(n)).any(|n| n.0 == name && n.1 <= min && n.2 >= max),
            // `rythme install --help` is a mistake in 4.0.2: it may become right.
            None => now.iter().any(|n| n == line || line.strip_suffix("exit 2").is_some_and(|l| n.strip_prefix(l) == Some("exit 0"))),
        }
    };
    let gone: Vec<String> = read(&root().join("recorded").join("inventory.txt"))
        .lines()
        .filter(|l| !l.starts_with('#') && !still_there(l))
        .map(str::to_string)
        .collect();
    assert!(gone.is_empty(), "no longer there, or changed:\n{}", gone.join("\n"));
}

/// The suite looks at everything: each built-in function has a program, each code is given by one.
#[test]
fn the_suite_covers_every_function_and_every_code() {
    let recorded = recorded();
    let mut missing = Vec::new();
    for line in read(&root().join("recorded").join("inventory.txt")).lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let covered = match words[0] {
            "function" => root().join("programs").join("builtins").join(format!("{}.ry", words[1])).is_file(),
            // E012 is no longer given since whole numbers have no size limit.
            "code" => {
                words[1] == "E012"
                    || recorded.values().flatten().any(|l| {
                        (l.starts_with("error ") || l.starts_with("warning ") || l.starts_with("fail "))
                            && l.split(' ').any(|w| w == words[1])
                    })
            }
            _ => true,
        };
        if !covered {
            missing.push(line.to_string());
        }
    }
    assert!(missing.is_empty(), "nothing in tests/compat/ for:\n{}", missing.join("\n"));
}

/// Writes `recorded/` again, from the program that `RYTHME_COMPAT_PROGRAM`
/// names: `tests/compat/record.sh path/to/rythme`. Everything is run twice: a
/// result that changes from one run to the next cannot be a reference.
#[test]
#[ignore = "writes the reference: tests/compat/record.sh"]
fn record() {
    assert!(std::env::var_os("RYTHME_COMPAT_PROGRAM").is_some(), "name the program of reference: RYTHME_COMPAT_PROGRAM=path/to/rythme");
    let all = || {
        let mut cases = programs();
        cases.extend(scenarios());
        cases.extend(web());
        cases
    };
    let (mut cases, mut again) = (all(), all());
    // What a later version added has its own reference: it is written alone.
    let only = std::env::var("RYTHME_COMPAT_ONLY").unwrap_or_default();
    if !only.starts_with("since-") {
        cases.retain(|c| !c.name.starts_with("since-"));
        again.retain(|c| !c.name.starts_with("since-"));
    }
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut unstable = Vec::new();
    for (case, second) in cases.iter().zip(&again) {
        let text = files.entry(case.name.split('/').next().unwrap().to_string()).or_default();
        let _ = writeln!(text, "== {}", case.name);
        for ((step, lines), (_, other)) in case.steps.iter().zip(&second.steps) {
            let _ = writeln!(text, "-- {step}");
            lines.iter().for_each(|l| text.extend([l, "\n"]));
            if lines != other {
                unstable.push(format!("{} ({step}):\n{}", case.name, difference(lines, other)));
            }
        }
    }
    assert!(unstable.is_empty(), "these results change from one run to the next:\n\n{}", unstable.join("\n"));
    let temp = Temp::new();
    let version = rythme(&["version"], &temp, &temp.work(), "").stdout;
    let head = format!("# program {version}# system {}\n", system());
    files.insert("inventory".into(), head + &inventory().join("\n") + "\n");
    let folder = root().join("recorded");
    std::fs::create_dir_all(&folder).unwrap();
    if let Some(text) = only.strip_suffix('/').filter(|o| o.starts_with("since-")).and_then(|o| files.get(o)) {
        std::fs::write(folder.join(format!("{}.txt", only.trim_end_matches('/'))), format!("# program {version}{text}")).unwrap();
        return;
    }
    // With another RYTHME_COMPAT_ONLY, only a part ran: nothing is written.
    if !only.is_empty() {
        files.values().for_each(|text| println!("{text}"));
        return;
    }
    for (name, text) in files {
        std::fs::write(folder.join(format!("{name}.txt")), text).unwrap();
    }
}
