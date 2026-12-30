//! The command itself: what it refuses, where it writes, the other systems;
//! and the memory of the programs it makes.

mod common;

use std::path::Path;
use std::process::Output;

use common::{command, text, Temp, NATIVE};
use rythme::driver::Driver;
use rythme_native::{counts, cranelift::Cranelift, facts, program, Backend, Options, Refused, Target};

fn native(dir: &Path, args: &[&str]) -> Output {
    command(Path::new(NATIVE), dir).args(args).output().expect("it runs")
}

/// It fails with this exit code, says `what`, and leaves only `files`.
fn refused(dir: &Path, args: &[&str], code: i32, what: &str, files: &[&str]) {
    let out = native(dir, args);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(code), "{args:?}: {said}");
    assert!(said.contains(what), "{args:?} says:\n{said}");
    let mut left: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    assert_eq!(left, files, "{args:?}");
}

/// It ends at once, with its own exit code, whatever its tasks are doing.
#[test]
fn a_program_that_stops_while_its_tasks_run() {
    let dir = Temp::new();
    let tasks = "async fn t(n) = sum(map((1..n) fn(x) = len(\"{x}\")))\nfor i in 1..12 do _ = t(200000)\n";
    for (name, end) in [("error", "[1][5]"), ("exit", "exit(1)")] {
        std::fs::write(dir.join(&format!("{name}.ry")), format!("{tasks}{end}\n")).unwrap();
        assert!(native(dir.path(), &["build", &format!("{name}.ry")]).status.success());
    }
    let times: Vec<usize> = (0..200).collect();
    common::each(&times, |i| {
        let name = if i % 2 == 0 { "error" } else { "exit" };
        let vm = {
            let mut c = command(&common::vm(), dir.path());
            c.arg(format!("{name}.ry"));
            c
        };
        for (what, c) in [("rythme", vm), ("machine code", command(&dir.program(name), dir.path()))] {
            let out = common::wait(c, std::time::Duration::from_secs(60)).unwrap_or_else(|| panic!("{what}, {name}: it does not end"));
            assert_eq!(out.status.code(), Some(1), "{what}, {name}: {}", text(&out.stderr));
        }
    });
}

/// `serve` answers the requests, and stops at the first error of the program.
#[test]
fn a_program_that_serves() {
    use std::io::{BufRead, BufReader, Read, Write};
    let dir = Temp::new();
    let program = "seen = {n: 0}
fn page(r) = match r.path
  \"/\" -> \"{r.method} {seen.n}\"
  \"/list\" -> {status: 201 body: join(map(keys(r.query) fn(k) = \"{k}!\") \" \")}
  p -> [1][p]
end
serve(0 fn(r) = page(r))
";
    std::fs::write(dir.join("a.ry"), program).unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    let mut child = command(&dir.program("a"), dir.path()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    let mut said = BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    said.read_line(&mut line).unwrap();
    let address = line.split("http://").nth(1).and_then(|a| a.split(' ').next()).expect("an address").to_string();
    let ask = |path: &str| {
        let mut stream = std::net::TcpStream::connect(&address).unwrap();
        write!(stream, "GET {path} HTTP/1.1\r\nHost: test\r\n\r\n").unwrap();
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        let (head, body) = answer.split_once("\r\n\r\n").expect("an answer");
        (head.split(' ').nth(1).expect("a status").to_string(), body.to_string())
    };
    for _ in 0..50 {
        assert_eq!(ask("/"), ("200".into(), "GET 0".into()));
    }
    assert_eq!(ask("/list?a=1&b=2"), ("201".into(), "a! b!".into()));
    assert_eq!(ask("/wrong").0, "500");
    assert_eq!(child.wait().unwrap().code(), Some(1));
    let mut rest = String::new();
    said.read_to_string(&mut rest).unwrap();
    assert!(rest.contains("a.ry:5:12") && rest.contains("in `page` called at a.ry:7:17"), "{rest}");
}

/// 983,040 nested calls, the most that `rythme` allows.
#[test]
fn the_number_of_nested_calls() {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), "fn deep(n) = if n == 0 then 0 else 1 + deep(n - 1)\nprint(deep(983_039))\nprint(deep(983_040))\n")
        .unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    let out = command(&dir.program("a"), dir.path()).output().unwrap();
    assert_eq!((out.status.code(), text(&out.stdout)), (Some(1), "983039\n".to_string()));
    let said = text(&out.stderr);
    assert!(said.starts_with("error[E014]: too many nested calls (983040 calls in progress)"), "{said}");
    assert!(said.contains("in `deep` (\u{d7}40) called at a.ry:1:40") && said.contains("and 983000 more calls"), "{said}");
}

/// `rythme` also limits the values that the calls in progress hold; the
/// machine code only counts the calls, and each one has its place.
#[test]
fn a_function_that_holds_many_values() {
    let names: String = (0..50).map(|i| format!("  a{i} = n + {i}\n")).collect();
    let sum: Vec<String> = (0..50).map(|i| format!("a{i}")).collect();
    let program = format!(
        "fn f(n)\n{names}  r = {}\n  if n > 900_000 then return n end\n  r = f(n + 1)\n  r + a0 - n\nend\nprint(f(1))\n",
        sum.join(" + ")
    );
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), program).unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    assert_eq!(command(&dir.program("a"), dir.path()).output().unwrap().stdout, b"900001\n");
}

/// A function of the program that the language calls, which calls it again:
/// the calls nest on the stack until there is no room.
#[test]
fn calls_nested_through_the_language() {
    let program = |n: &str| {
        format!("fn down(f n) = if n == 0 then 0 else 1 + max_by([n], fn(k) = f(f, k - 1))\nfn same(f n) = if n == 0 then 0 else len(sort_by([n, n], fn(k) = f(f, k - 1))) + n - 2\nprint(same(same, {n}))\n")
    };
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), program("10")).unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    assert_eq!(command(&dir.program("a"), dir.path()).output().unwrap().stdout, b"10\n");
    let program = "fn down(n) = max_by([n], fn(k) = down(k + 1))\nprint(down(0))\n";
    std::fs::write(dir.join("a.ry"), program).unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    let out = command(&dir.program("a"), dir.path()).output().unwrap();
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.starts_with("error[E014]: too many nested calls ("), "{said}");
    assert!(said.contains("a.ry:1:14\n"), "{said}");
}

/// A wide function that is never nested in itself takes its place on the stack
/// once: the others may still nest as many calls as with `rythme`.
#[test]
fn a_wide_function_leaves_room_for_the_others() {
    let numbers = |n: usize| (0..n).map(|i| format!("n + {i}")).collect::<Vec<_>>().join(", ");
    let program = |n| {
        format!(
            "fn deep(n) = if n == 0 then 0 else 1 + deep(n - 1)\nfn wide(n) = print({})\nwide(int(\"3\"))\nprint(deep(900_000))\n",
            numbers(n)
        )
    };
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), program(600)).unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    let out = command(&dir.program("a"), dir.path()).output().unwrap();
    assert!(text(&out.stdout).ends_with(" 602\n900000\n"), "{}", text(&out.stderr));
    // So wide that the machine code would take all the memory to make.
    std::fs::remove_file(dir.program("a")).unwrap();
    std::fs::write(dir.join("a.ry"), program(3000)).unwrap();
    refused(dir.path(), &["build", "a.ry"], 1, "a.ry:2:4: not supported in machine code yet: code that holds this many values", &["a.ry"]);
}

/// Nothing calls them: they do not count.
#[test]
fn what_no_line_reaches_is_not_refused() {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), "fn all_of(xs) = len(xs)\nprint(1)\n").unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    assert_eq!(command(&dir.program("a"), dir.path()).output().unwrap().stdout, b"1\n");
}

#[test]
#[cfg(unix)]
fn the_output_is_a_usual_file() {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), "print(1)\n").unwrap();
    let source = std::fs::read(dir.join("a.ry")).unwrap();
    std::fs::create_dir(dir.join("folder")).unwrap();
    std::os::unix::fs::symlink("nowhere", dir.join("link")).unwrap();
    std::os::unix::fs::symlink("a.ry", dir.join("same")).unwrap();
    let _socket = std::os::unix::net::UnixListener::bind(dir.join("socket")).unwrap();
    let files = ["a.ry", "folder", "link", "same", "socket"];
    let no = |to: &str, what: &str| refused(dir.path(), &["build", "a.ry", "-o", to], 1, what, &files);
    no("folder", "`folder` is a folder");
    no("link", "`link` exists and is not a usual file");
    no("same", "`same` exists and is not a usual file");
    no("socket", "`socket` exists and is not a usual file");
    no("a.ry", "`a.ry` is a file of the program");
    no("folder/../a.ry", "is a file of the program");
    no("none/a", "cannot write `none/a`");
    no("..", "`..` is not the name of a file");
    no("", "`` is not the name of a file");
    no("new/", "cannot write `new/`");
    no("a.ry/a", "cannot write `a.ry/a`");
    no(NATIVE, "is this command itself");
    refused(dir.path(), &["object", "a.ry", "--target", "x86_64-unknown-linux-gnu", "-o", "link"], 1, "not a usual file", &files);
    assert_eq!(std::fs::read(dir.join("a.ry")).unwrap(), source);
    // A usual file is replaced, even while the program runs.
    std::fs::write(dir.join("a"), "old").unwrap();
    assert!(native(dir.path(), &["build", "a.ry", "-o", "a"]).status.success());
    assert_eq!(command(&dir.join("a"), dir.path()).output().unwrap().stdout, b"1\n");
}

#[test]
fn the_words_of_the_command() {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), "print(1)\n").unwrap();
    for (args, what) in [
        (&["build"][..], "rythme-native build FILE.ry"),
        (&["make", "a.ry"], "no command `make`"),
        (&["build", "a.ry", "-o"], "`-o` wants a word after it"),
        (&["object", "a.ry", "-o", "--target", "x"], "`-o` wants a word after it"),
        (&["object", "a.ry"], "which system?"),
        (&["build", "a.ry", "--target", "x"], "for this system only"),
    ] {
        refused(dir.path(), args, 2, what, &["a.ry"]);
    }
    refused(dir.path(), &["build", "b.ry"], 1, "b.ry", &["a.ry"]);
    // An error of the program itself, as `rythme` shows it.
    std::fs::write(dir.join("a.ry"), "print(1\n").unwrap();
    refused(dir.path(), &["build", "a.ry"], 1, "error[E", &["a.ry"]);
}

/// Names with spaces, as long as names can be, or that are not a text.
#[test]
#[cfg(unix)]
fn names_of_files() {
    use std::os::unix::ffi::OsStrExt;
    let dir = Temp::new();
    std::fs::create_dir(dir.join("a é")).unwrap();
    std::fs::write(dir.join("a é/b c.ry"), "print(1)\n").unwrap();
    let long = "n".repeat(255);
    for (output, made) in [(None, "b c"), (Some("a é/d e"), "a é/d e"), (Some(&*long), &*long)] {
        let mut args = vec!["build", "a é/b c.ry"];
        args.extend(output.iter().flat_map(|o| ["-o", o]));
        let out = command(Path::new(NATIVE), dir.path()).env("TMPDIR", dir.join("a é")).args(args).output().unwrap();
        assert!(out.status.success(), "{}", text(&out.stderr));
        assert_eq!(command(&dir.join(made), dir.path()).output().unwrap().stdout, b"1\n");
    }
    // (The temporary files are gone.)
    assert_eq!(std::fs::read_dir(dir.join("a é")).unwrap().count(), 2);
    let bad = std::ffi::OsStr::from_bytes(b"b\xff.ry");
    let out = command(Path::new(NATIVE), dir.path()).arg("build").arg(bad).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("is not valid UTF-8"), "{}", text(&out.stderr));
}

/// No linker, no compiler, no other command: nothing to install.
#[test]
fn without_any_tool() {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), "print(1)\n").unwrap();
    let out = command(Path::new(NATIVE), dir.path()).env("PATH", dir.path()).args(["build", "a.ry"]).output().unwrap();
    assert!(out.status.success(), "{}", text(&out.stderr));
    let ran = command(&dir.program("a"), dir.path()).output().unwrap();
    assert_eq!((ran.status.code(), text(&ran.stdout)), (Some(0), "1\n".to_string()));
}

/// The program made runs alone: not in the folder of its file, without it.
#[test]
fn the_program_needs_nothing() {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), "fn f(x) = 1 // x\nprint(f(0))\n").unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    std::fs::remove_file(dir.join("a.ry")).unwrap();
    let out = command(&dir.program("a"), Path::new("/")).env_clear().env("NO_COLOR", "1").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("1 | fn f(x) = 1 // x"), "{}", text(&out.stderr));
}

/// The words after the name of the program.
#[test]
fn the_words_given_to_the_program() {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), "words_given = args()\nprint(words_given len(args()) sum(map(drop(args() 1) int)))\n").unwrap();
    assert!(native(dir.path(), &["build", "a.ry"]).status.success());
    let out = command(&dir.program("a"), dir.path()).args(["\u{e9} a", "12", "-3"]).output().unwrap();
    assert_eq!(text(&out.stdout), "[\"\u{e9} a\" \"12\" \"-3\"] 3 9\n");
}

/// What an error leaves is what the calls in progress hold: not more after
/// more turns, and nothing at all when no error comes (`common::compare` looks
/// at it for every program).
#[test]
fn an_error_after_many_turns_leaves_no_more() {
    let left = |turns: usize, last: usize| {
        let program = format!(
            "fn work(xs i)
  ys = [..xs [i \"text {{i}}\"] ..map(xs fn(x) = [x i])]
  ys[0] = ys
  ys[-1] += [i]
  zs = ys
  zs += [ys[1]]
  match ys
    [a b ..rest] if i % 3 == 0 -> [a b]
    [_ ..rest] -> fold(rest [] fn(acc x) = push(take(acc 2) x))
  end
end
total = 0
kept = []
for i in 1..{turns} do
  kept = work([1 \"two\" [3]] i)
  if i == {last} then print(kept[99])
  total += len(kept)
end
print(total)
"
        );
        let dir = Temp::new();
        std::fs::write(dir.join("a.ry"), program).unwrap();
        let built = native(dir.path(), &["build", "a.ry"]);
        assert!(built.status.success(), "{}", text(&built.stderr));
        let mut out = command(&dir.program("a"), dir.path()).env("RYTHME_NATIVE_COUNT", "1").output().unwrap();
        (out.status.code(), common::left(&mut out).expect("a number"))
    };
    let (few, many) = (left(30, 30), left(30_000, 30_000));
    assert_eq!((few.0, few), (Some(1), many));
    assert!((1..100).contains(&few.1), "{few:?}");
    assert_eq!(left(30_000, 0), (Some(0), 0));
}

/// Large numbers and texts are freed: the memory does not grow with the turns.
#[test]
#[cfg(unix)]
fn the_memory_does_not_grow() {
    let dir = Temp::new();
    let file = "a.ry";
    std::fs::write(
        dir.join(file),
        "fn go(n, s, t) = if n == 0 then s else go(n - 1, \"{n} and {n}\", s)
big = 100000000000000000000
fn mix(n)
  a = big + n
  b = if n % 2 == 0 then a else a * a
  if b == a and \"{a}\" != \"x\" then a = b - a end
  a // 3
end
size = 0
for i in 1..2_000_000 do
  size = mix(i)
  shown = \"{i}\" + go(1, \"a\", \"b\")
end
print(size, go(3_000_000, \"a\", \"b\"))
turns = 0
while true do turns += 0 end
",
    )
    .unwrap();
    assert!(native(dir.path(), &["build", file]).status.success());
    let out = std::fs::File::create(dir.join("out")).unwrap();
    let mut child = command(&dir.program("a"), dir.path()).stdout(out).spawn().unwrap();
    // (It never ends: its memory is read once it has written its line.)
    for _ in 0..1200 {
        if std::fs::metadata(dir.join("out")).unwrap().len() > 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    // (The most it has held, or, on macOS, what it holds.)
    let id = child.id().to_string();
    let memory = match std::fs::read_to_string(format!("/proc/{id}/status")) {
        Ok(s) => s.lines().find_map(|l| l.strip_prefix("VmHWM:")).expect("its memory").trim().trim_end_matches(" kB").to_string(),
        Err(_) => String::from_utf8(std::process::Command::new("ps").args(["-o", "rss=", "-p", &id]).output().unwrap().stdout).unwrap(),
    };
    child.kill().unwrap();
    child.wait().unwrap();
    let written = std::fs::read_to_string(dir.join("out")).unwrap();
    assert!(written.starts_with("0 1 and 1"), "{written}");
    let memory: u64 = memory.trim().parse().expect("a number");
    assert!(memory < 20_000, "{memory} kB");
}

const SAMPLE: &str = "fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)
fn even(n) = n == 0 or odd(n - 1)
fn odd(n) = n != 0 and even(n - 1)
x = 1.5
for i in 1..10 do x = x * 2 + fib(i) end
print(\"{x} {even(10)}\", 100000000000000000000)
";

/// The machine code for other systems is made; nobody runs it here.
#[test]
fn object_files_for_other_systems() {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), SAMPLE).unwrap();
    let object = |target: &str| {
        let out = native(dir.path(), &["object", "a.ry", "--target", target, "-o", "a.o"]);
        (out.status.success(), text(&out.stderr))
    };
    for (target, start) in [
        ("x86_64-unknown-linux-gnu", &b"\x7fELF"[..]),
        ("aarch64-unknown-linux-gnu", b"\x7fELF"),
        ("aarch64-linux-android", b"\x7fELF"),
        ("x86_64-apple-darwin", b"\xcf\xfa\xed\xfe"),
        ("aarch64-apple-darwin", b"\xcf\xfa\xed\xfe"),
        ("aarch64-apple-ios", b"\xcf\xfa\xed\xfe"),
        ("x86_64-pc-windows-msvc", b"\x64\x86"),
        ("aarch64-pc-windows-msvc", b"\x64\xaa"),
    ] {
        let (made, said) = object(target);
        assert!(made, "{target}: {said}");
        let bytes = std::fs::read(dir.join("a.o")).unwrap();
        assert!(bytes.starts_with(start), "{target}: {:x?}", &bytes[..4]);
        std::fs::remove_file(dir.join("a.o")).unwrap();
    }
    for target in ["armv7-linux-androideabi", "wasm32-unknown-unknown", "i686-pc-windows-msvc", "nothing"] {
        let (made, said) = object(target);
        assert!(!made && said.contains(target) && !dir.join("a.o").exists(), "{target}: {said}");
    }
}

fn load(text: &str) -> (Temp, program::Program) {
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), text).unwrap();
    let p = program::load(&mut Driver::new(), &dir.join("a.ry")).expect("a program");
    (dir, p)
}

/// The same program gives the same bytes, and both levels of effort work.
#[test]
fn the_object_file_is_always_the_same() {
    let (_dir, p) = load(SAMPLE);
    let make = |optimize| match Cranelift.object(&p, &Target("x86_64-unknown-linux-gnu".into()), Options { optimize, windows: false }) {
        Ok(bytes) => bytes,
        Err(Refused::NotYet(n)) => panic!("{n}"),
        Err(Refused::Target(t)) => panic!("{t}"),
    };
    assert_eq!(make(true), make(true));
    assert!(!make(false).is_empty());
}

/// The table of the program is read as it was written.
#[test]
fn the_table_of_the_program() {
    use rythme_native::abi::{Callable, Change, Code, Constant, Ctor, Function, Info, Number, Pack, Question, Site, Step, Task, NONE};
    let info = Info {
        sources: vec![("é.ry".into(), "print(1)\n".into()), (String::new(), String::new())],
        constants: vec![
            Constant::Big("-12".into()),
            Constant::Text("a\nb".into()),
            Constant::Symbol("s".into()),
            Constant::Variant(4),
            Constant::Function(1),
            Constant::Native("len".into()),
            Constant::Ctor(2),
        ],
        questions: vec![
            Question::Int(-1),
            Question::Float(-0.5),
            Question::Constant(2),
            Question::Between(Number::Int(i64::MIN), Number::Float(1.5)),
            Question::Starts("Mr ".into()),
        ],
        globals: vec!["x".into()],
        known: vec!["f".into(), "g".into()],
        given: vec![vec![("x".into(), (0, 1, 2))], vec![]],
        natives: vec!["print".into()],
        changes: vec![Change {
            op: 1,
            at: (0, 1, 2),
            steps: vec![Step::Index((1, 2, 3), (4, 5, 6)), Step::Field(1, (7, 8, 9))],
            small: true,
        }],
        ctors: vec![Ctor {
            name: "Money".into(),
            stored: "Money#1".into(),
            type_name: "Money".into(),
            type_stored: "Money#1".into(),
            index: 0,
            fields: vec!["value".into()],
            rule: Some((0, 5, 9)),
            check: Some(1),
        }],
        shapes: vec![vec!["x".into(), "y".into()], vec![]],
        names: vec!["x".into(), "é".into()],
        functions: vec![Function { name: "f".into(), clauses: vec![(1, 2, 3), (4, 5, 6)] }],
        callables: vec![Callable {
            name: "f".into(),
            at: (1, 2, 3),
            params: vec!["x: Int".into(), "y".into()],
            defaults: vec![(4, 5, 6)],
            ret: "Int".into(),
        }],
        width: 3,
        sites: vec![Site { at: (0, 1, 2), extra: (3, 4, u32::MAX), function: NONE, file: 1, hidden: true, held: 0 }],
        codes: vec![Code { kept: Some(8), calls: vec![(9, 0)] }, Code { kept: None, calls: vec![] }],
        frame: 144,
        once: 32,
        tasks: vec![Task { name: "t".into(), constant: 4, reads: vec![0], apart: true }],
        again: vec![Some(vec![0]), None],
        helds: vec![vec![16, 32], vec![]],
        cells: 3,
    };
    let mut bytes = Vec::new();
    info.put(&mut bytes);
    let mut from = &bytes[..];
    assert_eq!(Info::take(&mut from), info);
    assert!(from.is_empty());
}

/// The plan of the counts is checked, and the check sees a broken plan.
#[test]
fn a_broken_plan_is_seen() {
    let small = "fn f(a, b)
  c = a + b
  if c == a then c = b + c end
  while c != a do
    c = \"{c}\" + a
    print(c, c)
    if c == b then return c end
  end
  f(c, a)
end
f(\"a\", \"b\")
";
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    let texts = files.iter().filter(|f| f.is_file()).map(|f| std::fs::read_to_string(f).unwrap());
    let mut broken = 0;
    for text in texts.filter(|t| !t.lines().any(|l| l.starts_with("use "))).chain([small.to_string()]) {
        broken += broken_plans(&text);
    }
    println!("{broken} broken plans, all seen");
    assert!(broken > 600, "only {broken} broken plans");
}

/// Breaks the plan of each body of a program, one owner at a time.
fn broken_plans(text: &str) -> usize {
    let (_dir, p) = load(text);
    let facts = facts::find(&p).unwrap_or_else(|n| panic!("{n}"));
    let mut broken = 0;
    for id in &facts.order {
        let (body, kinds) = (id.body(&p), &facts.codes[id].vals);
        let plan = counts::of(body, kinds);
        counts::check(body, kinds, &plan).expect("a good plan");
        // (Without an end, nothing says when a value was to be freed.)
        if body.order().iter().all(|b| !body.blocks[b.0 as usize].end.gotos().is_empty()) {
            continue;
        }
        for b in body.order().iter().map(|b| b.0 as usize) {
            for change in 0..plan[b].insts.len() + plan[b].jumps.len() + 1 {
                for more in [true, false] {
                    let mut plan = plan.clone();
                    let (insts, jumps) = (plan[b].insts.len(), plan[b].jumps.len());
                    let c = match change {
                        i if i < insts => &mut plan[b].insts[i],
                        i if i < insts + jumps => &mut plan[b].jumps[i - insts],
                        _ => &mut plan[b].end,
                    };
                    // One owner forgotten, or counted once too many.
                    let changed = if more { c.drop.pop().map(drop) } else { c.dup.pop().map(drop) };
                    if changed.is_some() {
                        broken += 1;
                        assert!(counts::check(body, kinds, &plan).is_err(), "b{b}, change {change}, not seen: {plan:#?}");
                    }
                }
            }
        }
    }
    broken
}

/// The machine code relies on the kind of value that a function of the
/// language gives: tried here on many arguments, with `rythme`.
#[test]
fn what_the_functions_of_the_language_give() {
    use rythme::{builtins::BUILTINS, source::Span, value::Value};
    use rythme_native::kinds::{native, Bounds, Kind};
    /// What this value is, and nothing more.
    fn exact(v: &Value) -> Kind {
        match v {
            Value::Unit => Kind::Unit,
            Value::Bool(_) => Kind::Bool,
            Value::Int(n) => Kind::Small(Bounds::one(*n)),
            Value::Float(_) => Kind::Float,
            Value::List(l) => Kind::list(l.iter().fold(Kind::Never, |k, x| k.join(exact(x)))),
            _ => Kind::Any,
        }
    }
    fn is(v: &Value, k: Kind) -> bool {
        match (v, k) {
            (_, Kind::Any) | (Value::Unit, Kind::Unit) | (Value::Bool(_), Kind::Bool) | (Value::Float(_), Kind::Float) => true,
            (Value::Int(n), Kind::Small(s)) => s.lo <= *n && *n <= s.hi,
            (Value::List(l), Kind::List(of)) => l.iter().all(|x| is(x, of.element())),
            _ => false,
        }
    }
    let values = [
        "()",
        "true",
        "0",
        "2",
        "-1",
        "2 ** 70",
        "0.5",
        "9.0",
        "\"\"",
        "\"3\"",
        "\"b a\\nc\"",
        ":b",
        "[]",
        "[2 1 2]",
        "[1.5 2]",
        "[\"b\" \"a\"]",
        "[[1 2] [3 4]]",
        "{x: 1}",
        "Some([1])",
        "None",
        "Err(2)",
        "set([2 1])",
        "dict([[1 2]])",
        "channel()",
        "task()",
        "is_even",
        "abs",
    ];
    let source = format!("[{}]", values.join(" "));
    let mut d = Driver::new();
    d.interp.sandboxed = true;
    let dir = Temp::new();
    std::fs::write(dir.join("a.ry"), format!("async fn task() = 1\nall = {source}\n")).unwrap();
    let m = d.load_file(&dir.join("a.ry")).expect("a program");
    let (mut tried, mut never) = (0, Vec::new());
    for b in BUILTINS.iter().filter(|b| !["print", "args", "time"].contains(&b.name)) {
        let before = tried;
        // (Again for each one: `close` closes the channel.)
        d.interp.exec_items(&m.items, rythme::interp::Mode::Run).expect("the values");
        let all = d.interp.globals.values().find_map(|v| match v {
            Value::List(l) if l.len() == values.len() => Some(l.as_slice().to_vec()),
            _ => None,
        });
        let all = all.expect("the values");
        for n in b.min..=b.max.min(3) {
            for i in 0..all.len().pow(n as u32) {
                let args: Vec<Value> = (0..n).map(|k| all[i / all.len().pow(k as u32) % all.len()].clone()).collect();
                let kinds: Vec<Kind> = args.iter().map(exact).collect();
                let kind = native(b.name, &kinds, Kind::Any);
                if kind == Kind::Any {
                    continue;
                }
                let Ok(v) = (b.func)(&mut d.interp, &args, Span::default()) else { continue };
                tried += 1;
                assert!(is(&v, kind), "`{}` gives {}, not {kind:?}, for {kinds:?}", b.name, v.repr());
            }
        }
        if tried == before && native(b.name, &[Kind::LIST, Kind::Any, Kind::Any], Kind::Any) != Kind::Any {
            never.push(b.name);
        }
    }
    println!("{tried} calls");
    assert!(tried > 1000, "only {tried} calls");
    assert!(never.is_empty(), "no call of these works: {never:?}");
}
