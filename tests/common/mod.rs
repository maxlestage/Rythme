#![allow(dead_code)]

use std::process::{Command, Output};

pub struct Run {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

fn finish(out: Output) -> Run {
    Run {
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        code: out.status.code().unwrap_or(-1),
    }
}

/// Every folder with the Rust code of the program: `src/`, and the `src/` of each
/// crate of `crates/`, found by itself when there is a new one.
pub fn sources() -> Vec<std::path::PathBuf> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut crates: Vec<_> = std::fs::read_dir(root.join("crates")).unwrap().map(|e| e.unwrap().path().join("src")).collect();
    crates.sort();
    let out: Vec<_> = std::iter::once(root.join("src")).chain(crates).filter(|p| p.is_dir()).collect();
    assert!(out.len() > 1, "no crate in crates/");
    out
}

pub fn rythme_lang(lang: &str, args: &[&str]) -> Run {
    // Windows refuses command lines longer than 32767 characters: very long
    // code goes through a file instead of `-e`.
    if let ["-e", code, rest @ ..] = args {
        if code.len() > 30_000 {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let file = std::env::temp_dir().join(format!("rythme-long-code-{}-{n}.ry", std::process::id()));
            std::fs::write(&file, code).unwrap();
            let path = file.to_string_lossy().into_owned();
            let mut args = vec![path.as_str()];
            args.extend(rest);
            let run = rythme_lang(lang, &args);
            let _ = std::fs::remove_file(&file);
            return run;
        }
    }
    let out =
        Command::new(env!("CARGO_BIN_EXE_rythme")).args(args).env("RYTHME_LANG", lang).env("NO_COLOR", "1").output().expect("run rythme");
    finish(out)
}

pub fn rythme(args: &[&str]) -> Run {
    rythme_lang("en", args)
}

/// Can this example run here? The one of `examples/python/` needs Python; it
/// is skipped, with a note, on a computer without it.
pub fn can_run(example: &std::path::Path) -> bool {
    let python = example.parent().is_some_and(|p| p.ends_with("examples/python"));
    let here = |p: &str| Command::new(p).arg("--version").output().is_ok_and(|o| o.status.success());
    let ok = !python || ["python3", "python", "py"].into_iter().any(here);
    if !ok {
        eprintln!("{} is not tested: Python is not installed", example.display());
    }
    ok
}

/// Runs code and checks what it prints.
#[track_caller]
pub fn ok(code: &str, expected: &str) {
    let r = rythme(&["-e", code]);
    assert_eq!(r.code, 0, "code:\n{code}\nstderr:\n{}", r.stderr);
    assert_eq!(r.stdout.trim_end(), expected, "code:\n{code}\nstderr:\n{}", r.stderr);
}

/// Runs code and checks that it fails with the given error code.
#[track_caller]
pub fn fails(code: &str, error: &str) -> Run {
    let r = rythme(&["-e", code]);
    assert_eq!(r.code, 1, "code:\n{code}\nstdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
    assert!(r.stderr.contains(&format!("error[{error}]")), "expected {error} for:\n{code}\nstderr:\n{}", r.stderr);
    r
}

/// Runs code and checks that it warns with the given code but still runs.
#[track_caller]
pub fn warns(code: &str, warning: &str) -> Run {
    let r = rythme(&["-e", code]);
    assert_eq!(r.code, 0, "code:\n{code}\nstderr:\n{}", r.stderr);
    assert!(r.stderr.contains(&format!("warning[{warning}]")), "expected {warning} for:\n{code}\nstderr:\n{}", r.stderr);
    r
}
