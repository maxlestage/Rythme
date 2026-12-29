//! The programs of `common/functions.rs`: functions kept, given, given back and
//! called by the language, with `rythme` and as machine code. `RYTHME_RANDOM`,
//! `RYTHME_SEED` and `RYTHME_KEEP` as in `random.rs`.

mod common;

#[test]
fn random_functions() {
    common::random_programs(400, common::functions::program);
}
