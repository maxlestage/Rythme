//! The programs of `common/records.rs`: records, types, options, dicts, sets
//! and promises, with `rythme` and as machine code. `RYTHME_RANDOM`,
//! `RYTHME_SEED` and `RYTHME_KEEP` as in `random.rs`.

mod common;

#[test]
fn random_records() {
    common::random_programs(400, common::records::program);
}
