//! Builds the runtime as a static library, which `rythme-native` carries with
//! it. In a folder of its own: the outer `cargo` holds the lock of the other.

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
    cargo.args(["rustc", "--release", "--package", "rythme-runtime", "--lib", "--quiet"]);
    cargo.arg("--manifest-path").arg(here.join("Cargo.toml"));
    cargo.arg("--target-dir").arg(out.join("runtime"));
    for (key, value) in [("PANIC", "abort"), ("LTO", "fat"), ("CODEGEN_UNITS", "1"), ("DEBUG", "0"), ("STRIP", "debuginfo")] {
        cargo.env(format!("CARGO_PROFILE_RELEASE_{key}"), value);
    }
    let done = cargo.status().expect("cargo runs");
    assert!(done.success(), "the runtime does not build");
    println!("cargo::rustc-env=RYTHME_RUNTIME={}", out.join("runtime/release/librythme_runtime.a").display());
}
