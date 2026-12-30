//! Builds the runtime, a program which `rythme-native` carries with it and
//! puts at the start of those it makes; two times: an error in a task must not
//! stop the others, and what this needs makes the rest slower, so only the
//! programs with tasks have it (or `check_all`, `serve`, `play`, `app`, and
//! windows). In a folder of its own: the outer `cargo` holds
//! the lock of the other.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("a folder"));
    let root = here.join("../..");
    for path in ["Cargo.toml", "Cargo.lock", "runtime"] {
        println!("cargo::rerun-if-changed={}", here.join(path).display());
    }
    for path in ["Cargo.toml", "src", "macros", "crates/rythme-base", "crates/rythme-syntax", "crates/rythme-vm"] {
        println!("cargo::rerun-if-changed={}", root.join(path).display());
    }

    for (variable, panic) in [("RYTHME_RUNTIME", "abort"), ("RYTHME_RUNTIME_TASKS", "unwind")] {
        let made = runtime(here, &out.join("runtime"), panic);
        let kept = out.join(format!("runtime-{panic}"));
        std::fs::copy(made, &kept).expect("a copy of the runtime");
        println!("cargo::rustc-env={variable}={}", kept.display());
    }
}

/// Builds it in this folder, and gives where it is.
fn runtime(here: &Path, out: &Path, panic: &str) -> PathBuf {
    let mut cargo = Command::new(std::env::var_os("CARGO").expect("cargo"));
    // (`clippy` and the settings of the outer build are not for it.)
    for name in ["RUSTC_WORKSPACE_WRAPPER", "RUSTC_WRAPPER", "CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS", "CLIPPY_ARGS"] {
        cargo.env_remove(name);
    }
    // (But not where the files are: `packaging/build.sh` hides it, for the same bytes everywhere.)
    let flags = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    let places: Vec<&str> = flags.split('\x1f').filter(|f| f.starts_with("--remap-path-prefix=")).collect();
    if !places.is_empty() {
        cargo.env("CARGO_ENCODED_RUSTFLAGS", places.join("\x1f"));
    }
    cargo.args(["build", "--release", "--package", "rythme-runtime", "--quiet"]);
    if panic == "unwind" {
        cargo.args(["--features", "window"]);
    }
    cargo.arg("--manifest-path").arg(here.join("Cargo.toml"));
    cargo.arg("--target-dir").arg(out);
    for (key, value) in [("PANIC", panic), ("LTO", "fat"), ("CODEGEN_UNITS", "1"), ("DEBUG", "0"), ("STRIP", "symbols")] {
        cargo.env(format!("CARGO_PROFILE_RELEASE_{key}"), value);
    }
    // (For the system of `rythme-native` itself, which may not be this one.)
    let system = |name: &str| std::env::var(name).expect("a system");
    let target = system("TARGET");
    let cross = target != system("HOST");
    if cross {
        cargo.args(["--target", &target]);
    }
    let folder = if cross { format!("{target}/release") } else { "release".into() };
    let name = if system("CARGO_CFG_TARGET_OS") == "windows" { "rythme-runtime.exe" } else { "rythme-runtime" };
    let done = cargo.status().expect("cargo runs");
    assert!(done.success(), "the runtime does not build");
    out.join(folder).join(name)
}
