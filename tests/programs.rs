//! Other programs: `run` and `ask`, the programs of `rythme help
//! other_languages` in both directions, and the shell that never is one.
//! Each test works in its own new temporary folder and stops nothing but
//! what it started.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::{fails, rythme, rythme_lang, Run};

/// A new empty folder for one test, deleted at its end.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str, files: &[(&str, &str)]) -> Dir {
        let dir = std::env::temp_dir().join(format!("rythme-programs-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (file, text) in files {
            std::fs::write(dir.join(file), text).unwrap();
        }
        Dir(dir)
    }

    /// Runs `code` in this folder.
    fn rythme(&self, code: &str) -> Run {
        self.rythme_with(&[], code)
    }

    fn rythme_with(&self, options: &[&str], code: &str) -> Run {
        std::fs::write(self.0.join("prog.ry"), code).unwrap();
        run(self.command(env!("CARGO_BIN_EXE_rythme")).arg("run").args(options).arg("prog.ry"))
    }

    /// A program started in this folder, where the command `rythme` is the
    /// one tested, and the cache of the compiled programs is this folder too.
    fn command(&self, program: &str) -> Command {
        let mut path = vec![Path::new(env!("CARGO_BIN_EXE_rythme")).parent().unwrap().to_path_buf()];
        path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
        let mut c = Command::new(program);
        c.current_dir(&self.0)
            .env("PATH", std::env::join_paths(path).unwrap())
            .env("XDG_CACHE_HOME", self.0.join("cache"))
            .env("LOCALAPPDATA", self.0.join("cache"))
            .env("RYTHME_LANG", "en")
            .env("NO_COLOR", "1")
            .stdin(Stdio::null());
        c
    }

    /// Runs `code`, which must print `expected`.
    #[track_caller]
    fn ok(&self, code: &str, expected: &str) -> Run {
        let r = self.rythme(code);
        assert_eq!((r.code, r.stdout.trim_end()), (0, expected), "code:\n{code}\nstderr:\n{}", r.stderr);
        r
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(c: &mut Command) -> Run {
    let out = c.output().expect("start the program");
    Run {
        stdout: String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        stderr: String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n"),
        code: out.status.code().unwrap_or(-1),
    }
}

/// Whether a language is here; its tests are skipped, with a note, elsewhere.
fn installed(program: &str, version: &str) -> bool {
    let found = Command::new(program).arg(version).output().is_ok_and(|o| o.status.success());
    if !found {
        eprintln!("{program} is not installed: not tested");
    }
    found
}

/// The languages of the files, with the program they need.
fn language_installed(file: &str) -> bool {
    match file.rsplit('.').next().unwrap() {
        "py" => ["python3", "python", "py"].iter().any(|p| installed(p, "--version")),
        "go" => installed("go", "version"),
        "rs" => installed("rustc", "--version"),
        "js" => installed("node", "--version"),
        "rb" => installed("ruby", "--version"),
        "sh" => cfg!(unix),
        _ => true,
    }
}

/// The programs written in the topic `other_languages`: a name alone on its
/// line, then the code, four spaces in.
fn programs_of_the_help(lang: &str) -> Vec<(String, String)> {
    let help = rythme_lang(lang, &["help", "other_languages"]).stdout;
    let mut found: Vec<(String, String)> = Vec::new();
    let mut inside = false;
    for line in help.lines() {
        let name = line.strip_prefix("  ").filter(|n| !n.contains(' ') && n.contains('.'));
        if let Some(name) = name {
            found.push((name.to_string(), String::new()));
            inside = true;
        } else if let (true, Some(code)) = (inside && (line.is_empty() || line.starts_with("    ")), found.last_mut()) {
            code.1.push_str(line.strip_prefix("    ").unwrap_or(line));
            code.1.push('\n');
        } else {
            inside = false;
        }
    }
    found
}

#[test]
fn the_programs_of_the_help_work_in_both_directions() {
    let programs = programs_of_the_help("en");
    let names: Vec<&str> = programs.iter().map(|p| p.0.as_str()).collect();
    assert_eq!(
        names,
        ["mean.py", "mean.js", "mean.go", "mean.rs", "mean.sh", "double.ry", "call.sh", "call.py", "call.go", "call.rs"],
        "the programs of `rythme help other_languages`"
    );
    // The same in every language of the messages.
    for lang in ["fr", "es", "de", "pt", "zh", "it", "ja"] {
        assert_eq!(programs_of_the_help(lang), programs, "{lang}");
    }
    let files: Vec<(&str, &str)> = programs.iter().map(|(n, c)| (n.as_str(), c.as_str())).collect();
    let dir = Dir::new("help", &files);
    for name in names.iter().filter(|n| language_installed(n)) {
        if name.starts_with("mean") {
            // (Go writes 4 for 4.0: in JSON, it is the same number.)
            dir.ok(&format!("print(ask(\"{name}\" [2 4 6]) == Ok(4.0) ask(\"{name}\" [1 2]))"), "true Ok(1.5)");
        } else if name.starts_with("call") {
            let r = dir.rythme(&format!("print(replace(unwrap(run(\"{name}\")) \" \" \"\"))"));
            assert_eq!(r.code, 0, "{name}: {}", r.stderr);
            assert!(r.stdout.starts_with("[2,4]"), "{name}: {}", r.stdout);
        }
    }
    dir.ok("print(ask([\"rythme\" \"double.ry\" \"[1, 2]\"] None))", "Ok([2 4])");
}

#[test]
fn every_kind_of_script_is_started_by_its_name() {
    let dir = Dir::new(
        "scripts",
        &[
            ("a.py", "import sys\nprint('py', sys.argv[1:])\n"),
            ("a.go", "package main\nimport (\"fmt\"; \"os\")\nfunc main() { fmt.Println(\"go\", os.Args[1:]) }\n"),
            ("my prog.rs", "mod helper;\nfn main() { println!(\"rs {} {}\", helper::one(), std::env::args().nth(1).unwrap()); }\n"),
            ("helper.rs", "pub fn one() -> i32 { 1 }\n"),
            ("a.sh", "echo sh \"$1\"\n"),
            ("a.js", "console.log('js', process.argv.slice(2).join());\n"),
            ("a.rb", "puts \"rb #{ARGV}\"\n"),
            ("a.ry", "print(\"ry\" args())\n"),
        ],
    );
    for (file, expected) in [
        ("a.py", "Ok(\"py ['x y']\")"),
        ("a.go", "Ok(\"go [x y]\")"),
        ("my prog.rs", "Ok(\"rs 1 x y\")"),
        ("a.sh", "Ok(\"sh x y\")"),
        ("a.js", "Ok(\"js x y\")"),
        ("a.rb", "Ok(\"rb [\\\"x y\\\"]\")"),
        ("a.ry", "Ok(\"ry [\\\"x y\\\"]\")"),
        ("./a.ry", "Ok(\"ry [\\\"x y\\\"]\")"),
    ] {
        if language_installed(file) {
            dir.ok(&format!("print(run([\"{file}\" \"x y\"]))"), expected);
        }
    }
    // The compiled Rust program is kept; a change of a file compiles it again.
    if language_installed("a.rs") {
        std::fs::write(dir.0.join("helper.rs"), "pub fn one() -> i32 { 200 }\n").unwrap();
        dir.ok("print(run([\"my prog.rs\" \"z\"]))", "Ok(\"rs 200 z\")");
        std::fs::write(dir.0.join("helper.rs"), "pub fn one() -> i32 { oops }\n").unwrap();
        let r = dir.rythme("print(run([\"my prog.rs\" \"z\"]))");
        assert!(r.stdout.starts_with("Err(\"`my prog.rs` does not compile: ") && r.stdout.contains("oops"), "{}", r.stdout);
    }
}

#[test]
fn a_program_that_cannot_start_or_fails_is_an_err() {
    let dir = Dir::new("errors", &[("notes.txt", "x"), ("bad.ry", "fail(\"no luck\")")]);
    dir.ok(
        "print(run(\"no-such-program-here x\"))",
        "Err(\"program not found: `no-such-program-here` (is it installed on this computer?)\")",
    );
    dir.ok("print(run(\"\") run([]) run(\"  \"))", &["Err(\"the command is empty: it starts with the name of a program\")"; 3].join(" "));
    dir.ok("print(run(\"git 'a b\"))", "Err(\"a quote is never closed in the command: git 'a b\")");
    dir.ok("print(run([\"a\\0b\"]))", "Err(\"a command cannot hold the character number 0\")");
    // `cd`, and a script which is not in the folder given.
    let r = dir.rythme("print(run(\"cd src\"))\nprint(run(\"no.sh\" {folder: \".\"}))");
    assert!(r.stdout.contains("`cd` is a command of the shell, not a program") && r.stdout.contains("folder: "), "{}", r.stdout);
    assert!(r.stdout.contains("file not found: ") && r.stdout.contains("no.sh"), "{}", r.stdout);
    // The code and the end of its messages.
    let r = dir.rythme("print(run(\"bad.ry\"))");
    assert!(r.stdout.starts_with("Err(\"`bad.ry` stopped with the code 1") && r.stdout.contains("no luck"), "{}", r.stdout);
    assert_eq!(r.stderr, "", "its messages are in the Err");
    // Mistakes in the call itself stop the program.
    fails("print(run(42))", "E005");
    fails("print(run([\"a\" None]))", "E005");
    let r = fails("print(run(\"a\" {second: 1}))", "E023");
    assert!(r.stderr.contains("`seconds`"), "{}", r.stderr);
    fails("o = parse_json(\"\\{\\\"second\\\": 1\\}\")\nprint(run(\"a\" unwrap(o)))", "E023");
    fails("print(run(\"a\" {seconds: 0}))", "E023");
    fails("print(run(\"a\" {live: 1}))", "E005");
    fails("print(run(\"a\" {env: {A: [1]}}))", "E005");
}

#[test]
fn an_answer_that_is_not_json_says_what_was_received() {
    let dir = Dir::new("json", &[("no.ry", "print(\"hello there\")"), ("nothing.ry", ""), ("same.ry", "print(unwrap(input_lines())[0])")]);
    let r = dir.rythme("print(ask(\"no.ry\" 1))\nprint(ask(\"nothing.ry\" 1))");
    assert!(r.stdout.starts_with("Err(\"`no.ry` did not answer in JSON: ") && r.stdout.contains("it printed: hello there"), "{}", r.stdout);
    assert!(r.stdout.contains("Err(\"`nothing.ry` answered nothing: it must print one value in JSON\")"), "{}", r.stdout);
    // Every value of JSON goes and comes back.
    dir.ok(
        "for v in [None true 1.5 \"é\\n\\\"q\\\"\" [] [1 [2]] {a: {b: \"c\"}}] do print(ask(\"same.ry\" v))",
        "Ok(None)\nOk(true)\nOk(1.5)\nOk(\"é\\n\\\"q\\\"\")\nOk([])\nOk([1 [2]])\nOk({a: {b: \"c\"}})",
    );
    // `ask` was the name of `input` in another language: with one text, a hint.
    let r = fails("name = ask(\"Your name? \")\nprint(name)", "E004");
    assert!(r.stderr.contains("`input("), "{}", r.stderr);
}

#[test]
fn the_words_of_a_command_and_no_shell() {
    let dir = Dir::new("words", &[("w.ry", "print(args())")]);
    dir.ok("print(run(\"w.ry a  'b c' \\\"d \\\" e'f g'h ''\"))", "Ok(\"[\\\"a\\\" \\\"b c\\\" \\\"d \\\" \\\"ef gh\\\" \\\"\\\"]\")");
    // Plain text: nothing is started, no file is made, no variable is read.
    let r = dir.rythme("print(unwrap(run([\"w.ry\" \"| x\" \"> out.txt\" \"*\" \"$HOME\" \"; x\" \"&&\" \"`x`\"])))\nprint(unwrap(run(\"w.ry a > out.txt | x && y $HOME *.ry\")))");
    assert_eq!(
        r.stdout,
        "[\"| x\" \"> out.txt\" \"*\" \"$HOME\" \"; x\" \"&&\" \"`x`\"]\n[\"a\" \">\" \"out.txt\" \"|\" \"x\" \"&&\" \"y\" \"$HOME\" \"*.ry\"]\n",
        "{}",
        r.stderr
    );
    assert!(!dir.0.join("out.txt").exists());
    // The checker says how to have a shell.
    assert_eq!(r.stderr.matches("warning[W014]").count(), 1, "{}", r.stderr);
    let shell = if cfg!(windows) { "[\"cmd\" \"/c\" " } else { "[\"sh\" \"-c\" " };
    assert!(r.stderr.contains(&format!("write: run({shell}\"w.ry a > out.txt | x && y $HOME *.ry\"])")), "{}", r.stderr);
    // So does the error of a command made while the program runs.
    let r = dir.rythme("c = \"no-such-program | wc\"\nprint(run(c))");
    assert!(r.stdout.contains("no shell reads the command, so `|` is plain text here"), "{}", r.stdout);
    assert_eq!(r.stderr, "");
    // Not for the characters between quotes, nor in a list.
    let r = dir.rythme("print(run(\"w.ry '|' \\\"$A\\\" a|b? x=1 50% a#b c'>'\") run([\"w.ry\" \"|\"]))");
    assert_eq!((r.code, r.stderr.as_str()), (0, ""), "{}", r.stdout);
}

#[test]
fn options_of_run() {
    let dir = Dir::new(
        "options",
        &[
            ("lines.ry", "print(len(unwrap(input_lines())))\nprint_error(\"seen\")"),
            ("where.ry", "print(split_path(unwrap(current_folder()))[-1] env(\"A_B\") env(\"RYTHME_LANG\"))"),
            ("slow.ry", "sleep(60)"),
            ("wide.ry", "print(repeat(\"x\" 3000000))\nprint_error(repeat(\"y\" 300000))"),
            ("back.ry", "print(join(unwrap(input_lines()) \"\\n\"))"),
        ],
    );
    std::fs::create_dir(dir.0.join("sub")).unwrap();
    let r = dir.ok("print(run(\"lines.ry\" {input: \"a\\nb\\nc\"}))", "Ok(\"3\")");
    assert_eq!(r.stderr, "seen\n", "its messages are passed on");
    // Relative to the folder of this program, not to the option.
    std::fs::copy(dir.0.join("where.ry"), dir.0.join("sub/where.ry")).unwrap();
    dir.ok("print(run(\"where.ry\" {folder: \"sub\" env: {A_B: \"é x\"}}))", "Ok(\"sub Some(\\\"é x\\\") Some(\\\"en\\\")\")");
    dir.ok("print(run(\"where.ry\" {env: dict([[\"A_B\" \"1\"]])}) |> map(fn(t) = contains(t \"1\")))", "Ok(true)");
    let r = dir.rythme("print(run(\"where.ry\" {folder: \"nowhere\"}))");
    assert!(r.stdout.starts_with("Err(") && r.stdout.contains("nowhere"), "{}", r.stdout);
    dir.ok("print(run(\"lines.ry\" {live: true}))", "0\nOk(\"\")");
    // Big outputs and inputs, both at the same time.
    dir.ok("print(len(unwrap(run(\"wide.ry\"))))", "3000000");
    dir.ok("t = repeat(\"abc\\n\" 500000)\nprint(unwrap(run(\"back.ry\" {input: t})) + \"\\n\" == t)", "true");
    // An input that the program does not read is no error.
    dir.ok("print(is_ok(run(\"where.ry\" {input: repeat(\"x\" 2000000)})))", "true");
    let start = Instant::now();
    dir.ok(
        "print(run(\"slow.ry\" {seconds: 0.5}) ask(\"slow.ry\" 1 {seconds: 0.5}))",
        &["Err(\"`slow.ry` was stopped: it was not finished after 0.5 seconds\")"; 2].join(" "),
    );
    assert!(start.elapsed() < Duration::from_secs(30), "{:?}", start.elapsed());
    // One second is written as one, in every language.
    for (lang, one) in [
        ("en", "after 1 second\""),
        ("fr", "après 1 seconde\""),
        ("es", "después de 1 segundo\""),
        ("de", "nach 1 Sekunde nicht"),
        ("pt", "depois de 1 segundo\""),
        ("it", "dopo 1 secondo\""),
        ("zh", "1 秒"),
        ("ja", "1 秒"),
    ] {
        let r =
            run(dir.command(env!("CARGO_BIN_EXE_rythme")).args(["-e", "print(run(\"slow.ry\" {seconds: 1}))"]).env("RYTHME_LANG", lang));
        assert!(r.stdout.contains(one), "{lang}: {}{}", r.stdout, r.stderr);
    }
}

#[cfg(unix)]
#[test]
fn stopping_a_program_stops_its_children() {
    // The child of the child writes a file after two seconds, unless stopped.
    let dir = Dir::new("children", &[("tree.sh", "sh -c 'sleep 2; echo late > late.txt' &\nsh -c 'sleep 2; echo late > late2.txt'\n")]);
    dir.ok("print(run(\"tree.sh\" {seconds: 0.4}))", "Err(\"`tree.sh` was stopped: it was not finished after 0.4 seconds\")");
    // A program stopped itself passes it on.
    let mut child = dir.command(env!("CARGO_BIN_EXE_rythme")).args(["-e", "print(run(\"tree.sh\" {seconds: 60}))"]).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(700));
    let stopped = Command::new("kill").args(["-TERM", &child.id().to_string()]).status().unwrap();
    assert!(stopped.success());
    assert!(!child.wait().unwrap().success());
    std::thread::sleep(Duration::from_millis(2500));
    assert!(!dir.0.join("late.txt").exists() && !dir.0.join("late2.txt").exists());
}

#[cfg(unix)]
#[test]
fn outputs_that_are_no_text_and_signals() {
    let dir = Dir::new(
        "bytes",
        &[
            ("b.sh", "printf '\\377\\376'\n"),
            ("k.sh", "kill -9 $$\n"),
            ("c.sh", "echo oops >&2; exit 7\n"),
            ("two.sh", "printf 'a\\n\\n'\n"),
        ],
    );
    let r = dir.rythme("print(run(\"b.sh\"))\nprint(run(\"k.sh\"))\nprint(run(\"c.sh\"))\nprint(run(\"two.sh\"))");
    let lines: Vec<&str> = r.stdout.lines().collect();
    assert!(lines[0].starts_with("Err(\"what `b.sh` wrote is not a text (UTF-8)"), "{}", r.stdout);
    assert!(lines[1].starts_with("Err(\"`k.sh` was stopped by the system") && lines[1].contains("(signal 9)"), "{}", r.stdout);
    assert_eq!(lines[2], "Err(\"`c.sh` stopped with the code 7: oops\")", "{}", r.stdout);
    // Only the last line break is left out.
    assert_eq!(lines[3], "Ok(\"a\\n\")");
}

/// A Rust file is compiled again when a file or a variable that it is made of
/// changes, even in the middle of its compilation.
#[cfg(unix)]
#[test]
fn a_compiled_program_is_never_an_old_one() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    if !installed("rustc", "--version") {
        return;
    }
    let shown = "mod other;\nfn main() { println!(\"{} {:?}\", other::N, option_env!(\"WHO_IS_IT\")); }\n";
    let dir = Dir::new("compiled", &[("p.rs", shown), ("other.rs", "pub const N: i32 = 1;\n")]);
    // (On macOS, the folder is always the one of the user: left as it is.)
    let cache = Some(dir.0.join("cache/rythme/rust")).filter(|_| !cfg!(target_os = "macos"));
    if let Some(cache) = &cache {
        std::fs::create_dir_all(cache).unwrap();
        std::fs::set_permissions(cache, std::fs::Permissions::from_mode(0o777)).unwrap();
    }
    dir.ok("print(run(\"p.rs\"))", "Ok(\"1 None\")");
    if let Some(cache) = &cache {
        assert_eq!(std::fs::metadata(cache).unwrap().mode() & 0o022, 0, "nobody else can write there");
    }
    dir.ok("print(run(\"p.rs\" {env: {WHO_IS_IT: \"ada\"}}))", "Ok(\"1 Some(\\\"ada\\\")\")");
    dir.ok("print(run(\"p.rs\" {env: {WHO_IS_IT: \"bob\"}}))", "Ok(\"1 Some(\\\"bob\\\")\")");
    // This rustc saves a file while it links, once.
    let path = std::env::var("PATH").unwrap();
    let slow = "#!/bin/sh\nPATH=$REAL_PATH\nrustc \"$@\" || exit\ncase \"$*\" in *link*) [ -e saved ] || { echo 'pub const N: i32 = 3;' > other.rs; echo x > saved; };; esac\n";
    std::fs::create_dir(dir.0.join("bin")).unwrap();
    std::fs::write(dir.0.join("bin/rustc"), slow).unwrap();
    std::fs::set_permissions(dir.0.join("bin/rustc"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(dir.0.join("other.rs"), "pub const N: i32 = 2;\n").unwrap();
    std::fs::write(dir.0.join("prog.ry"), "print(run(\"p.rs\"))\nprint(run(\"p.rs\"))").unwrap();
    let mut c = dir.command(env!("CARGO_BIN_EXE_rythme"));
    let r = run(c.arg("prog.ry").env("REAL_PATH", &path).env("PATH", format!("{}:{path}", dir.0.join("bin").display())));
    assert_eq!(r.stdout, "Ok(\"3 None\")\nOk(\"3 None\")\n", "{}", r.stderr);
    assert!(dir.0.join("saved").exists());
}

#[test]
fn nothing_starts_in_the_sandbox() {
    let dir = Dir::new("sandbox", &[("w.ry", "unwrap(write_file(\"made.txt\" \"\"))\nprint(1)"), ("a.txt", "a")]);
    let code = "async fn hidden() = run(\"w.ry\")\n\
                print(await hidden())\n\
                print(run(\"w.ry\"))\nprint(ask(\"w.ry\" 1))\nprint(copy_file(\"a.txt\" \"made.txt\"))\nprint(move_file(\"a.txt\" \"made.txt\"))\n\
                print(find_files(\".\" \"*\"))\nprint(read_bytes(\"a.txt\"))\nprint(write_bytes(\"made.txt\" []))\n\
                print(current_folder())\nprint(temp_folder())\nprint(http_request(\"PUT\" \"http://127.0.0.1:9\"))\nprint(http_get(\"http://127.0.0.1:9\"))\n";
    let r = dir.rythme_with(&["--sandbox"], code);
    assert_eq!(r.stdout.lines().count(), 12, "{}{}", r.stdout, r.stderr);
    for line in r.stdout.lines() {
        assert!(line.starts_with("Err(\"") && line.contains("is not available in the sandbox"), "{line}");
    }
    assert!(!dir.0.join("made.txt").exists() && dir.0.join("a.txt").exists());
}

#[test]
fn a_lost_error_of_run_is_a_warning() {
    let dir = Dir::new("lost", &[("w.ry", "")]);
    let r = dir.rythme("run(\"w.ry\")\nprint(1)");
    assert!(r.code == 0 && r.stderr.contains("warning[W008]") && r.stderr.contains("unwrap(run(\"w.ry\"))"), "{}", r.stderr);
    // The words of other languages lead to it.
    for (code, name) in [("system(\"ls\")", "`run`"), ("use subprocess", "`run`, `ask`"), ("print(getcwd())", "`current_folder`")] {
        let r = rythme(&["-e", code]);
        assert!(r.code == 1 && r.stderr.contains(name), "{code}: {}", r.stderr);
    }
}

/// `run` and `ask` in loops left with `break`, in default values and in the
/// parts of a value.
#[test]
fn other_programs_in_loops_default_values_and_parts() {
    let dir = Dir::new(
        "together",
        &[
            ("say.ry", "words = args()\nif words == [\"3\"] then exit(4)\nprint(join(words \"-\"))"),
            ("back.ry", "print(join(unwrap(input_lines()) \",\"))"),
            ("made.txt", ""),
        ],
    );
    let loops = "found = []\n\
        for n in 1..9 do\n\
        \x20 if n % 2 == 0 then continue\n\
        \x20 r = run([\"say.ry\" n])\n\
        \x20 if is_err(r) then break\n\
        \x20 found += [r]\n\
        end\n\
        print(found)\n\
        while true do\n\
        \x20 match run(\"say.ry 3\")\n\
        \x20   Err(_) -> break\n\
        \x20   Ok(t) -> print(t)\n\
        \x20 end\n\
        end\n";
    dir.ok(loops, "[Ok(\"1\")]");
    // Step by step too, with the same result.
    let steps = run(dir.command(env!("CARGO_BIN_EXE_rythme")).args(["steps", "prog.ry"]));
    assert!(steps.code == 0 && steps.stdout.contains("\n[Ok(\"1\")]\n") && steps.stdout.contains("    break\n"), "{}", steps.stdout);
    dir.ok(
        "fn say(word options = {seconds: 50} other = unwrap(run([\"say.ry\" word]))) = run([\"say.ry\" word other] options)\n\
         print(say(\"a\") say(\"a\" {seconds: 50} \"b\"))\n\
         async fn later(x command = \"say.ry\") = run([command x])\n\
         print(await_all([later(1) later(2)]))\n\
         o = {}\no.input = \"x\\ny\"\nxs = [Ok(\"\") Ok(\"\")]\nxs[-1] = run(\"back.ry\" o)\nprint(xs)\n\
         d = dict([])\nd[\"sum\"] = ask(\"back.ry\" 12)\nprint(d)",
        "Ok(\"a-a\") Ok(\"a-b\")\n[Ok(\"1\") Ok(\"2\")]\n[Ok(\"\") Ok(\"x,y\")]\ndict(\"sum\" => Ok(12))",
    );
    // The options are checked for the calls that give them; a name that changes is never refused.
    let r = dir.rythme("fn say(word o = {second: 1}) = run([\"say.ry\" word] o)\nprint(say(1 {seconds: 50}))");
    assert_eq!((r.code, r.stdout.as_str()), (0, "Ok(\"1\")\n"), "{}", r.stderr);
    dir.ok("o = {second: 1}\nfor x in [1 2] do\n  if x == 1 then o = {seconds: 50}\n  if x == 1 then continue\n  print(run([\"say.ry\" x] o))\nend", "Ok(\"2\")");
    let r = fails("[1] |> each(fn(x) = if is_ok(run([\"say.ry\" x])) then break)", "E016");
    assert!(r.stderr.contains("use a loop, which `break` leaves"), "{}", r.stderr);
    // A default value is no way out of the sandbox.
    let code = "fn a(x = run(\"say.ry 1\")) = x\nasync fn b(x = copy_file(\"made.txt\" \"new.txt\")) = x\nxs = [0]\nxs[0] = temp_folder()\nprint(a())\nprint(await b())\nprint(xs[0])";
    let r = dir.rythme_with(&["--sandbox"], code);
    assert_eq!(r.stdout.matches("is not available in the sandbox").count(), 3, "{}{}", r.stdout, r.stderr);
    assert!(!dir.0.join("new.txt").exists());
}
