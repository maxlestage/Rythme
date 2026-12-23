//! A line written under an `else` as if it belonged to it (W013). Without its
//! `end`, an `if` on several lines stops after one expression: what is below
//! runs in every case, though its indentation says the contrary.

use super::Checker;
use crate::ast::{Expr, ExprKind, Stmt};
use crate::diagnostic::Diagnostic;
use crate::source::{self, Span};

impl Checker<'_> {
    /// W013 for the statement at `next`, right after `s`.
    pub(super) fn outside_else(&mut self, s: &Stmt, next: Span) {
        let e = match s {
            Stmt::Let(_, e) | Stmt::Expr(e) => e,
            Stmt::Fn(def) => match def.clauses.last() {
                Some(c) => &c.body,
                None => return,
            },
        };
        if let Some(d) = outside_else(e, next) {
            // (A function may be checked more than once.)
            if !self.diags.iter().any(|o| o.code == d.code && o.span == d.span) {
                self.diags.push(d);
            }
        }
    }
}

/// The place where a statement starts.
pub(super) fn start_of(s: &Stmt) -> Span {
    match s {
        Stmt::Let(p, _) => p.span,
        Stmt::Expr(e) => e.span,
        Stmt::Fn(def) => def.clauses.first().map_or(def.span, |c| c.span),
    }
}

/// `e` and the statement after it, at `next`.
fn outside_else(e: &Expr, next: Span) -> Option<Diagnostic> {
    let text = &source::get(e.span.file)?.text;
    // The code before `at` on its line.
    let before = |at: u32| text.get(..at as usize).map(|t| t.rsplit('\n').next().unwrap_or(""));
    let first_on_line = |at: u32| before(at).filter(|b| b.trim().is_empty());
    let ExprKind::If(_, _, last) = &e.kind else { return None };
    let mut last = last;
    // `else if ...`: the last branch of the chain.
    while let (ExprKind::If(_, _, no), None) = (&last.kind, first_on_line(last.span.start)) {
        last = no;
    }
    // Without `else`, closed by `end`, or with its `else` on one line: nothing to say.
    let written = !(matches!(last.kind, ExprKind::Unit) && last.span.start == last.span.end);
    if !written || e.span.end > last.span.end || next.start < last.span.end {
        return None;
    }
    first_on_line(last.span.start)?;
    let line = before(e.span.start)?;
    let indent = &line[..line.len() - line.trim_start().len()];
    // Further right than the line of the `if`: written as if it were inside.
    let next_indent = first_on_line(next.start)?;
    if next_indent.strip_prefix(indent)?.is_empty() {
        return None;
    }
    // And further right than the `else`, which may start its line elsewhere (`y = do if ...`).
    let otherwise = text[..last.span.start as usize].lines().rev().find(|l| l.trim_start().starts_with("else"))?;
    let indent = &otherwise[..otherwise.len() - otherwise.trim_start().len()];
    if next_indent.strip_prefix(indent)?.is_empty() {
        return None;
    }
    Some(
        Diagnostic::warning("W013", t!("this line is not in the `else`", "cette ligne n'est pas dans le `else`"))
            .at(next)
            .label(t!("runs in every case, after the `if`", "s'exécute dans tous les cas, après le `if`"))
            .secondary(Span { end: e.span.start + 2, ..e.span }, t!("this `if` has no `end`", "ce `if` n'a pas de `end`"))
            .help(t!(
                "to put it in the `else`, add `end` after the last line of the `if`; otherwise, align it with the `if`",
                "pour la mettre dans le `else`, ajoutez `end` après la dernière ligne du `if` ; sinon, alignez-la avec le `if`"
            )),
    )
}
