//! Builds the runtime, a program which `rythme-native` carries with it and
//! puts at the start of those it makes. In a folder of its own: the outer `cargo` holds the lock of the other.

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

    let mut cargo = Command::new(std::env::var_os("CARGO").expect("cargo"));
    // (`clippy` and the settings of the outer build are not for it.)
    for name in ["RUSTC_WORKSPACE_WRAPPER", "RUSTC_WRAPPER", "CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS", "CLIPPY_ARGS"] {
        cargo.env_remove(name);
    }
    cargo.args(["build", "--release", "--package", "rythme-runtime", "--quiet"]);
    cargo.arg("--manifest-path").arg(here.join("Cargo.toml"));
    cargo.arg("--target-dir").arg(out.join("runtime"));
    for (key, value) in [("PANIC", "unwind"), ("LTO", "fat"), ("CODEGEN_UNITS", "1"), ("DEBUG", "0"), ("STRIP", "symbols")] {
        cargo.env(format!("CARGO_PROFILE_RELEASE_{key}"), value);
    }
    // (For the system of `rythme-native` itself, which may not be this one.)
    let system = |name: &str| std::env::var(name).expect("a system");
    let target = system("TARGET");
    let cross = target != system("HOST");
    if cross {
        cargo.args(["--target", &target]);
    }
    let folder = if cross { format!("runtime/{target}/release") } else { "runtime/release".into() };
    let name = if system("CARGO_CFG_TARGET_OS") == "windows" { "rythme-runtime.exe" } else { "rythme-runtime" };
    let done = cargo.status().expect("cargo runs");
    assert!(done.success(), "the runtime does not build");
    println!("cargo::rustc-env=RYTHME_RUNTIME={}", out.join(folder).join(name).display());
}
