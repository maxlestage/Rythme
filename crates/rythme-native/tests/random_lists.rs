//! The programs of `common/lists.rs`: lists, with `rythme` and as machine code.
//! `RYTHME_RANDOM`, `RYTHME_SEED` and `RYTHME_KEEP` as in `random.rs`.

mod common;

#[test]
fn random_lists() {
    common::random_programs(400, common::lists::program);
}
