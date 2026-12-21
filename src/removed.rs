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

/// `value.name(...)` or `value.name` calling the function `name` (a method
/// chain, as in Ruby), removed in Rythme 3.0: `value |> name(...)`. `name`
/// is the place of the name after the `.`.
pub fn pipe_error(name: crate::source::Span, fname: &str, args: bool) -> Diagnostic {
    pipe_diagnostic(name, fname, args)
}

/// The same error found while the program runs, where `rythme check` could
/// not know that the value has no field `fname`: no fix to apply.
pub fn pipe_error_at_run(name: crate::source::Span, fname: &str, args: bool) -> Diagnostic {
    let mut d = pipe_diagnostic(name, fname, args);
    d.notes = vec![t!(
        "this value has no field `{fname}`; Rythme 3.0 has one way to write each thing: a function is given a value with `|>`",
        "cette valeur n'a pas de champ `{fname}` ; Rythme 3.0 a une seule façon d'écrire chaque chose : on donne une valeur à une fonction avec `|>`"
    )];
    d
}

/// `value.name` where the checker does not know `value`: no record of the
/// program has a field `name`, and a function has this name, so it is
/// probably a method chain written for Rythme 2 (W013). Its fix is a guess,
/// applied by `rythme fix --all`.
pub fn pipe_warning(name: crate::source::Span, fname: &str, args: bool) -> Diagnostic {
    let value = t!("value", "valeur");
    let written = if args { format!("{value} |> {fname}(...)") } else { format!("{value} |> {fname}") };
    let at = crate::source::Span::new(name.file, (name.start as usize).saturating_sub(1), name.end as usize);
    Diagnostic::warning("W013", t!("`.{fname}` probably calls the function `{fname}`", "`.{fname}` appelle probablement la fonction `{fname}`"))
        .at(at)
        .label(t!("write `{written}`", "écrivez `{written}`"))
        .note(t!(
            "a `.` only reads a field since Rythme 3.0; unless this value is a record with a field `{fname}`, the program stops here",
            "un `.` ne lit plus qu'un champ depuis Rythme 3.0 ; sauf si cette valeur est un enregistrement avec un champ `{fname}`, le programme s'arrête ici"
        ))
        .help(t!(
            "to give the value to the function, use `|>`; `rythme fix --all` writes it",
            "pour donner la valeur à la fonction, utilisez `|>` ; `rythme fix --all` l'écrit"
        ))
}

fn pipe_diagnostic(name: crate::source::Span, fname: &str, args: bool) -> Diagnostic {
    let value = t!("value", "valeur");
    let written = if args { format!("{value} |> {fname}(...)") } else { format!("{value} |> {fname}") };
    let at = crate::source::Span::new(name.file, (name.start as usize).saturating_sub(1), name.end as usize);
    error(
        at,
        t!("`.{fname}` calls a function: this was removed in Rythme 3.0", "`.{fname}` appelle une fonction : c'est retiré dans Rythme 3.0"),
        t!("write `{written}`", "écrivez `{written}`"),
        t!(
            "a `.` reads a field (`person.name`); to give a value to a function, use `|>`: `xs |> filter(is_even) |> sum`, or call it: `sum(xs)`",
            "un `.` lit un champ (`personne.nom`) ; pour donner une valeur à une fonction, utilisez `|>` : `xs |> filter(is_even) |> sum`, ou appelez-la : `sum(xs)`"
        ),
    )
}

/// Where the code of a call `value.name(...)` starts: the span of a value
/// written in parentheses, `(1..10).step_by(3)`, leaves them out.
fn call_start(text: &str, call: crate::source::Span, dot: usize) -> usize {
    let inside = &text[call.start as usize..dot];
    let open = inside.matches(')').count().saturating_sub(inside.matches('(').count());
    let mut start = call.start as usize;
    for _ in 0..open {
        let before = text[..start].trim_end();
        if !before.ends_with('(') {
            break;
        }
        start = before.len() - 1;
    }
    start
}

/// The edits that write `value.name(...)` as `value |> name(...)`, with
/// parentheses around the whole when `parens`.
pub fn pipe_edits(call: crate::source::Span, name: crate::source::Span, parens: bool) -> Option<Vec<(crate::source::Span, String)>> {
    use crate::source::Span;
    let file = crate::source::get(call.file)?;
    let dot = name.start as usize - 1;
    if file.text.as_bytes().get(dot) != Some(&b'.') {
        return None;
    }
    let spaced = file.text[..dot].ends_with([' ', '\t', '\n']);
    let mut edits = vec![(Span::new(call.file, dot, dot + 1), if spaced { "|> ".to_string() } else { " |> ".to_string() })];
    // `xs.len()`: `xs |> len`.
    let end = call.end as usize;
    if file.text[name.end as usize..end].trim() == "()" {
        edits.push((Span::new(call.file, name.end as usize, end), String::new()));
    }
    if parens {
        let start = call_start(&file.text, call, dot);
        edits.insert(0, (Span::new(call.file, start, start), "(".to_string()));
        edits.push((Span::new(call.file, call.end as usize, call.end as usize), ")".to_string()));
    }
    Some(edits)
}

/// Can the code of `span`, written `a |> f`, stand without parentheses
/// where it is? Only where it is a whole value: alone on its line, after `=`,
/// as the only or the last argument of a call... `|>` takes everything on
/// its left, and a space after it would start another value of a sequence.
pub fn stands_alone(span: crate::source::Span, name: crate::source::Span) -> bool {
    let Some(file) = crate::source::get(span.file) else { return false };
    let text: &str = &file.text;
    let start = call_start(text, span, (name.start as usize).saturating_sub(1));
    let before = text[..start].trim_end_matches([' ', '\t']);
    let after = text[span.end as usize..].trim_start_matches([' ', '\t']);
    let word_before =
        |w: &str| before.ends_with(w) && !before[..before.len() - w.len()].ends_with(|c: char| c.is_alphanumeric() || c == '_');
    let word_after = |w: &str| after.starts_with(w) && !after[w.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_');
    let left = before.is_empty()
        || before.ends_with(['\n', '(', ',', '{'])
        || (before.ends_with('=')
            && !before.ends_with("==")
            && !before.ends_with("!=")
            && !before.ends_with("<=")
            && !before.ends_with(">="))
        || before.ends_with("->")
        || ["then", "else", "do"].iter().any(|w| word_before(w));
    let right =
        after.is_empty() || after.starts_with(['\n', '\r', ')', ',', '#', '}']) || ["then", "else", "end"].iter().any(|w| word_after(w));
    left && right
}
