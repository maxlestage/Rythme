//! Takes the generators of random programs out of `tests/fuzz.rs` of
//! `rythme`, for the tests of this crate: they are private there.

use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let from = root.join("tests/fuzz.rs");
    println!("cargo::rerun-if-changed={}", from.display());
    let text = std::fs::read_to_string(&from).unwrap_or_default().replace("env!(\"CARGO_MANIFEST_DIR\")", &format!("{root:?}"));
    // The parts between these lines; the tests say if one is gone.
    let parts = [
        ("use std::panic::AssertUnwindSafe;", "/// How far a program went."),
        ("/// The program of case number `i`", "type Failure ="),
        ("/// Kinds of values: one way to write", "/// The checker follows no name"),
    ];
    let taken: String = parts
        .iter()
        .map(|(start, end)| {
            let part = text.split_once(start).map_or("", |(_, rest)| rest);
            format!("{start}{}\n", part.split_once(end).map_or("", |(part, _)| part))
        })
        .collect();
    let to = Path::new(&std::env::var("OUT_DIR").expect("a folder")).join("generators.rs");
    std::fs::write(to, taken).expect("written");
}
