//! What the tests share.
#![allow(dead_code)]

pub mod deep;
pub mod eval;
pub mod fuzz;
#[path = "../../examples/load/mod.rs"]
pub mod load;

use std::path::{Path, PathBuf};
use std::rc::Rc;

use rythme::driver::{Driver, Module};
use rythme::interp::Interp;

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("the repository")
}

/// Runs `f` with a lot of stack: a program may be nested deeply.
pub fn with_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new().stack_size(1 << 30).spawn(f).expect("a thread").join().unwrap_or_else(|e| std::panic::resume_unwind(e))
}

/// A driver that shows nothing.
pub fn quiet() -> Driver {
    let mut d = Driver::new();
    d.quiet = true;
    d
}

/// The program `src`, if the checker accepts it.
pub fn load(d: &mut Driver, src: &str) -> Option<Rc<Module>> {
    d.load_source("test.ry", src, None, &root())
}

/// Why the checker refuses `src`.
pub fn refusal(src: &str) -> String {
    rythme::io::captured_by(|| load(&mut Driver::new(), src).is_some()).1
}

/// The HIR of a program of one file, which the checker accepts.
pub fn hir(src: &str) -> rythme_ir::hir::Module {
    let mut d = quiet();
    let m = load(&mut d, src).unwrap_or_else(|| panic!("refused:\n{src}\n{}", refusal(src)));
    let files = load::files(&mut d, &m);
    load::hir(&files, &Interp::new()).expect("a form for everything").pop().expect("a file")
}

pub fn mir(src: &str) -> rythme_ir::mir::Module {
    rythme_ir::mir(&hir(src))
}

/// Every program of the repository.
pub fn programs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![root()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).expect("a folder").flatten() {
            let (path, name) = (entry.path(), entry.file_name());
            let skipped = ["target", "node_modules", ".git"].iter().any(|n| name == *n);
            if path.is_dir() && !skipped {
                todo.push(path);
            } else if path.extension().is_some_and(|e| e == "ry") && path.is_file() {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}
