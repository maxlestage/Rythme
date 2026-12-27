//! The programs of the repository, as machine code: the same output, the same
//! error at the same place, the same exit code as with `rythme`; or a refusal.

mod common;

use std::path::Path;

use common::{compare, each, root, Seen};

/// The `.ry` files under `dir`, from the root of the repository.
fn programs(dir: &str) -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = e.expect("a file").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "ry") {
                out.push(path.strip_prefix(root()).expect("inside").to_string_lossy().into_owned());
            }
        }
    }
    let mut out = Vec::new();
    walk(&root().join(dir), &mut out);
    out.sort();
    out
}

/// Compares on all of them; gives how many ran, were stopped by an error of
/// the program (among them), and were refused.
fn all(files: &[String], lang: &str) -> (usize, usize, Vec<String>) {
    let (mut ran, mut errors, mut refused, mut bad) = (0, 0, Vec::new(), Vec::new());
    for (file, seen) in files.iter().zip(each(files, |f| compare(&root(), f, lang, 60))) {
        match seen {
            Seen::Same(code) => {
                ran += 1;
                errors += usize::from(code != 0);
            }
            Seen::Refused(line) => refused.push(line),
            Seen::Wrong => {}
            Seen::Long => bad.push(format!("{file}: rythme takes too long")),
            Seen::Deep => bad.push(format!("{file}: too deep for rythme")),
            Seen::Differs(why) => bad.push(why),
        }
    }
    assert!(bad.is_empty(), "{} of {} differ:\n{}", bad.len(), files.len(), bad.join("\n"));
    println!("{} programs: {ran} the same ({errors} stop with an error), {} not supported", files.len(), refused.len());
    (ran, errors, refused)
}

#[test]
fn the_programs_of_tests_compat_and_bench() {
    let mut files = programs("tests/compat/programs");
    files.extend(programs("bench"));
    let (ran, errors, refused) = all(&files, "en");
    // (Fewer would mean that something supported is not anymore.)
    assert!(ran >= 160 && errors >= 25, "only {ran} programs run, {errors} with an error");
    let mut why = std::collections::BTreeMap::new();
    for line in &refused {
        // FILE:LINE:COLUMN: not supported in machine code yet: WHAT
        let (at, what) = line.split_once(": not supported in machine code yet: ").expect("what");
        assert!(at.rsplitn(3, ':').take(2).all(|n| n.parse::<u32>().is_ok_and(|n| n > 0)), "no place: {line}");
        *why.entry(what).or_insert(0) += 1;
    }
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    why.iter().take(12).for_each(|(what, n)| println!("  {n:4} {what}"));
}

/// The programs written for this crate all run.
#[test]
fn the_programs_of_this_crate() {
    let files = programs("crates/rythme-native/tests/programs");
    for lang in ["en", "fr"] {
        let (ran, _, refused) = all(&files, lang);
        assert_eq!(ran, files.len(), "refused: {refused:#?}");
    }
}
