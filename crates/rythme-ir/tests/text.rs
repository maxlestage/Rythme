//! The text of both forms for a few small programs, in tests/golden/: the
//! program, its HIR, its MIR, its MIR after the passes. With
//! `RYTHME_IR_WRITE=1`, the files are written again: read what changed.

mod common;

use rythme_ir::{pass, show};

const LINE: &str = "\n----------------------------------------\n";

fn forms(src: &str) -> String {
    let hir = common::hir(src);
    let mut mir = rythme_ir::mir(&hir);
    let before = show::mir(&mir);
    pass::module(&mut mir);
    let parts = [src.trim_end().to_string(), show::hir(&hir), before, show::mir(&mir)];
    parts.iter().map(|p| p.trim_end()).collect::<Vec<_>>().join(LINE) + "\n"
}

#[test]
fn small_programs() {
    let folder = common::root().join("crates/rythme-ir/tests/golden");
    let write = std::env::var_os("RYTHME_IR_WRITE").is_some();
    let mut files: Vec<_> = std::fs::read_dir(&folder).expect("the folder").flatten().map(|e| e.path()).collect();
    files.sort();
    assert!(files.len() >= 6);
    for path in files {
        let expected = std::fs::read_to_string(&path).expect("a text").replace("\r\n", "\n");
        let src = expected.split(LINE).next().expect("a program");
        let got = forms(src);
        if write {
            std::fs::write(&path, &got).expect("written");
        } else {
            assert_eq!(got, expected, "{} (see the top of tests/text.rs)", path.display());
        }
    }
}
