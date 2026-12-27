//! `--sandbox` and `RYTHME_SANDBOX=1`: a program run by a tool touches nothing.
//! Every built-in function that touches the outside is tried, called directly
//! and from an `async fn`, with the option, with the variable, and by the
//! tools of `rythme mcp`. Each test works in its own new temporary folder.

use std::collections::BTreeMap;
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use rythme::builtins::{outside, Category, Outside, BUILTINS};

/// The functions that the sandbox closes, and a call of each (`DIR`, `URL`:
/// a folder and a server of the test).
const CLOSED: &[(&str, &str)] = &[
    ("read_file", r#"read_file("DIR/secret.txt")"#),
    ("read", r#"read("DIR/secret.txt")"#),
    ("read", r#"read("URL/read")"#),
    ("write_file", r#"write_file("DIR/new1.txt" "x")"#),
    ("append_file", r#"append_file("DIR/secret.txt" "x")"#),
    ("file_exists", r#"file_exists("DIR/secret.txt")"#),
    ("file_info", r#"file_info("DIR/secret.txt")"#),
    ("list_folder", r#"list_folder("DIR")"#),
    ("create_folder", r#"create_folder("DIR/new2")"#),
    ("delete_file", r#"delete_file("DIR/old.txt")"#),
    ("copy_file", r#"copy_file("DIR/secret.txt" "DIR/new3.txt")"#),
    ("move_file", r#"move_file("DIR/secret.txt" "DIR/new4.txt")"#),
    ("find_files", r#"find_files("DIR" "*.txt")"#),
    ("read_bytes", r#"read_bytes("DIR/secret.txt")"#),
    ("write_bytes", r#"write_bytes("DIR/new5.txt" [65])"#),
    ("current_folder", "current_folder()"),
    ("temp_folder", "temp_folder()"),
    ("save_png", r#"save_png(render(2 2 []) "DIR/new6.png")"#),
    ("run", r#"run(["RYTHME" "-e" "print(1)"])"#),
    ("ask", r#"ask(["RYTHME" "-e" "print(1)"] 1)"#),
    ("env", r#"env("RYTHME_SECRET")"#),
    ("http_get", r#"http_get("URL/get")"#),
    ("http_post", r#"http_post("URL/post" "x")"#),
    ("http_request", r#"http_request("PUT" "URL/put")"#),
    ("serve", r#"serve(0 fn(r) = "x")"#),
    ("read_key", "read_key()"),
    ("read_key_timeout", "read_key_timeout(0.1)"),
    ("play", "play({} 0 step draw)"),
    ("app", "app({} 0 step view)"),
];

/// The functions which look like they touch the outside, and stay open: they
/// write on the output, read the standard input, wait or only compute.
const OPEN: &[&str] = &[
    "print",
    "debug",
    "print_error",
    "input",
    "input_lines",
    "exit",
    "sleep",
    "uuid",
    "random",
    "shuffle",
    "random_seed",
    "random_normal",
    "random_choice_weighted",
    "train_test_split",
    "clear_screen",
    "move_cursor",
    "hide_cursor",
    "show_cursor",
    "draw_screen",
    "style",
    "terminal_size",
    "join_path",
    "split_path",
    "base64_encode",
    "base64_decode",
    "sha256",
    "url_encode",
    "url_decode",
    "parse_url",
    "parse_query",
    "format_query",
];

struct Place {
    dir: PathBuf,
    server: TcpListener,
}

impl Place {
    fn new(name: &str) -> Place {
        let dir = std::env::temp_dir().join(format!("rythme-sandbox-{}-{name}", std::process::id()));
        std::fs::create_dir_all(dir.join("tmp")).unwrap();
        std::fs::write(dir.join("secret.txt"), "hunter2 = (\n").unwrap();
        std::fs::write(dir.join("old.txt"), "old").unwrap();
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        server.set_nonblocking(true).unwrap();
        Place { dir, server }
    }

    fn filled(&self, call: &str) -> String {
        let path = |p: &Path| p.to_string_lossy().replace('\\', "/");
        call.replace("DIR", &path(&self.dir))
            .replace("RYTHME\"", &format!("{}\"", path(Path::new(env!("CARGO_BIN_EXE_rythme")))))
            .replace("URL", &format!("http://{}", self.server.local_addr().unwrap()))
    }

    fn command(&self, args: &[&str], variable: bool) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rythme"));
        c.args(args)
            .current_dir(&self.dir)
            .env("RYTHME_LANG", "en")
            .env("NO_COLOR", "1")
            .env("RYTHME_SECRET", "hunter2")
            .env("RYTHME_SCREENSHOT", self.dir.join("new7.png"))
            .env("TMPDIR", self.dir.join("tmp"))
            .env("TMP", self.dir.join("tmp"))
            .env("TEMP", self.dir.join("tmp"))
            .env_remove("RYTHME_SANDBOX")
            .stdin(Stdio::null());
        if variable {
            c.env("RYTHME_SANDBOX", "1");
        }
        c
    }

    /// What the program writes, both outputs together.
    fn run(&self, args: &[&str], variable: bool) -> String {
        let out = self.command(args, variable).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
    }

    fn fed(&self, args: &[&str], variable: bool, input: &str) -> String {
        let mut child = self.command(args, variable).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
    }

    /// Every file of the folder, with its text.
    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let (mut all, mut todo) = (BTreeMap::new(), vec![self.dir.clone()]);
        while let Some(dir) = todo.pop() {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                let text = if p.is_dir() { Vec::new() } else { std::fs::read(&p).unwrap() };
                if p.is_dir() {
                    todo.push(p.clone());
                }
                all.insert(p, text);
            }
        }
        all
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn every_function_of_the_outside_is_known_here() {
    for b in BUILTINS {
        let touches =
            outside(b) == Outside::Talks || matches!(b.cat, Category::Files | Category::Web | Category::Terminal) || b.name == "env";
        let closed = CLOSED.iter().any(|(name, _)| *name == b.name);
        let open = OPEN.contains(&b.name);
        assert!(!(closed && open), "{}", b.name);
        assert!(!touches || closed || open, "`{}` touches the outside: try it here (CLOSED), or say that it stays open (OPEN)", b.name);
    }
    for (name, call) in CLOSED {
        assert!(call.starts_with(&format!("{name}(")) && BUILTINS.iter().any(|b| b.name == *name), "{name}");
    }
}

/// The program that makes every call, directly then from an `async fn`; each
/// line starts with `direct N` or `async N`.
fn program(place: &Place) -> String {
    let mut code = "fn step(s e) = s\nfn draw(s) = []\nfn view(s) = column([])\n".to_string();
    for (i, (_, call)) in CLOSED.iter().enumerate() {
        let call = place.filled(call);
        code.push_str(&format!(
            "async fn task{i}() = {call}\nprint(\"direct {i} \" + inspect({call}))\nprint(\"async {i} \" + inspect(await task{i}()))\n"
        ));
    }
    code
}

/// Every call was refused.
#[track_caller]
fn all_refused(out: &str, how: &str) {
    for (i, (name, call)) in CLOSED.iter().enumerate() {
        for way in ["direct", "async"] {
            let start = format!("{way} {i} ");
            let line =
                out.lines().find_map(|l| l.strip_prefix(start.as_str())).unwrap_or_else(|| panic!("{how}: no line `{start}`:\n{out}"));
            let refused = match *name {
                "file_exists" => line == "false",
                "env" => line == "None",
                _ => line.starts_with("Err(\"") && line.contains(&format!("`{name}` is not available in the sandbox")),
            };
            assert!(refused, "{how}, {way}: {call} gives {line}");
        }
    }
    assert!(!out.contains("hunter2"), "{how}: {out}");
}

/// The text of the answer of a tool of `rythme mcp`.
fn mcp(place: &Place, tool: &str, args: &[(&str, &str)]) -> String {
    let args: Vec<String> = args.iter().map(|(k, v)| format!("{}:{}", quoted(k), quoted(v))).collect();
    let input = format!(
        "{}\n{}\n",
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{}}}"#,
        format_args!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"{tool}","arguments":{{{},"timeout_seconds":60}}}}}}"#,
            args.join(",")
        )
    );
    let out = place.fed(&["mcp"], false, &input);
    let reply = out.lines().filter_map(|l| rythme::lsp::json::Json::parse(l).ok()).find(|r| r.get("id").as_i64() == Some(2));
    let reply = reply.unwrap_or_else(|| panic!("no answer: {out}"));
    reply.get_path(&["result", "content"]).as_array().iter().filter_map(|c| c.get("text").as_str()).collect::<Vec<_>>().join("\n")
}

fn quoted(s: &str) -> String {
    rythme::lsp::json::Json::from(s).to_string()
}

fn stdout_of(doc: &str) -> String {
    let doc = rythme::lsp::json::Json::parse(doc).unwrap_or_else(|e| panic!("{e:?}: {doc}"));
    doc.get("stdout").as_str().unwrap().to_string()
}

#[test]
fn a_program_in_the_sandbox_touches_nothing() {
    let place = Place::new("all");
    let code = program(&place);
    std::fs::write(place.dir.join("all.ry"), &code).unwrap();
    let (tasks, prints): (Vec<&str>, Vec<&str>) = code.lines().partition(|l| !l.starts_with("print("));
    let tested = format!("{}\ntest \"all\"\n  {}\nend\n", tasks.join("\n"), prints.join("\n  "));
    std::fs::write(place.dir.join("tested.ry"), tested).unwrap();
    let before = place.files();
    for (args, variable) in [
        (&["run", "--sandbox", "all.ry"][..], false),
        (&["run", "--sandbox", "all.ry"], true),
        (&["run", "all.ry"], true),
        (&["all.ry"], true),
        (&["-e", &code], true),
        (&["test", "--sandbox", "tested.ry"], false),
        (&["test", "tested.ry"], true),
    ] {
        let how =
            format!("{} (variable: {variable})", args.iter().take(3).map(|a| a.lines().next().unwrap_or("")).collect::<Vec<_>>().join(" "));
        all_refused(&place.run(args, variable), &how);
    }
    all_refused(&place.fed(&["run", "--sandbox", "-"], false, &code), "standard input");
    all_refused(&place.fed(&["run", "-"], true, &code), "standard input and variable");
    all_refused(&place.fed(&["-"], true, &code), "standard input alone and variable");
    all_refused(&stdout_of(&place.run(&["run", "--sandbox", "--format", "json", "all.ry"], false)), "json");
    all_refused(&stdout_of(&place.run(&["run", "--format", "json", "all.ry"], true)), "json and variable");
    all_refused(&stdout_of(&mcp(&place, "run", &[("code", &code)])), "mcp run");
    all_refused(&stdout_of(&mcp(&place, "run", &[("file", "all.ry")])), "mcp run of a file");
    // Step by step, and in the debugger.
    let steps = "print(read_file(\"secret.txt\"))\nprint(run(\"x\"))\nprint(write_file(\"new.txt\" \"\"))\n";
    std::fs::write(place.dir.join("steps.ry"), steps).unwrap();
    let out = place.run(&["steps", "steps.ry"], true) + &mcp(&place, "steps", &[("code", steps)]);
    assert!(out.matches("not available in the sandbox").count() >= 6 && !out.contains("hunter2"), "{out}");
    let out = place.fed(&["debug", "steps.ry"], true, "run\n");
    assert!(out.matches("not available in the sandbox").count() >= 3 && !out.contains("hunter2"), "{out}");
    std::fs::remove_file(place.dir.join("steps.ry")).unwrap();
    assert_eq!(place.files(), before);
    let asked = place.server.accept();
    assert!(asked.is_err_and(|e| e.kind() == std::io::ErrorKind::WouldBlock), "a request left the sandbox");
}

/// The same calls do something outside of the sandbox: they are good calls.
#[test]
fn the_calls_work_outside_of_the_sandbox() {
    let place = Place::new("open");
    for (name, call) in CLOSED {
        // (These wait for somebody, or need the network or a window.)
        if matches!(*name, "serve" | "read_key" | "read_key_timeout" | "play" | "app") || call.contains("URL") {
            continue;
        }
        std::fs::write(place.dir.join("secret.txt"), "hunter2 = (\n").unwrap();
        let code = place.filled(&format!("async fn task() = {call}\nprint(await task())\n"));
        std::fs::write(place.dir.join("one.ry"), &code).unwrap();
        let out = place.run(&["one.ry"], false);
        assert!(out.starts_with("Ok(") || out.starts_with("Some(") || out == "true\n", "{call}: {out}");
    }
}

/// The error of a file shows its line: `use` opens no other file than programs.
#[test]
fn use_shows_no_secret() {
    let place = Place::new("use");
    let write = |name: &str, text: &str| std::fs::write(place.dir.join(name), text).unwrap();
    write("lib.ry", "fn one() = 1\n");
    write("good.ry", "use lib\nuse \"lib.ry\" as other\nprint(lib.one() + other.one())\n");
    let mut names = vec!["secret.txt"];
    if cfg!(unix) {
        #[cfg(unix)]
        std::os::unix::fs::symlink("secret.txt", place.dir.join("link.ry")).unwrap();
        names.push("link.ry");
    }
    for name in names {
        let code = format!("use \"{name}\"\nprint(1)\n");
        write("bad.ry", &code);
        let path = place.filled("DIR/");
        let away = format!("use \"{path}{name}\"\nprint(1)\n");
        let mut all = vec![
            place.run(&["run", "--sandbox", "bad.ry"], false),
            place.run(&["bad.ry"], true),
            place.run(&["check", "bad.ry"], true),
            place.run(&["test", "--sandbox", "bad.ry"], false),
            place.run(&["steps", "bad.ry"], true),
        ];
        all.extend(["run", "check", "test", "steps"].map(|tool| mcp(&place, tool, &[("code", &away)])));
        for out in all {
            assert!(out.contains("is not a Rythme file: in the sandbox") && !out.contains("hunter2"), "{name}: {out}");
        }
    }
    let out = mcp(&place, "run", &[("file", "secret.txt")]);
    assert!(out.is_empty(), "{out}");
    assert_eq!(place.run(&["run", "--sandbox", "good.ry"], false), "2\n");
    assert_eq!(stdout_of(&mcp(&place, "run", &[("file", "good.ry")])), "2\n");
}
