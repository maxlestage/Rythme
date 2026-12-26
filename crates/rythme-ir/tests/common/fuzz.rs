//! The random programs of `tests/fuzz.rs` of `rythme` (see build.rs).
#![allow(unused_imports)]

include!(concat!(env!("OUT_DIR"), "/generators.rs"));

pub fn program(seed: u64, i: u64) -> String {
    case(seed, i)
}

/// The functions of the language that touch nothing outside of the program.
pub fn fakes() -> &'static Vec<&'static Builtin> {
    sandbox()
}
