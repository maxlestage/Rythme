//! Runs a program with `rythme` and as machine code, and compares.
#![allow(dead_code)]

use std::env::consts::EXE_SUFFIX;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[path = "../../../rythme-ir/tests/common/deep.rs"]
pub mod deep;
pub mod functions;
pub mod lists;
pub mod records;

pub const NATIVE: &str = env!("CARGO_BIN_EXE_rythme-native");

/// The folder of the repository.
pub fn root() -> PathBuf {
    // (Not `canonicalize`: on Windows, few programs can run from `\\?\C:\...`.)
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("the repository").to_path_buf()
}

/// The `rythme` to compare with: `RYTHME_VM`, or the one built in the repository.
pub fn vm() -> PathBuf {
    if let Some(p) = std::env::var_os("RYTHME_VM") {
        return PathBuf::from(p).canonicalize().expect("RYTHME_VM: no such file");
    }
    let built = ["release", "debug"].map(|kind| root().join("target").join(kind).join(format!("rythme{EXE_SUFFIX}")));
    let found = built.into_iter().find(|p| p.is_file());
    found.expect("no `rythme` to compare with: run `cargo build --release` at the root of the repository, or give its path in RYTHME_VM")
}

/// A folder of its own for a test, removed at the end.
pub struct Temp(PathBuf);

impl Temp {
    pub fn new() -> Temp {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rythme-native-test-{}-{n}", std::process::id()));
        std::fs::create_dir(&dir).expect("a new folder");
        Temp(dir)
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// The program that `build` makes there from `NAME.ry`.
    pub fn program(&self, name: &str) -> PathBuf {
        self.join(&format!("{name}{EXE_SUFFIX}"))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn command(program: &Path, dir: &Path) -> Command {
    let mut c = Command::new(program);
    c.current_dir(dir).env("NO_COLOR", "1").env("RYTHME_LANG", "en").stdin(Stdio::null());
    c
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// What a comparison found.
pub enum Seen {
    /// The same, with this exit code.
    Same(i32),
    /// Not supported: the line that says it.
    Refused(String),
    /// `rythme` itself refuses the program.
    Wrong,
    /// `rythme` takes too long: not compared.
    Long,
    /// Both stop with too many nested calls, but not at the same one: what the
    /// language calls takes another place on the two stacks. What the calls
    /// wrote until then is the same.
    Deep,
    Differs(String),
}

/// Waits for the end of a program that this test started, or stops it.
pub fn wait(mut c: Command, limit: Duration) -> Option<Output> {
    let out = Temp::new();
    let file = |name| std::fs::File::create(out.join(name)).expect("a new file");
    let mut child = c.stdout(file("out")).stderr(file("err")).spawn().expect("the program runs");
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("the program ends") {
            let read = |name| std::fs::read(out.join(name)).expect("what it wrote");
            return Some(Output { status, stdout: read("out"), stderr: read("err") });
        }
        if start.elapsed() > limit {
            child.kill().expect("our own program");
            child.wait().expect("our own program");
            return None;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The errors without the number of nested calls of E014: it is not the same
/// in every build of `rythme`, whose own stack may come to its end first.
fn depth(said: &str) -> String {
    let line = |l: &str| match l.contains("[E014]: ") || l.trim_start().starts_with('\u{2026}') {
        true => l.replace(|c: char| c.is_ascii_digit(), ""),
        false => l.to_string(),
    };
    said.split('\n').map(line).collect::<Vec<_>>().join("\n")
}

/// The errors without the warning about an unknown function (W005) that is the
/// error of the program (E003): `rythme` then only shows the error, unless the
/// program wrote something before.
fn said_once(said: &str) -> String {
    let place = |s: &str| s.lines().nth(1).map(str::to_string);
    let parts = || said.split_inclusive("\n\n");
    let error = parts().find(|e| e.starts_with("error[E003]")).and_then(place);
    let again = |w: &&str| w.starts_with("warning[W005]") && error.is_some() && place(w) == error;
    parts().filter(|w| !again(w)).collect()
}

/// Are these two errors E014 (without their numbers, see `depth`) at two
/// different places?
fn through(a: &str, b: &str) -> bool {
    let place = |s: &str| s.lines().skip_while(|l| !l.contains("[E]: ")).nth(1).map(str::to_string);
    place(a) != place(b)
}

/// "Did you mean" a name of the function that runs, for a function that does
/// not exist: the machine code only knows the names of the program.
fn without_guess(said: &str) -> String {
    let guess = ["  = help: did you mean `", "  = help: vouliez-vous dire `"];
    let line = |l: &&str| !(said.contains("error[E003]") && guess.iter().any(|g| l.trim_start().starts_with(g.trim_start())));
    said.split('\n').filter(line).collect::<Vec<_>>().join("\n")
}

/// Takes out what `RYTHME_NATIVE_COUNT` adds after everything: how many
/// values the program did not free.
pub fn left(native: &mut Output) -> Option<i64> {
    let said = text(&native.stderr);
    let (before, n) = said.trim_end().rsplit_once("values left: ")?;
    native.stderr = before.as_bytes().to_vec();
    n.parse().ok()
}

/// Where a program runs: a program of the repository may write files, so each
/// run has a folder of its own, from where the repository looks the same.
fn place(dir: &Path) -> (PathBuf, Option<Temp>) {
    if dir != root() {
        return (dir.to_path_buf(), None);
    }
    let temp = Temp::new();
    for name in ["tests", "bench", "crates"] {
        #[cfg(unix)]
        use std::os::unix::fs::symlink;
        #[cfg(windows)]
        use std::os::windows::fs::symlink_dir as symlink;
        symlink(dir.join(name), temp.join(name)).expect("a new link");
    }
    (temp.path().to_path_buf(), Some(temp))
}

/// Compares on the program `file` of the folder `dir`, in a language;
/// `rythme` has `limit` seconds.
pub fn compare(dir: &Path, file: &str, lang: &str, limit: u64) -> Seen {
    let temp = Temp::new();
    let program = temp.program("program");
    let build =
        command(Path::new(NATIVE), dir).env("RYTHME_LANG", lang).args(["build", file, "-o"]).arg(&program).output().expect("it runs");
    let said = text(&build.stderr);
    let run = |program: &Path, args: &[&str], limit| {
        let (dir, _temp) = place(dir);
        let mut c = command(program, &dir);
        c.env("RYTHME_LANG", lang).env("RYTHME_NATIVE_COUNT", "1").args(args);
        if Path::new(file).components().any(|c| c.as_os_str() == "window") {
            // One picture, and no window: where there is a screen, it would stay open.
            c.env("RYTHME_SCREENSHOT", "picture.png");
        }
        wait(c, Duration::from_secs(limit))
    };
    if !build.status.success() {
        assert!(!program.exists(), "{file}: a refused program leaves a file");
        if build.status.code() != Some(1) {
            let end: Vec<&str> = said.lines().filter(|l| !l.is_empty()).collect();
            return Seen::Differs(format!(
                "{file}: rythme-native stops: {}\n{}",
                build.status,
                end[end.len().saturating_sub(5)..].join("\n")
            ));
        }
        return match said.lines().find(|l| l.contains(": not supported in machine code yet: ")) {
            Some(line) => Seen::Refused(line.to_string()),
            None => match run(&vm(), &[file], limit) {
                Some(vm) if vm.status.code() == Some(1) && vm.stdout.is_empty() && text(&vm.stderr) == said => Seen::Wrong,
                _ => Seen::Differs(format!("{file}: refused only as machine code\n{said}")),
            },
        };
    }
    let Some(vm) = run(&vm(), &[file], limit) else { return Seen::Long };
    let Some(mut native) = run(&program, &[], 8 * limit) else { return Seen::Differs(format!("{file}: the machine code does not end")) };
    // Every value was freed, once; an error stops the program where it is.
    match left(&mut native) {
        Some(0) => {}
        Some(n) if native.status.code() != Some(0) && n > 0 => {}
        // `exit` stops the program at once.
        None if std::fs::read_to_string(root().join(file)).is_ok_and(|s| s.contains("exit(")) => {}
        n => return Seen::Differs(format!("{file}: {} ends with values left: {n:?}\n{}", native.status, text(&native.stderr))),
    }
    // `rythme` shows the warnings when it runs, `rythme-native` when it builds.
    let (expected, err) = (depth(&text(&vm.stderr)), depth(&(said + &text(&native.stderr))));
    let once = said_once(&err);
    let err = if once == expected { once } else { err };
    if vm.status.code() != native.status.code()
        || vm.stdout != native.stdout
        || expected != err && without_guess(&expected) != without_guess(&err)
    {
        let deep = "error[E014]: ";
        if text(&vm.stderr).contains(deep)
            && text(&native.stderr).contains(deep)
            && (vm.stdout != native.stdout || through(&expected, &err))
            && (native.stdout.starts_with(&vm.stdout) || vm.stdout.starts_with(&native.stdout))
        {
            return Seen::Deep;
        }
        let (a, b) = (text(&vm.stdout) + &expected, text(&native.stdout) + &err);
        let same = a.lines().zip(b.lines()).take_while(|(a, b)| a == b).count();
        let rest = |s: &str| s.lines().skip(same).take(15).map(|l| format!("  {l}\n")).collect::<String>();
        return Seen::Differs(format!(
            "{file}, from the line {}\nrythme: {}\n{}machine code: {}\n{}",
            same + 1,
            vm.status,
            rest(&a),
            native.status,
            rest(&b)
        ));
    }
    Seen::Same(vm.status.code().unwrap_or(-1))
}

/// Does `f` for each item, on all the processors; keeps the order.
pub fn each<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(x) = items.get(i) else { break };
                let r = f(x);
                done.lock().unwrap().push((i, r));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}

/// Compares on programs made by `program`, each from its number: `usual` of
/// them, or `RYTHME_RANDOM`, from the number `RYTHME_SEED`. Those that differ
/// are written in the folder `RYTHME_KEEP`.
pub fn random_programs(usual: u64, program: fn(u64) -> String) {
    let var = |name, usual| std::env::var(name).map_or(usual, |n| n.parse().expect("a number"));
    let (first, count) = (var("RYTHME_SEED", 1), var("RYTHME_RANDOM", usual));
    let seeds: Vec<u64> = (first..first + count).collect();
    let temp = Temp::new();
    let seen = each(&seeds, |seed| {
        let file = format!("{seed}.ry");
        std::fs::write(temp.join(&file), program(*seed)).expect("a file");
        compare(temp.path(), &file, "en", 5)
    });
    let (mut ends, mut errors, mut wrong, mut wide, mut long, mut deep, mut bad) = (0, 0, 0, 0, 0, 0, Vec::new());
    let keep = |seed: &u64, why: &str| {
        if let Some(dir) = std::env::var_os("RYTHME_KEEP") {
            std::fs::write(Path::new(&dir).join(format!("{seed}{why}.ry")), program(*seed)).expect("a file");
        }
    };
    for (seed, seen) in seeds.iter().zip(seen) {
        match seen {
            Seen::Same(0) => ends += 1,
            Seen::Same(_) => errors += 1,
            // (A limit of its own: docs/architecture/NATIVE.md.)
            Seen::Refused(line) if line.contains("calls itself and holds many values") => wide += 1,
            Seen::Refused(line) => bad.push(format!("everything is supported here: {line}\n{}", program(*seed))),
            Seen::Wrong => {
                wrong += 1;
                keep(seed, "-refused");
            }
            Seen::Long => long += 1,
            Seen::Deep => deep += 1,
            Seen::Differs(why) => {
                keep(seed, "");
                bad.push(format!("{why}\n{}", program(*seed)));
            }
        }
    }
    println!("{count} programs: {ends} go to their end, {errors} stop with an error, {wrong} refused by rythme, {wide} too wide, {long} too long, {deep} too deep for rythme");
    assert!(bad.is_empty(), "{} differ, the first ones:\n{}", bad.len(), bad[..bad.len().min(3)].join("\n"));
    assert!((ends + errors) * 4 >= count, "too few programs run");
}
