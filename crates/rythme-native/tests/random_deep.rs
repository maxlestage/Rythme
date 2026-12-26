//! The programs of `rythme-ir/tests/common/deep.rs`: the order in which things
//! run, deep calls, names that hide others. `RYTHME_RANDOM`, `RYTHME_SEED` and
//! `RYTHME_KEEP` as in `random.rs`.

mod common;

#[test]
fn deep_random_programs() {
    common::random_programs(400, common::deep::program);
}
