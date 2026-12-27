//! The spaces between values (W012). In a sequence (a list, the arguments
//! of a call, a record...) a space before `-x`, `[` or `(` starts a new
//! value: `[1 -2]` is two numbers, `[[1] [2]]` two lists, `[f (x)]` a
//! function and a value. Elsewhere there is only one value, so `x -1`
//! subtracts, `xs [0]` is an index and `f (x)` a call: the checker says so,
//! and the fix writes them `x - 1`, `xs[0]` and `f(x)`. In a sequence, it
//! points at what was surely meant otherwise: a space that separates where
//! the other values are separated by commas (`[x -1, 2]`, code written
//! before Rythme 2.2, when it subtracted), and a function followed by a value
//! in parentheses (`[f (x)]`, a call written with a space).

use super::{Checker, GKind};
use crate::ast::*;
use crate::diagnostic::{Diagnostic, Fix};
use crate::source::{self, Span};
use crate::symbol::Sym;

/// What starts the second of two values that only a space separates.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Join {
    /// `x -1`
    Minus,
    /// `xs [0]`
    Bracket,
    /// `f (x)`
    Paren,
    /// `a ..b`
    Spread,
}

/// The text between two values of a sequence: a comma, a space that starts
/// the second (`Some`), or something else (`None`, nothing to say: a
/// comment, a new line...).
enum Gap {
    Comma,
    Space(Join),
    Other,
}

/// What separates `a` and `b`, the next value of the same sequence.
fn gap(a: Span, b: Span) -> Gap {
    let Some(file) = source::get(a.file) else { return Gap::Other };
    let (from, to) = (a.end as usize, b.start as usize);
    let Some(text) = file.text.get(from..to) else { return Gap::Other };
    if text.contains('#') {
        return Gap::Other;
    }
    if text.contains(',') {
        return Gap::Comma;
    }
    // The `)` of a value in parentheses before, the `(` or `..` of the next.
    let inner = text.trim_start_matches(|c: char| c == ')' || c.is_whitespace());
    let (join, at) = if let Some(rest) = inner.strip_prefix("..") {
        if !rest.is_empty() {
            return Gap::Other;
        }
        (Join::Spread, to - inner.len())
    } else if inner.starts_with('(') && inner.trim_start_matches('(').is_empty() {
        (Join::Paren, to - inner.len())
    } else if inner.is_empty() {
        match file.text.as_bytes().get(to) {
            Some(b'-') => (Join::Minus, to),
            Some(b'[') => (Join::Bracket, to),
            _ => return Gap::Other,
        }
    } else {
        return Gap::Other;
    };
    let spaced = file.text[..at].ends_with([' ', '\t']);
    if spaced {
        Gap::Space(join)
    } else {
        Gap::Other
    }
}

/// The code of a span, when it is short enough to be shown in a message.
fn code(span: Span) -> Option<String> {
    let file = source::get(span.file)?;
    let text = file.text.get(span.start as usize..span.end as usize)?;
    (text.len() <= 30 && !text.contains('\n')).then(|| text.to_string())
}

/// The code from the start of `a` to the end of `b`, as written.
fn code_between(a: Span, b: Span) -> Option<String> {
    code(Span { file: a.file, start: a.start, end: b.end })
}

impl Checker<'_> {
    /// Does `s` name a function here (not a value that holds one)?
    fn names_function(&self, s: Sym) -> bool {
        if let Some(l) = self.scopes.iter().rev().flat_map(|scope| scope.iter().rev()).find(|l| l.sym == s) {
            return l.def.is_some();
        }
        let g = self.own.get(&s).or_else(|| self.know.globals.get(&s));
        g.is_some_and(|g| matches!(g.kind, GKind::Func | GKind::Builtin | GKind::Ctor))
    }

    /// W012 for the values of a sequence, in the order they are written.
    pub(super) fn sequence_spaces(&mut self, values: &[&Expr]) {
        if values.len() < 2 {
            return;
        }
        let gaps: Vec<Gap> = values.windows(2).map(|w| gap(w[0].span, w[1].span)).collect();
        let commas = gaps.iter().any(|g| matches!(g, Gap::Comma));
        for (i, g) in gaps.iter().enumerate() {
            let Gap::Space(join) = *g else { continue };
            let (a, b) = (values[i], values[i + 1]);
            // `[f (x)]`: a function and a value in parentheses, surely a call.
            if join == Join::Paren {
                if let ExprKind::Var(s) | ExprKind::Ctor(s) = a.kind {
                    if self.names_function(s) {
                        let arg = code(b.span).unwrap_or_else(|| "...".into());
                        self.diags.push(
                            Diagnostic::warning("W012", t!("`{s} ({arg})` is two values here", "`{s} ({arg})` fait deux valeurs ici"))
                                .at(a.span)
                                .label(t!("`{s}` is not called", "`{s}` n'est pas appelé"))
                                .note(spaces_note())
                                .help(t!(
                                    "to call `{s}`, write `{s}({arg})`, without a space",
                                    "pour appeler `{s}`, écrivez `{s}({arg})`, sans espace"
                                )),
                        );
                        continue;
                    }
                }
            }
            // `[x -1, 2]`: written before Rythme 2.2, where it subtracted.
            if commas {
                let shown = code_between(a.span, b.span).unwrap_or_else(|| "...".into());
                let one = joined(a.span, b.span, join);
                let (one, two) = match join {
                    Join::Minus => (t!("to subtract, write `{one}`", "pour soustraire, écrivez `{one}`"), "-"),
                    Join::Bracket => (t!("for an index, write `{one}`", "pour un indice, écrivez `{one}`"), "["),
                    Join::Paren => (t!("for a call, write `{one}`", "pour un appel, écrivez `{one}`"), "("),
                    Join::Spread => (t!("for a range, write `{one}`", "pour un intervalle, écrivez `{one}`"), ".."),
                };
                self.diags.push(
                    Diagnostic::warning("W012", t!("`{shown}` is two values here", "`{shown}` fait deux valeurs ici"))
                        .at(Span { file: a.span.file, start: a.span.start, end: b.span.end })
                        .label(t!("a space before `{two}` separates them", "une espace avant `{two}` les sépare"))
                        .note(spaces_note())
                        .help(t!(
                            "{one}; to keep two values, separate them with a comma, like the others",
                            "{one} ; pour garder deux valeurs, séparez-les par une virgule, comme les autres"
                        )),
                );
            }
        }
    }

    /// W012 for one value whose spaces look like two, outside a sequence:
    /// `x -1`, `xs [0]`, `f (x)`. `before` is the value before the `-`, `[`
    /// or `(`.
    pub(super) fn spaced_value(&mut self, before: Span, after: Span, join: Join) {
        if let Some(d) = spaced(before, after, join) {
            self.diags.push(d);
        }
    }

    /// W012 for `x -1` or `xs [0]`, unless the subtraction or the index is
    /// an error already (`double -3` with a function `double`): `check`
    /// checks the value and gives its type.
    pub(super) fn spaced_operation<T>(&mut self, before: Span, after: Span, join: Join, check: impl FnOnce(&mut Self) -> T) -> T {
        let errors = |c: &Self| c.diags.iter().filter(|d| d.is_error()).count();
        let Some(d) = spaced(before, after, join) else { return check(self) };
        let was = errors(self);
        let t = check(self);
        if errors(self) == was {
            self.diags.push(d);
        }
        t
    }

    /// After an error on the number of arguments of a call: the arguments
    /// that only a space separates (`f(n -1)`, two since Rythme 2.2), said
    /// in a help of that error.
    pub(super) fn arguments_help(&mut self, args: &[&Expr], at: Span) {
        let Some(d) = self.diags.last_mut().filter(|d| d.code == "E004" && d.span == Some(at)) else { return };
        for w in args.windows(2) {
            let (a, b) = (w[0], w[1]);
            if let Gap::Space(join) = gap(a.span, b.span) {
                let Some(shown) = code_between(a.span, b.span) else { continue };
                let one = joined(a.span, b.span, join);
                d.helps.push(t!(
                    "`{shown}` gives two arguments: a space before `-`, `[` or `(` starts a new value; for one, write `{one}`",
                    "`{shown}` donne deux arguments : une espace avant `-`, `[` ou `(` commence une nouvelle valeur ; pour une seule, écrivez `{one}`"
                ));
                return;
            }
        }
    }
}

/// `a` and `b`, written as one value: `x - 1`, `xs[0]`, `f(x)`, `a..b`.
fn joined(a: Span, b: Span, join: Join) -> String {
    let (left, right) = (code(a).unwrap_or_else(|| "a".into()), code(b).unwrap_or_else(|| "b".into()));
    match join {
        Join::Minus => format!("{left} - {}", right.strip_prefix('-').unwrap_or(&right)),
        Join::Bracket => format!("{left}{right}"),
        Join::Paren => format!("{left}({right})"),
        Join::Spread => format!("{left}..{right}"),
    }
}

/// The rule, said once in each message.
fn spaces_note() -> String {
    t!(
        "in a list, a record or the arguments of a call, a space before `-x`, `[` or `(` starts a new value: `[1 -2]` is two numbers, `[x - 1]` one",
        "dans une liste, un enregistrement ou les arguments d'un appel, une espace avant `-x`, `[` ou `(` commence une nouvelle valeur : `[1 -2]` fait deux nombres, `[x - 1]` un seul"
    )
}

/// W012 for one value whose spaces look like two (see `spaced_value`).
fn spaced(before: Span, after: Span, join: Join) -> Option<Diagnostic> {
    let file = source::get(before.file)?;
    let text = file.text.as_bytes();
    let from = before.end as usize;
    let at = from + text.get(from..).map_or(0, |t| t.iter().take_while(|&&c| c == b' ' || c == b'\t').count());
    let wanted = match join {
        Join::Minus => b'-',
        Join::Bracket => b'[',
        Join::Paren => b'(',
        Join::Spread => return None,
    };
    if at == from || text.get(at) != Some(&wanted) {
        return None;
    }
    let gap_span = Span { file: before.file, start: before.end, end: at as u32 };
    let d = match join {
        Join::Minus => {
            // `x - 1` and `x-1` are fine: only a `-` that touches what follows.
            // (`x -= 1` is `x = x - 1`.)
            if text.get(at + 1).is_none_or(|c| c.is_ascii_whitespace() || *c == b'=') {
                return None;
            }
            let minus = Span { file: before.file, start: at as u32, end: at as u32 + 1 };
            Diagnostic::warning("W012", t!("this `-` subtracts", "ce `-` soustrait"))
                .at(minus)
                .label(t!("written like a negative number", "écrit comme un nombre négatif"))
                .note(spaces_note())
                .help({
                    let (one, two) = (joined(before, after, join), code_between(before, after).unwrap_or_else(|| "a -b".into()));
                    t!(
                        "write a space after `-` too: `{one}`; for two values, put them in a list: `[{two}]`",
                        "écrivez aussi une espace après `-` : `{one}` ; pour deux valeurs, mettez-les dans une liste : `[{two}]`"
                    )
                })
                .fix(Fix {
                    title: t!("Add a space after `-`", "Ajouter une espace après `-`"),
                    edits: vec![(minus, "- ".into())],
                    safe: true,
                })
        }
        Join::Bracket => Diagnostic::warning(
            "W012",
            t!("this `[` takes an element of the value before it", "ce `[` prend un élément de la valeur qui le précède"),
        )
        .at(Span { file: before.file, start: at as u32, end: at as u32 + 1 })
        .label(t!("an index, written like a new list", "un indice, écrit comme une nouvelle liste"))
        .note(spaces_note())
        .help({
            let one = code(before).map_or_else(|| "xs[0]".into(), |xs| format!("{xs}[...]"));
            t!("write the index without a space: `{one}`", "écrivez l'indice sans espace : `{one}`")
        })
        .fix(Fix { title: t!("Remove the space", "Supprimer l'espace"), edits: vec![(gap_span, String::new())], safe: true }),
        Join::Paren | Join::Spread => {
            let name = code(before).unwrap_or_else(|| "f".into());
            Diagnostic::warning("W012", t!("this `(` calls `{name}`", "ce `(` appelle `{name}`"))
                .at(Span { file: before.file, start: at as u32, end: at as u32 + 1 })
                .label(t!("a call, written like a new value", "un appel, écrit comme une nouvelle valeur"))
                .note(spaces_note())
                .help(t!("write the call without a space: `{name}(...)`", "écrivez l'appel sans espace : `{name}(...)`"))
                .fix(Fix { title: t!("Remove the space", "Supprimer l'espace"), edits: vec![(gap_span, String::new())], safe: true })
        }
    };
    Some(d)
}
