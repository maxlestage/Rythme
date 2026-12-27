//! The random programs of `tests/fuzz.rs` of `rythme` (see build.rs).
#![allow(unused_imports)]

include!(concat!(env!("OUT_DIR"), "/generators.rs"));

pub fn program(seed: u64, i: u64) -> String {
    case(seed, i)
}

/// Names whose values change, whole or in part.
pub fn changing(i: u64) -> String {
    changing_program(&mut Rng(0x4348_4e47 ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15)))
}

/// The functions of the language that touch nothing outside of the program.
/// (For a new run: its channels are numbered from 1.)
pub fn fakes() -> &'static Vec<&'static Builtin> {
    first_channel();
    sandbox()
}
