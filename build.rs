//! In WebAssembly, the size of the stack is chosen here: nothing can make a larger one later.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("wasi") {
        println!("cargo:rustc-link-arg-bins=-zstack-size={}", 4 << 20);
    }
}
