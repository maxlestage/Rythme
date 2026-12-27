//! `rythme test`: folders, filters, summaries, the watch mode, property tests
//! with shrinking, and the reports of `assert_eq`.

mod common;

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::{fails, ok, rythme, Run};

/// A folder of files for one test, removed at the end.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str, files: &[(&str, &str)]) -> Dir {
        let dir = std::env::temp_dir().join(format!("rythme-testing-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let path = dir.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        Dir(dir)
    }

    fn path(&self, p: &str) -> String {
        self.0.join(p).to_string_lossy().into_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn test_code(code: &str, extra: &[&str]) -> Run {
    let dir = Dir::new(&format!("code-{:x}", code.len() * 31 + code.bytes().map(usize::from).sum::<usize>()), &[("t.ry", code)]);
    let file = dir.path("t.ry");
    let mut args = vec!["test", file.as_str()];
    args.extend(extra);
    rythme(&args)
}

#[test]
fn a_folder_runs_every_file_with_tests() {
    let dir = Dir::new(
        "folder",
        &[
            ("a.ry", "fn double(x) = x * 2\ntest \"double\" = assert_eq(double(2) 4)\ntest \"zero\" = assert_eq(double(0) 0)\n"),
            ("sub/b.ry", "test \"wrong\" = assert_eq(1 + 1 3)\n"),
            ("c.ry", "print(\"no tests here\")\n"),
            (".hidden/d.ry", "test \"hidden\" = assert(false)\n"),
            ("broken.ry", "test \"broken\" = assert_eq(unknown_name 1)\n"),
        ],
    );
    let r = rythme(&["test", &dir.path("")]);
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.contains("Running 2 test(s) of"), "{}", r.stdout);
    assert!(r.stdout.contains("a.ry") && r.stdout.contains("b.ry"), "{}", r.stdout);
    assert!(!r.stdout.contains("hidden") && !r.stdout.contains("no tests here"), "{}", r.stdout);
    assert!(r.stdout.contains("broken.ry: the file has errors"), "{}", r.stdout);
    assert!(r.stderr.contains("error[E003]"), "{}", r.stderr);
    assert!(r.stdout.contains("Failed tests:\n  ✗ wrong ("), "{}", r.stdout);
    assert!(r.stdout.contains("3 file(s), 3 test(s): 2 passed, 1 failed, 1 file(s) with errors ("), "{}", r.stdout);
    assert!(r.stdout.trim_end().ends_with(" ms)") || r.stdout.trim_end().ends_with(" s)"), "the summary gives the time: {}", r.stdout);

    // Several files, one of them twice.
    let r = rythme(&["test", &dir.path("a.ry"), &dir.path("sub"), &dir.path("a.ry")]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("2 file(s), 3 test(s): 2 passed, 1 failed ("), "{}", r.stdout);

    // A folder without tests.
    let empty = Dir::new("empty", &[("x.ry", "print(1)\n")]);
    let r = rythme(&["test", &empty.path("")]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("No file with tests"), "{}", r.stdout);
}

#[test]
fn one_file_shows_what_it_always_showed() {
    let r = test_code("test \"good\" = assert_eq(1 + 1 2)\ntest \"bad\" = assert_eq(1 + 1 3)\n", &[]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.starts_with("Running 2 test(s)\n  ✓ good\n  ✗ bad\n"), "{}", r.stdout);
    assert!(r.stdout.contains("2 test(s): 1 passed, 1 failed ("), "{}", r.stdout);
    assert!(!r.stdout.contains("Failed tests"), "one failure is not listed again: {}", r.stdout);
    let r = test_code("x = 1\n", &[]);
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("No tests found"), "{}", r.stdout);
}

#[test]
fn a_filter_selects_tests_by_name() {
    let code =
        "test \"Addition works\" = assert_eq(1 + 1 2)\ntest \"subtraction\" = assert_eq(1 - 1 1)\ntest \"more addition\" = assert(true)\n";
    let r = test_code(code, &["--filter", "addition"]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.starts_with("Running 2 of 3 test(s)\n"), "{}", r.stdout);
    assert!(!r.stdout.contains("subtraction"), "{}", r.stdout);
    assert!(r.stdout.contains("2 test(s): 2 passed, 0 failed, 1 left out by the filter ("), "{}", r.stdout);
    let r = test_code(code, &["-f", "SUB", "--filter=works"]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("2 test(s): 1 passed, 1 failed, 1 left out by the filter"), "{}", r.stdout);
    let r = test_code(code, &["--filter", "nothing"]);
    assert_eq!(r.code, 1, "a filter that selects nothing is a mistake");
    assert_eq!(r.stdout, "No test name contains `nothing`.\n");
    let r = common::rythme_lang("fr", &["test", "--filtre", "x"]);
    assert_eq!(r.code, 2, "{}", r.stderr);
}

#[test]
fn options_and_mistakes() {
    let r = test_code("test \"args\" = assert_eq(args() [\"a\" \"--b\"])\n", &["--", "a", "--b"]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let r = rythme(&["test"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("rythme test ."), "{}", r.stderr);
    let r = test_code("test \"x\" = true\n", &["--wach"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("`--watch`"), "{}", r.stderr);
    let r = test_code("test \"x\" = true\n", &["--seed", "-3"]);
    assert_eq!(r.code, 2);
    let r = test_code("test \"x\" = true\n", &["--seed"]);
    assert_eq!(r.code, 2);
    let r = rythme(&["test", "no-such-file-anywhere.ry"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("error[E017]"), "{}", r.stderr);
    let r = test_code("test \"x\" = true\n", &["--seed", "random"]);
    assert_eq!(r.code, 0);
    assert!(r.stdout.starts_with("Seed: "), "{}", r.stdout);
    let r = common::rythme_lang("fr", &["test", "--seed", "abc", "x.ry"]);
    assert!(r.stderr.contains("la graine doit"), "{}", r.stderr);
}

/// Runs one property test and returns the error output.
fn property(code: &str, extra: &[&str]) -> String {
    let r = test_code(&format!("test \"property\" = {code}\n"), extra);
    assert_eq!(r.code, 1, "{code} should fail:\n{}{}", r.stdout, r.stderr);
    r.stderr
}

#[test]
fn failing_values_are_simplified() {
    let e = property("check_all(fn(x) = x < 10 ints())", &[]);
    assert!(e.contains("error[E015]: the property is false for 10\n"), "{e}");
    assert!(e.contains("seed 42"), "{e}");
    let e = property("check_all(fn(x) = x > -7 or x < -20 ints())", &[]);
    assert!(e.contains("false for -7\n"), "towards 0 from below: {e}");
    let e = property("check_all(fn(x) = x < 50 ints(20 100))", &[]);
    assert!(e.contains("false for 50\n"), "{e}");
    let e = property("check_all(fn(l) = len(l) < 3 lists_of(ints()))", &[]);
    assert!(e.contains("false for [0 0 0]\n"), "{e}");
    let e = property("check_all(fn(l) = not contains(l 3) lists_of(ints(0 5)))", &[]);
    assert!(e.contains("false for [3]\n"), "{e}");
    let e = property("check_all(fn(s) = len(s) < 4 texts())", &[]);
    assert!(e.contains("false for \"aaaa\"\n"), "{e}");
    let e = property("check_all(fn(c) = c != \"b\" one_of([\"a\" \"b\" \"c\"]))", &[]);
    assert!(e.contains("false for \"b\"\n"), "{e}");
    let e = property("check_all(fn(b) = not b bools())", &[]);
    assert!(e.contains("false for true\n"), "{e}");
    let e = property("check_all(fn(r) = r.x < 3 or r.y < 4 records_of({x: ints(0 9) y: ints(0 9)}))", &[]);
    assert!(e.contains("false for {x: 3 y: 4}\n"), "{e}");
    let e = property("check_all(fn(x) = x < 0.5, floats(0, 1))", &[]);
    assert!(e.contains("error[E015]: the property is false for 0.5"), "{e}");
    let e = property("check_all(fn(l) = len(l) < 2 lists_of(texts()))", &[]);
    assert!(e.contains("false for [\"\" \"\"]\n"), "{e}");
}

#[test]
fn generators_of_whole_numbers_have_no_size_limit() {
    let e = property("check_all(fn(x) = x > 10**20 ints(10**20 10**21))", &[]);
    assert!(e.contains("false for 100000000000000000000\n"), "the simplest value is the bound closest to 0: {e}");
    let e = property("check_all(fn(x) = x < 10**20 ints(-(10**30) 10**30))", &[]);
    assert!(e.contains("error[E015]: the property is false for 1"), "{e}");
    let code = "l = sample(ints(10**20 10**20 + 5) 50)\nprint(len(l) all(l fn(x) = x >= 10**20 and x <= 10**20 + 5))\n";
    let dir = Dir::new("big-sample", &[("t.ry", code)]);
    let r = rythme(&[dir.path("t.ry").as_str()]);
    assert_eq!(r.stdout, "50 true\n", "{}", r.stderr);
}

#[test]
fn properties_given_as_blocks_and_symbols() {
    // Ruby style: the property as a block, after the generator (and the number of cases).
    let e = property("check_all(ints(0 100) fn(x) = x < 10)", &[]);
    assert!(e.contains("error[E015]: the property is false for 10\n"), "{e}");
    let e = property("check_all(ints() 50 fn(x) = is_odd(x))", &[]);
    assert!(e.contains("false for 0\n") && e.contains("of 50"), "{e}");
    let e = property("check_all(one_of([:ok :error :later]) fn(s) = s != :later)", &[]);
    assert!(e.contains("false for :later\n"), "{e}");
    let r = test_code("test \"blocks\" = check_all(lists_of(ints()) 30 fn(l) = reverse(reverse(l)) == l)\n", &["--filter", "block"]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
}

#[test]
fn the_seed_gives_the_same_values() {
    let code = "check_all(fn(x) = x < 1000 ints(0 1000000))";
    let first = property(code, &["--seed", "5"]);
    assert_eq!(first, property(code, &["--seed", "5"]));
    assert!(first.contains("seed 5"), "{first}");
    let other = property(code, &["--seed", "6"]);
    assert!(other.contains("seed 6"), "{other}");
    // Simplified, it is the same value whatever the seed.
    assert!(first.contains("false for 1000\n") && other.contains("false for 1000\n"), "{first}{other}");
    // `sample` too.
    let dir = Dir::new("sample", &[("s.ry", "test \"s\"\n  print(sample(ints() 5))\n  true\nend\n")]);
    let run = |seed: &str| rythme(&["test", &dir.path("s.ry"), "--seed", seed]).stdout.lines().nth(1).unwrap_or_default().to_string();
    assert_eq!(run("1"), run("1"));
    assert_ne!(run("1"), run("2"));
}

#[test]
fn errors_inside_a_property_show_the_value() {
    let e = property("check_all(fn(x) = assert_eq(x * 2 x + 2) ints())", &[]);
    assert!(e.contains("error[E015]: the property fails for 0: assertion failed: the values are different"), "{e}");
    assert!(e.contains("got:      0") && e.contains("expected: 2"), "{e}");
    let e = property("check_all(fn(x) = 100 // x > -1000 ints())", &[]);
    assert!(e.contains("the property fails for 0: "), "{e}");
    let e = property("check_all(fn(x) = if x > 3 then fail(\"too big\") else true ints())", &[]);
    assert!(e.contains("error[E021]: the property fails for 4: too big"), "{e}");
    // `None` and `Err(...)` fail; `Some(...)`, `Ok(...)` and `()` pass.
    let e = property("check_all(fn(x) = if x > 2 then None else Some(x) ints())", &[]);
    assert!(e.contains("the property gives None for 3"), "{e}");
    let r = test_code(
        "test \"p\" = check_all(fn(x) = assert(x == x) ints())\ntest \"q\" = check_all(fn(t) = parse_int(\"{t}\") ints())\n",
        &[],
    );
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
}

/// A property that goes too deep stops at once with E014: simplifying the
/// value would go as deep again, and again for each `check_all` around it.
#[test]
fn a_property_that_goes_too_deep_stops_at_once() {
    let started = std::time::Instant::now();
    let e = property("deep(1)\nfn deep(n) = if n > 50000000 then true else check_all(fn(x) = deep(n + 1) bools() 1)", &[]);
    assert!(e.contains("error[E014]: too many nested calls"), "{e}");
    assert!(started.elapsed().as_secs() < 60, "{:?}", started.elapsed());
    let e = property("check_all(fn(x) = deep(x + 100000000) > 0 ints())\nfn deep(n) = if n == 0 then 0 else 1 + deep(n - 1)", &[]);
    assert!(e.contains("error[E014]: too many nested calls"), "{e}");
}

#[test]
fn generators_are_checked() {
    ok("print(ints(1 6) bools())", "{generator: \"ints\" min: 1 max: 6} {generator: \"bools\"}");
    ok("print(len(sample(ints() 7)) all(sample(ints(3 5) 200) fn(x) = x >= 3 and x <= 5))", "7 true");
    ok("print(all(sample(floats(-0.5 0.5) 200) fn(x) = x >= -0.5 and x <= 0.5))", "true");
    ok("print(all(sample(texts(3) 200) fn(t) = len(t) <= 3) all(sample(lists_of(bools() 2) 100) fn(l) = len(l) <= 2))", "true true");
    ok("print(all(sample(one_of([1 2]) 50) fn(x) = x == 1 or x == 2) sample(ints() 0))", "true []");
    ok("print(sample(records_of({a: one_of([7])}) 2))", "[{a: 7} {a: 7}]");
    ok("check_all(fn(x) = x == x ints())\nprint(\"ok\")", "ok");
    fails("ints(5 1)", "E023");
    fails("ints(1)", "E023");
    fails("texts(2000)", "E023");
    fails("lists_of(ints(), -1)", "E023");
    fails("one_of([])", "E023");
    fails("records_of({a: 1})", "E023");
    fails("floats(0 float(\"inf\"))", "E023");
    fails("check_all(fn(x) = true {a: 1})", "E023");
    fails("check_all(fn(x) = true {generator: \"ints\" min: 3 max: 1})", "E023");
    fails("check_all(fn(x) = true ints() 0)", "E023");
    fails("check_all(fn(x) = 5 ints())", "E005");
    fails("sample(5)", "E005");
    fails("check_all(fn(x) = true 5)", "E005");
    fails("check_all(fn(a b) = true ints())", "E004");
    // Generators inside generators, made by hand, deep.
    fails("g = fold(1..100 ints() fn(g _) = {generator: \"lists_of\" of: g max_length: 1})\ncheck_all(fn(x) = true g)", "E023");
}

#[test]
fn a_test_with_a_property_can_fail() {
    // The checker knows that `check_all` checks something (no W007).
    let dir = Dir::new("w007", &[("p.ry", "test \"p\" = check_all(fn(x) = x == x ints())\n")]);
    let r = rythme(&["check", &dir.path("p.ry")]);
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("no problems found"), "{}{}", r.stdout, r.stderr);
}

#[test]
fn assert_eq_says_where_values_differ() {
    let e = fails("assert_eq([1 2 {name: \"Bob\" age: 3}] [1 2 {name: \"Bo\" age: 3}])", "E015").stderr;
    assert!(e.contains("first difference at [2].name: got \"Bob\", expected \"Bo\""), "{e}");
    let e = fails("assert_eq([1 2 3] [1 2])", "E015").stderr;
    assert!(e.contains("the list has 3 element(s), 2 expected") && e.contains("in excess from [2]: 3"), "{e}");
    let e = fails("assert_eq({a: 1} {a: 1 b: 2})", "E015").stderr;
    assert!(e.contains("missing field(s): b"), "{e}");
    let e = fails("assert_eq({a: [1 \"2\"]} {a: [1 2]})", "E015").stderr;
    assert!(e.contains("first difference at a[1]: got \"2\", expected 2, which are of different types: Text and Int"), "{e}");
    let e = fails("assert_eq(\"hello world\" \"hello World\")", "E015").stderr;
    let expected = e.lines().find(|l| l.contains("expected: ")).unwrap();
    let mark = e.lines().find(|l| l.contains("^ first difference: character 7")).unwrap();
    assert_eq!(mark.find('^'), expected.find('W'), "{e}");
    let e = fails("assert_eq(\"a\\nb\\nc\" \"a\\nB\\nc\")", "E015").stderr;
    assert!(e.contains("first different line: line 2\n") && e.contains("got:      \"b\""), "{e}");
    let r = common::rythme_lang("fr", &["-e", "assert_eq([1], [2])"]);
    assert!(r.stderr.contains("première différence en [0] : obtenu 1, attendu 2"), "{}", r.stderr);
}

/// A command that goes on (`--watch`), and the lines it writes.
struct Watching {
    child: std::process::Child,
    lines: std::sync::mpsc::Receiver<String>,
    seen: Vec<String>,
}

impl Watching {
    fn new(dir: &Dir, args: &[&str]) -> Watching {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
            .args(args)
            .current_dir(&dir.0)
            .env("RYTHME_LANG", "en")
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("run rythme");
        let (tx, lines) = std::sync::mpsc::channel();
        let stdout = child.stdout.take().unwrap();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Watching { child, lines, seen: Vec::new() }
    }

    #[track_caller]
    fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline {
            if let Ok(line) = self.lines.recv_timeout(Duration::from_millis(100)) {
                let found = line.contains(text);
                self.seen.push(line);
                if found {
                    return;
                }
            }
        }
        panic!("no {text:?} in:\n{}", self.seen.join("\n"));
    }
}

impl Drop for Watching {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn watch_runs_the_tests_again_when_a_file_changes() {
    let dir = Dir::new("watch", &[("w.ry", "test \"one\" = assert_eq(1 1)\n")]);
    let mut watching = Watching::new(&dir, &["test", "--watch", "."]);
    watching.wait_for("Watching");
    // A change of size is seen even when the clock of the file system is coarse.
    std::fs::write(dir.path("w.ry"), "test \"one\" = assert_eq(1 1)\ntest \"two\" = assert_eq(2 3)\n").unwrap();
    watching.wait_for("w.ry changed");
    watching.wait_for("1 file(s), 2 test(s): 1 passed, 1 failed");
    // A change made while the tests run is seen after them.
    std::fs::write(dir.path("w.ry"), "test \"slow\" = assert_eq(sleep(2) ())\n").unwrap();
    watching.wait_for("w.ry changed");
    std::thread::sleep(Duration::from_millis(1000));
    std::fs::write(dir.path("w.ry"), "test \"end\" = assert_eq(1 1)\ntest \"more\" = assert(true)\n").unwrap();
    watching.wait_for("1 test(s)");
    watching.wait_for("w.ry changed");
    watching.wait_for("2 test(s): 2 passed");
}

#[test]
fn run_watch_runs_the_program_again_when_one_of_its_files_changes() {
    let dir =
        Dir::new("run-watch", &[("w.ry", "use lib\nprint(\"value\" lib.v() args())\n"), ("lib.ry", "fn v() = 1\n"), ("other.ry", "")]);
    let mut watching = Watching::new(&dir, &["run", "--watch", "w.ry", "a b", "--x"]);
    watching.wait_for("value 1 [\"a b\" \"--x\"]");
    watching.wait_for("Watching 2 file(s)");
    std::fs::write(dir.path("lib.ry"), "fn v() = 22\n").unwrap();
    watching.wait_for("lib.ry changed: running again");
    watching.wait_for("value 22 [\"a b\" \"--x\"]");
    // Named once, even when it is missing for a moment.
    std::fs::remove_file(dir.path("lib.ry")).unwrap();
    watching.wait_for("lib.ry changed");
    watching.wait_for("Watching 3 file(s)"); // with `other.ry`, which may become the one missing
    std::fs::write(dir.path("lib.ry"), "fn v() = 5\n").unwrap();
    watching.wait_for("value 5");
    assert!(!watching.seen.join("\n").contains("lib.ry, lib.ry"), "{:?}", watching.seen);
    // An error does not end the watch.
    std::fs::write(dir.path("lib.ry"), "fn v( = 1\n").unwrap();
    watching.wait_for("lib.ry changed");
    watching.wait_for("Watching");
    // A program that never ends is stopped, and runs again.
    std::fs::write(dir.path("lib.ry"), "fn v() = 3\nprint(\"for a long time\")\nsleep(1000)\n").unwrap();
    watching.wait_for("for a long time");
    std::fs::write(dir.path("lib.ry"), "fn v() = 4\n").unwrap();
    watching.wait_for("lib.ry changed");
    watching.wait_for("value 4");
    // Another file of the folder is not one of the program.
    watching.wait_for("Watching 2 file(s)");
    std::fs::write(dir.path("other.ry"), "print(\"other\")\n").unwrap();
    std::thread::sleep(Duration::from_millis(1200));
    assert!(watching.lines.try_recv().is_err());
    let r = rythme(&["run", "--watch", "missing.ry"]);
    assert!(r.code == 1 && r.stderr.contains("E017"), "{}", r.stderr);
    for args in [&["run", "--watch", "-"][..], &["run", "--watch", "--format", "json", "w.ry"], &["run", "--watch"]] {
        let r = rythme(args);
        assert!(r.code == 2 && r.stdout.is_empty(), "{args:?}: {} {}", r.code, r.stderr);
    }
}

#[test]
fn tests_see_the_names_as_the_program_makes_them() {
    let code = "total = 0\nfor x in [1 2 3] do\n  print(\"adding {x}\")\n  total += x\nend\nif total > 5 then total = total * 10\nprint(\"not run\")\ntest \"the total\" = assert_eq(total 60)\n";
    let r = test_code(code, &[]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(!r.stdout.contains("adding") && !r.stdout.contains("not run"), "{}", r.stdout);
}

#[test]
fn tests_do_not_talk_with_the_outside() {
    // A game that asks, ends or waits: its tests run, and it does not.
    let test = "fn double(x) = x * 2\ntest \"double\" = assert_eq(double(2) 4)\n";
    let ask = "guess = 0\nfn ask() = int(input(\"Guess: \"))\nwhile guess != 7 do guess = ask()\n";
    let quit = "n = 0\nwhile true do\n  n += 1\n  if n == 3 then exit(0)\nend\n";
    let wait = "n = 0\nwhile true do\n  n += 1\n  sleep(0.1)\nend\n";
    for game in [ask, quit, wait] {
        let r = test_code(&format!("{game}{test}"), &[]);
        assert_eq!(r.code, 0, "{game}\n{}{}", r.stdout, r.stderr);
        assert!(r.stdout.contains("1 passed"), "{}", r.stdout);
    }
}

#[test]
fn only_what_really_uses_the_outside_does_not_run() {
    // Tasks, and fields that have the name of a built-in function, run.
    let code = "async fn f(x) = x * 2\ntotal = 0\nfor i in 1..3 do total += await f(i)\nfor r in await_all(map(1..3 f)) do total += r\n\
        door = {exit: fn(n) = n + 1  read: 4}\nn = 0\nif true then n = door.exit(door.read)\n\
        test \"total\" = assert_eq([total n] [24 5])\n";
    let r = test_code(code, &[]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    // A file is not read, and the names keep the values they had.
    let code = "seen = 0\nlong = 0\nfor l in [\"a\" \"b\"] do\n  seen += 1\n  long += len(unwrap(read_file(\"missing.txt\")))\nend\n\
        test \"names\" = assert_eq([seen long] [0 0])\n";
    let r = test_code(code, &[]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
}

#[test]
fn what_misses_the_input_does_not_stop_the_tests() {
    // `names` stays empty: the second loop fails before its `sleep`.
    let code = "names = []\nwhile len(names) < 2 do names = push(names input(\"\"))\nlongest = \"\"\nfor i in 0..1 do\n  \
        if len(names[i]) > len(longest) then longest = names[i]\n  sleep(0.01)\nend\ntest \"sum\" = assert_eq(1 + 1 2)\n";
    let r = test_code(code, &[]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    // A definition that needs it says why.
    let r = test_code(
        "names = []\nwhile len(names) < 2 do names = push(names input(\"\"))\none = names[0]\ntest \"a\" = assert_eq(one 1)\n",
        &[],
    );
    assert!(r.code == 1 && r.stderr.contains("a name may miss the value"), "{}{}", r.stdout, r.stderr);
}

/// The last call of a `return` in a test runs there: a test is not a function
/// that the call could replace.
#[test]
fn a_test_can_return_a_call() {
    let r = test_code(
        "fn f(x) = x\ntest \"t\"\n  g = fn() = f(3)\n  assert_eq(g() 3)\n  for x in [1 2] do return g()\n  assert(false)\nend\n",
        &[],
    );
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
}

/// A test runs once, however its file is reached.
#[test]
fn the_tests_of_a_used_file_run_once() {
    let dir = Dir::new(
        "once",
        &[
            ("lib.ry", "fn one() = 1\ntest \"lib\" = one() == 1\n"),
            ("a.ry", "use lib\nuse \"lib.ry\"\nuse \"./lib\" as other\ntest \"a\" = lib.one() + one() + other.one() == 3\n"),
            ("z.ry", "use lib\ntest \"z\" = lib.one() == 1\n"),
        ],
    );
    // One file: with the tests of the files it uses, as always.
    let r = rythme(&["test", &dir.path("a.ry")]);
    assert!(r.code == 0 && r.stdout.starts_with("Running 2 test(s)\n  ✓ lib\n  ✓ a\n"), "{}{}", r.stdout, r.stderr);
    // Several: each test under its own file.
    for args in [&["test", &dir.path("")][..], &["test", &dir.path("a.ry"), &dir.path("lib.ry"), &dir.path("z.ry")]] {
        let r = rythme(args);
        assert_eq!((r.code, r.stdout.matches('✓').count()), (0, 3), "{}{}", r.stdout, r.stderr);
        assert!(r.stdout.contains("\n3 file(s), 3 test(s): 3 passed, 0 failed ("), "{}", r.stdout);
        assert!(r.stdout.contains("lib.ry\n  ✓ lib\n"), "{}", r.stdout);
    }
    // A file that is not in the list: with the first one that uses it.
    let r = rythme(&["test", "--filter", "lib", &dir.path("a.ry"), &dir.path("z.ry")]);
    assert!(r.code == 0 && r.stdout.contains("2 file(s), 1 test(s): 1 passed, 0 failed, 2 left out by the filter ("), "{}", r.stdout);
}
