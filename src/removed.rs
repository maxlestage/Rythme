//! The ways of writing removed in Rythme 3.0 (E028), which has one way to
//! write each thing. The lexer and the parser still read them, so that the
//! error can say what to write instead and `rythme fix` can write it; they
//! note each one here, for the file being read, and the checker reports them
//! with the other errors of that file, so a program written the old way does
//! not run, and every tool (run, check, test, the language server, the
//! playground) says so in the same way.

use crate::ast::{Item, Stmt};
use crate::diagnostic::Diagnostic;
use std::cell::RefCell;

/// Beyond this many files with notes not yet taken (texts read by a tool
/// that never checks them, like the formatter), the oldest are forgotten.
const MAX_FILES: usize = 64;

thread_local! {
    static NOTES: RefCell<Vec<(u32, Vec<Diagnostic>)>> = const { RefCell::new(Vec::new()) };
}

/// Forgets what was noted for `file`: it is being read again.
pub fn clear(file: u32) {
    NOTES.with(|n| n.borrow_mut().retain(|(f, _)| *f != file));
}

/// Notes a way of writing removed in Rythme 3.0, at the place of `d`.
pub fn note(d: Diagnostic) {
    let Some(file) = d.span.map(|s| s.file) else { return };
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        match n.iter_mut().find(|(f, _)| *f == file) {
            Some((_, list)) => {
                // The parser may read a piece of code twice (to try another reading).
                if !list.iter().any(|o| o.span == d.span && o.message == d.message) {
                    list.push(d);
                }
            }
            None => {
                if n.len() >= MAX_FILES {
                    n.remove(0);
                }
                n.push((file, vec![d]));
            }
        }
    });
}

/// The file the items were read from.
fn file_of(items: &[Item]) -> Option<u32> {
    items.iter().find_map(|item| {
        let span = match item {
            Item::Stmt(Stmt::Let(_, e) | Stmt::Expr(e)) => e.span,
            Item::Stmt(Stmt::Fn(def)) => def.span,
            Item::Type(t) => t.span,
            Item::Test(_, _, span) => *span,
            Item::Use(u) => u.span,
        };
        (span != crate::source::Span::default()).then_some(span.file)
    })
}

/// What was noted for the file of `items`, in the order of the code. The
/// notes stay: a file may be checked more than once.
pub fn found(items: &[Item]) -> Vec<Diagnostic> {
    let Some(file) = file_of(items) else { return Vec::new() };
    let mut found = NOTES.with(|n| n.borrow().iter().find(|(f, _)| *f == file).map(|(_, l)| l.clone()).unwrap_or_default());
    found.sort_by_key(|d| d.span.map(|s| s.start));
    found
}

/// The error of a way of writing removed in Rythme 3.0, at `span`: `what`
/// says what was written, `help` what to write instead.
pub fn error(span: crate::source::Span, what: String, label: String, help: String) -> Diagnostic {
    Diagnostic::error("E028", what).at(span).label(label).help(help).note(t!(
        "Rythme 3.0 has one way to write each thing; `rythme fix` rewrites this for you",
        "Rythme 3.0 a une seule façon d'écrire chaque chose ; `rythme fix` réécrit ceci pour vous"
    ))
}
