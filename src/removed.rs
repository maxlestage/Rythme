//! The ways of writing removed in Rythme 3.0 (E028), which has one way to
//! write each thing. The lexer and the parser still read them, so that the
//! error can say what to write instead and `rythme fix` can write it; they
//! note each one here, for the file being read, and the checker reports them
//! with the other errors of that file, so a program written the old way does
//! not run, and every tool (run, check, test, the language server, the
//! playground) says so in the same way.
//!
//! And the names of functions removed in Rythme 2.0 ([`REMOVED`]).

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

// ----- The names removed in Rythme 2.0 --------------------------------------

/// A name removed in Rythme 2.0, and what to write instead.
pub struct Removed {
    pub name: &'static str,
    /// What to write instead, as the error shows it: `upper`, `drop(xs 1)`.
    pub shown: &'static str,
    /// The call that replaces `name(a b)`, with `{0}`, `{1}`... for its
    /// arguments: `drop({0} 1)`; a single name when it is only another name
    /// (`upper`); empty when no rewrite is exact.
    pub call: &'static str,
    /// What replaces `.name` or `.name(b)` after a value (`{1}` is `b`):
    /// `.drop(1)`; empty when there is none.
    pub method: &'static str,
    /// How many arguments the call takes.
    pub arity: usize,
    /// The call becomes an operation (`x > 0`): put it between parentheses
    /// unless it stands alone.
    pub operator: bool,
}

impl Removed {
    /// Is it only another name for the same function?
    pub fn is_rename(&self) -> bool {
        !self.call.is_empty() && self.call.chars().all(|c| c.is_alphanumeric() || c == '_')
    }
}

const fn rename(name: &'static str, new: &'static str) -> Removed {
    Removed { name, shown: new, call: new, method: "", arity: 0, operator: false }
}

const fn rewrite(
    name: &'static str,
    shown: &'static str,
    call: &'static str,
    method: &'static str,
    arity: usize,
    operator: bool,
) -> Removed {
    Removed { name, shown, call, method, arity, operator }
}

/// The names that Rythme 2.0 removed, and what to write instead: the second
/// names that built-in functions had until then, the names Ruby (`upcase`,
/// `select`, `even?`) or REBOL (`probe`, `length?`) gives them, and
/// the functions that did what another way already does (`rest` is
/// `drop(xs 1)`, `has` is `contains`): one way for each thing. A program that
/// still uses one gets an error that says what to write
/// (`suggest::alias_hint`), and `rythme fix` writes it when the rewrite is
/// exact. A program may give these names to its own things, as any other
/// name.
pub static REMOVED: &[Removed] = &[
    rename("puts", "print"),
    rename("to_s", "text"),
    rename("to_i", "int"),
    rename("to_f", "float"),
    rename("even?", "is_even"),
    rename("odd?", "is_odd"),
    rename("length", "len"),
    rename("size", "len"),
    rename("upcase", "upper"),
    rename("downcase", "lower"),
    rename("strip", "trim"),
    rename("include?", "contains"),
    rename("start_with?", "starts_with"),
    rename("end_with?", "ends_with"),
    rename("select", "filter"),
    rename("reduce", "fold"),
    rename("inject", "fold"),
    rename("uniq", "unique"),
    rename("each_slice", "chunks"),
    rename("each_cons", "windows"),
    rename("any?", "any"),
    rename("all?", "all"),
    rename("empty?", "is_empty"),
    rename("key?", "contains"),
    rename("lstrip", "trim_start"),
    rename("rstrip", "trim_end"),
    rename("casecmp?", "equals_ignore_case"),
    rename("clamp", "constrain"),
    rename("swapcase", "swap_case"),
    rename("ljust", "pad_right"),
    rename("rjust", "pad_left"),
    rename("ord", "char_code"),
    rename("chr", "char"),
    rename("delete_prefix", "remove_prefix"),
    rename("delete_suffix", "remove_suffix"),
    rename("rindex", "last_index_of"),
    rewrite("positive?", "x > 0", "{0} > 0", "", 1, true),
    rewrite("negative?", "x < 0", "{0} < 0", "", 1, true),
    rewrite("zero?", "x == 0", "{0} == 0", "", 1, true),
    rename("nan?", "is_nan"),
    rename("finite?", "is_finite"),
    rename("detect", "find"),
    rename("collect", "map"),
    rename("rotate", "rotate_by"),
    rename("combination", "combinations"),
    rename("permutation", "permutations"),
    rename("transform_values", "map_values"),
    rename("transform_keys", "map_keys"),
    rename("each_pair", "each"),
    rename("to_h", "dict"),
    rename("subset?", "is_subset"),
    rename("disjoint?", "is_disjoint"),
    rename("warn", "print_error"),
    rename("probe", "debug"),
    rename("form", "text"),
    rename("mold", "inspect"),
    rename("rejoin", "join"),
    rename("length?", "len"),
    rename("uppercase", "upper"),
    rename("lowercase", "lower"),
    rename("foreach", "each"),
    rename("map_each", "map"),
    rename("remove_each", "reject"),
    rename("found?", "is_some"),
    rename("none?", "is_none"),
    rename("write", "write_file"),
    rename("exists?", "file_exists"),
    rename("info?", "file_info"),
    rename("delete", "delete_file"),
    rename("make_dir", "create_folder"),
    rename("enbase", "base64_encode"),
    rename("debase", "base64_decode"),
    rename("dehex", "url_decode"),
    rename("wait", "sleep"),
    rename("quit", "exit"),
    // Functions that did what another way already does, removed in 2.0 too.
    rewrite("each_with_index", "for [i x] in enumerate(xs) do ... end", "", "", 2, false),
    rename("has", "contains"),
    rewrite("rest", "drop(xs 1)", "drop({0} 1)", ".drop(1)", 1, false),
    rewrite("is_positive", "x > 0", "{0} > 0", "", 1, true),
    rewrite("is_negative", "x < 0", "{0} < 0", "", 1, true),
    rewrite("is_zero", "x == 0", "{0} == 0", "", 1, true),
    rewrite("sort_desc", "reverse(sort(xs))", "reverse(sort({0}))", ".sort.reverse", 1, false),
    rewrite("count_by", "tally(map(xs f))", "tally(map({0} {1}))", ".map({1}).tally", 2, false),
    rewrite("std_dev", "stats(xs).std_dev", "stats({0}).std_dev", ".stats.std_dev", 1, false),
];

/// What to write instead of `name`, a name removed in Rythme 2.0.
pub fn removed(name: &str) -> Option<&'static Removed> {
    REMOVED.iter().find(|r| r.name == name)
}
