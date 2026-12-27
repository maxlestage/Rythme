//! Turns tokens into a syntax tree.
//!
//! New lines end statements, except inside `()`, `[]` and `{}`, or when the
//! next line starts with an operator such as `|>` or `.` (to continue a chain).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::bigint::BigInt;
use crate::diagnostic::{Diagnostic, Fallible, Fix};
use crate::lexer::{self, describe, Lexed, StrPart, Tok, Token};
use crate::source::Span;
use crate::symbol::Sym;
use crate::{mistakes, names, removed};

pub fn parse(lexed: Lexed) -> Fallible<Vec<Item>> {
    parse_with_layout(lexed).map(|(items, _)| items)
}

/// Like [`parse`], with the separators of the program (see [`Layout`]).
pub fn parse_with_layout(lexed: Lexed) -> Fallible<(Vec<Item>, Layout)> {
    parse_knowing(lexed, &[])
}

/// Like [`parse_with_layout`], in a file where `names` have a value given by
/// another file.
pub fn parse_knowing(lexed: Lexed, names: &[Sym]) -> Fallible<(Vec<Item>, Layout)> {
    let preds = Rc::new(predicates(&lexed.tokens));
    let value_spans = Rc::new(value_places(&lexed.tokens));
    let values = Rc::new(value_spans.keys().chain(names).copied().collect());
    let jump_names = Rc::new(jump_names(&lexed.tokens));
    let places: Rc<[lexer::Place]> = lexed.places.into();
    // An `if` on several lines may be closed by `end` or not, so an `end` could
    // close it or what is around it. The code is first read without any of
    // these `end`s: a program that can be read so keeps this meaning. When it
    // cannot, the indentation says which `if` each `end` closes, and last,
    // every `if` on several lines is closed by one.
    let mut worst: Option<(usize, Box<Diagnostic>)> = None;
    for ends in [IfEnds::None, IfEnds::Indented, IfEnds::All, IfEnds::Unfinished] {
        let mut p = Parser {
            toks: lexed.tokens.clone(),
            pos: 0,
            sig: vec![true],
            docs: lexed.docs.clone(),
            last: Span::default(),
            depth: 0,
            in_text: false,
            preds: preds.clone(),
            values: Rc::clone(&values),
            value_spans: Rc::clone(&value_spans),
            jump_names: Rc::clone(&jump_names),
            no_do: false,
            commands: HashSet::new(),
            command_ends: HashSet::new(),
            jux: false,
            layout: Layout::default(),
            places: Rc::clone(&places),
            if_ends: ends,
            action: None,
            uses: Vec::new(),
        };
        match p.program() {
            Ok(items) => return Ok((items, p.layout)),
            // The reading that goes the furthest is the one the author meant.
            Err(d) if ends != IfEnds::All && worst.as_ref().is_none_or(|(at, _)| p.pos > *at) => worst = Some((p.pos, d)),
            Err(_) => {}
        }
        if !lexed.tokens.iter().any(|t| t.tok == Tok::If) {
            break;
        }
    }
    let (_, d) = worst.expect("an error, since no reading works");
    let d = ternary(&lexed.tokens, d);
    let d = mistakes::stray_end(&lexed.tokens, &places, d);
    let d = mistakes::foreign_end(&lexed.tokens, |s| values.contains(&s), d);
    let d = mistakes::unclosed(&lexed.tokens, &places, d);
    let mut d = mistakes::open_block(&lexed.tokens, &places, d);
    crate::fix::complete(&mut d);
    Err(mistakes::meant(&lexed.tokens, &places, d))
}

/// Which `if`s written on several lines are closed by `end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IfEnds {
    None,
    /// Those with an `end` at their own indentation, before anything else there.
    Indented,
    All,
    /// Like `Indented`, and the one that the end of the code leaves open: only
    /// to say that its `end` is missing.
    Unfinished,
}

/// How an `if` is written, for the formatter.
#[derive(Clone, Copy, Debug, Default)]
pub struct IfForm {
    /// Its branches hold lines, up to `else` or `end`, instead of one expression.
    pub lines: (bool, bool),
    pub has_else: bool,
    /// Closed by its own `end` (in a chain, the first `if` has it).
    pub end: bool,
}

/// Marks the name that starts `e` with the place where the code gives it a
/// value (see `Parser::value_elsewhere`), for the checker (W011).
fn mark_value_elsewhere(e: &mut Expr, far: Option<(Sym, u32, Span)>) {
    let Some((_, start, at)) = far else { return };
    let mut e = e;
    while e.span.start == start {
        match &mut e.kind {
            ExprKind::Var(_) => {
                e.value_elsewhere = Some(at);
                return;
            }
            ExprKind::Index(x, _)
            | ExprKind::Binary(_, x, _, _)
            | ExprKind::Field(x, ..)
            | ExprKind::Method(x, ..)
            | ExprKind::Call(x, _)
            | ExprKind::Try(x) => e = x,
            _ => return,
        }
    }
}

/// A syntax error in `show [1 2]`, read as an index because the code gives
/// `show` a value elsewhere (see `Parser::value_elsewhere`): says so.
fn far_help(mut d: Box<Diagnostic>, far: Option<(Sym, u32, Span)>) -> Box<Diagnostic> {
    let Some((name, _, at)) = far else { return d };
    if d.code != "E001" || d.incomplete {
        return d;
    }
    let line = crate::source::get(at.file).map_or(0, |f| f.line_col(at.start as usize).0);
    d.helps.push(t!(
        "`{name}` is read as a value here, not called, because the code gives it a value (line {line}): to call it, put its argument in parentheses, like `{name}([1 2])`",
        "`{name}` est lu ici comme une valeur, pas appelé, parce que le code lui donne une valeur (ligne {line}) : pour l'appeler, mettez son argument entre parenthèses, comme `{name}([1 2])`"
    ));
    d
}

/// The 1-based line and column of the start of a span.
fn line_of(span: Span) -> usize {
    crate::source::get(span.file).map_or(0, |f| f.line_col(span.start as usize).0)
}

fn column_of(span: Span) -> usize {
    crate::source::get(span.file).map_or(0, |f| f.line_col(span.start as usize).1)
}

/// A case of `match` whose result is written on several lines, as in Ruby
/// or Python: a case gives one expression, and `do ... end` holds several lines.
fn multi_line_case(mut d: Box<Diagnostic>) -> Box<Diagnostic> {
    if d.code != "E001" || d.incomplete {
        return d;
    }
    d.helps.clear();
    d.helps.push(t!(
        "a case of `match` gives one expression; for a result on several lines, write `do` after `->`, then the lines, then `end`:\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\nor move the lines into a function: `Ok(x) -> handle(x)`",
        "un cas de `match` donne une seule expression ; pour un résultat sur plusieurs lignes, écrivez `do` après `->`, puis les lignes, puis `end` :\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\nou mettez les lignes dans une fonction : `Ok(x) -> traiter(x)`"
    ));
    d
}

/// Ruby's (and C's) `condition ? a : b`, written `if condition then a else b`
/// in Rythme. It never parses: `?` after a value is the operator that stops on
/// `None` or `Err`. A syntax error on a line where a `?` is followed by a
/// value and then by a `:` becomes an error that says so, at the `?`. Only
/// code that does not parse is concerned.
fn ternary(toks: &[Token], d: Box<Diagnostic>) -> Box<Diagnostic> {
    let Some(at) = d.span else { return d };
    if d.code != "E001" || d.incomplete {
        return d;
    }
    let Some(e) = toks.iter().position(|t| t.span.start >= at.start) else { return d };
    let start = toks[..e].iter().rposition(|t| t.tok == Tok::Newline).map_or(0, |i| i + 1);
    let end = toks[e..].iter().position(|t| matches!(t.tok, Tok::Newline | Tok::Eof)).map_or(toks.len(), |i| e + i);
    let colon_after = |q: usize| {
        let mut depth = 0i32;
        for t in &toks[q + 1..end] {
            match t.tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => {
                    depth -= 1;
                    if depth < 0 {
                        return false;
                    }
                }
                Tok::Colon if depth == 0 => return true,
                _ => {}
            }
        }
        false
    };
    let value_after = |t: &Tok| starts_expression(t) || matches!(t, Tok::Minus | Tok::Not | Tok::If | Tok::Match);
    let found: Vec<usize> =
        (start..e).filter(|&q| toks[q].tok == Tok::Question && q + 2 < end && value_after(&toks[q + 1].tok) && colon_after(q)).collect();
    // `even?(x) ? a : b`: the `?` with a space after it, rather than the end of a name.
    let Some(q) = found.iter().copied().find(|&q| toks[q + 1].span.start > toks[q].span.end).or(found.first().copied()) else {
        return d;
    };
    let d = Diagnostic::error("E001", t!("Rythme has no `condition ? a : b`", "Rythme n'a pas de `condition ? a : b`"))
        .at(toks[q].span)
        .label(t!("`?` does not choose between two values", "`?` ne choisit pas entre deux valeurs"))
        .help(t!(
            "write `if condition then a else b`, like `if x > 2 then \"big\" else \"small\"`",
            "écrivez `if condition then a else b`, comme `if x > 2 then \"grand\" else \"petit\"`"
        ))
        .note(t!(
            "after a value, `?` takes it out of `Some(x)` or `Ok(x)` and stops on `None` or `Err(e)`; at the end of a name, it is part of the name (`even?`)",
            "après une valeur, `?` la sort de `Some(x)` ou `Ok(x)` et s'arrête sur `None` ou `Err(e)` ; à la fin d'un nom, il fait partie du nom (`even?`)"
        ));
    match ternary_fix(&toks[start..end], q - start) {
        Some(fix) => d.fix(fix).boxed(),
        None => d.boxed(),
    }
}

/// `cond ? a : b` on a line (`toks`, the `?` at `q`): `if cond then a else b`.
fn ternary_fix(toks: &[Token], q: usize) -> Option<crate::diagnostic::Fix> {
    // The condition: back from the `?` to an `=`, a `,`, an open bracket or the start of the line.
    let mut depth = 0i32;
    let mut first = q;
    while first > 0 {
        match toks[first - 1].tok {
            Tok::RParen | Tok::RBracket | Tok::RBrace => depth += 1,
            Tok::LParen | Tok::LBracket | Tok::LBrace if depth == 0 => break,
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth -= 1,
            Tok::Eq | Tok::Comma | Tok::Arrow | Tok::Then | Tok::Else | Tok::PipeGt if depth == 0 => break,
            _ => {}
        }
        first -= 1;
    }
    // The `:` and the end of the second value.
    let mut depth = 0i32;
    let mut colon = None;
    let mut last = toks.len();
    for (i, t) in toks.iter().enumerate().skip(q + 1) {
        match t.tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace if depth == 0 => {
                last = i;
                break;
            }
            Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
            Tok::Colon if depth == 0 && colon.is_none() => colon = Some(i),
            Tok::Comma | Tok::Question if depth == 0 => {
                last = i;
                break;
            }
            _ => {}
        }
    }
    let colon = colon?;
    if first == q || colon == q + 1 || last <= colon + 1 {
        return None;
    }
    let file = crate::source::get(toks[q].span.file)?;
    let code = |a: usize, b: usize| file.text.get(toks[a].span.start as usize..toks[b - 1].span.end as usize).map(str::to_string);
    let (cond, yes, no) = (code(first, q)?, code(q + 1, colon)?, code(colon + 1, last)?);
    let span = Span::new(toks[q].span.file, toks[first].span.start as usize, toks[last - 1].span.end as usize);
    Some(crate::diagnostic::Fix::replace(span, format!("if {cond} then {yes} else {no}"), true))
}

/// The names of the functions defined with a `?` at the end in this code:
/// `fn adult?(person) = ...`.
pub fn predicates(toks: &[Token]) -> Vec<Sym> {
    let mut out = Vec::new();
    for w in toks.windows(3) {
        if let [Token { tok: Tok::Fn, .. }, name @ Token { tok: Tok::Ident(s), .. }, q] = w {
            if q.tok == Tok::Question && q.span.start == name.span.end {
                out.push(Sym::new(&format!("{s}?")));
            }
        }
    }
    out
}

/// `even?` written at `i`: a name directly followed by `?` is one name, the
/// name of a function that answers a question, when `(` follows directly
/// (`even?(4)`) or when a function of that name exists: a built-in one, or
/// one defined in the code (`preds`). Otherwise the `?` is the operator that
/// stops on `None` or `Err` (`value?`).
pub fn predicate_at(toks: &[Token], i: usize, preds: &[Sym]) -> Option<Sym> {
    let (Tok::Ident(s), Some(q)) = (&toks[i].tok, toks.get(i + 1)) else { return None };
    if q.tok != Tok::Question || q.span.start != toks[i].span.end {
        return None;
    }
    let name = Sym::new(&format!("{s}?"));
    let call = toks.get(i + 2).is_some_and(|t| t.tok == Tok::LParen && t.span.start == q.span.end);
    // A name removed in Rythme 2.0 (`even?`) stays one name, as before, so that
    // its error names the function to use and `rythme fix` can write it.
    let known = |n: &str| names::is_builtin(n) || removed::removed(n).is_some();
    (call || preds.contains(&name) || known(&name.name())).then_some(name)
}

/// Does the name `unless` at `i` start `unless condition then a else b`? It
/// does when the start of a value follows on the same line: a name, a number,
/// a text, a symbol, `not`..., or a bracket after a space (`unless(x)` and
/// `unless[0]`, without a space, use a value named `unless`).
pub fn unless_at(toks: &[Token], i: usize) -> bool {
    if !matches!(&toks[i].tok, Tok::Ident(s) if &*s.name() == "unless") {
        return false;
    }
    let Some(next) = toks.get(i + 1) else { return false };
    match next.tok {
        Tok::Int(_)
        | Tok::Float(_)
        | Tok::Str(_)
        | Tok::Ident(_)
        | Tok::Ctor(_)
        | Tok::Symbol(_)
        | Tok::True
        | Tok::False
        | Tok::Not
        | Tok::If
        | Tok::Match
        | Tok::Fn => true,
        Tok::LParen | Tok::LBracket => next.span.start > toks[i].span.end,
        _ => false,
    }
}

/// The names this code gives to values: defined with `=` (`x = 1`,
/// `[a b] = xs`, `f = fn(x) = x`), parameters of functions and blocks, and
/// the names of the patterns of `match` (before `->`). The names on a line
/// before `=` or `->` all count, and those inside texts too: a few more
/// names than needed, never fewer. A call without parentheses whose first
/// argument starts with `[` or `-` needs a name that is not among them (see
/// [`command_at`]).
pub fn value_names(toks: &[Token]) -> HashSet<Sym> {
    value_places(toks).into_keys().collect()
}

/// The names of [`value_names`], each with the first place where it is given a value.
fn value_places(toks: &[Token]) -> HashMap<Sym, Span> {
    let mut out = HashMap::new();
    names_of_values(toks, &mut out);
    out
}

/// Does a function of this line have its body below: is one `fn(...)` not
/// followed by `=`? (The `=` of `fn(x n = 2)` is in its parentheses.)
pub fn body_below(line: &[&Tok]) -> bool {
    line.iter().enumerate().any(|(i, t)| {
        let mut depth = 0;
        **t == Tok::Fn
            && line[i..].iter().all(|t| {
                match t {
                    Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                    Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
                    _ => {}
                }
                **t != Tok::Eq || depth > 0
            })
    })
}

/// Is this name `break` or `continue`, what leaves a loop or goes on with it?
pub fn is_jump(s: Sym) -> bool {
    lexer::LOOP_WORDS.contains(&&*s.name())
}

/// Does the code of this file use `s`, `break` or `continue`, as a name?
pub fn jump_is_a_name(s: Sym, file: u32) -> bool {
    let text = crate::source::get(file).map(|f| f.text.clone());
    text.and_then(|t| lexer::lex(&t, file).ok()).is_some_and(|l| jump_names(&l.tokens).contains(&s))
}

/// The error for `break` or `continue` used as a value, or followed by one.
pub fn jump_alone(s: Sym, at: Span) -> Diagnostic {
    Diagnostic::error("E001", t!("`{s}` is written alone: it gives no value", "`{s}` s'écrit seul : il ne donne aucune valeur")).at(at)
}

/// `break` and `continue` are words like any other, except in a loop of a
/// program that gives them no other meaning: those that this code uses as
/// names (`break = 5`, `fn continue(x)`, a parameter), and where. A field
/// (`p.break`, `{break: 1}`) is not one.
fn jump_names(toks: &[Token]) -> HashSet<Sym> {
    fn holds(toks: &[Token]) -> bool {
        toks.iter().any(|t| match &t.tok {
            Tok::Ident(s) => is_jump(*s),
            Tok::Str(parts) => parts.iter().any(|p| matches!(p, StrPart::Code(code) if holds(code))),
            _ => false,
        })
    }
    if !holds(toks) {
        return HashSet::new();
    }
    let mut out = HashSet::new();
    let mut kept: Vec<Token> = Vec::with_capacity(toks.len());
    let mut open: Vec<&Tok> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        match &t.tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => open.push(&t.tok),
            Tok::RParen | Tok::RBracket | Tok::RBrace => drop(open.pop()),
            Tok::Ident(s) if is_jump(*s) => {
                let before = i.checked_sub(1).map(|j| &toks[j].tok);
                let key = matches!(open.last(), Some(Tok::LBrace)) && matches!(toks.get(i + 1).map(|t| &t.tok), Some(Tok::Colon));
                match before {
                    Some(Tok::Dot) => continue,
                    _ if key => continue,
                    // `fn break(x)`.
                    Some(Tok::Fn) => drop(out.insert(*s)),
                    _ => {}
                }
                // `then break`, in the block of a default value too: never the
                // place that gives a name its meaning.
                let start = kept.iter().rev().find(|t| !matches!(t.tok, Tok::Newline));
                let ends =
                    matches!(toks.get(i + 1).map(|t| &t.tok), None | Some(Tok::Newline | Tok::Eof | Tok::End | Tok::Else | Tok::RParen));
                if ends && matches!(start.map(|t| &t.tok), Some(Tok::Then | Tok::Else | Tok::Do | Tok::Arrow)) {
                    continue;
                }
            }
            _ => {}
        }
        kept.push(t.clone());
    }
    out.extend(value_names(&kept).into_iter().filter(|s| is_jump(*s)));
    out
}

fn names_of_values(toks: &[Token], out: &mut HashMap<Sym, Span>) {
    for (i, t) in toks.iter().enumerate() {
        match &t.tok {
            // `pattern = value` and `pattern -> body`: the names before it, on its line.
            Tok::Eq | Tok::Arrow => {
                let mut depth = 0usize;
                let mut found = Vec::new();
                let mut j = i;
                while j > 0 {
                    j -= 1;
                    match &toks[j].tok {
                        Tok::RParen | Tok::RBracket | Tok::RBrace => depth += 1,
                        Tok::LParen | Tok::LBracket | Tok::LBrace if depth == 0 => break,
                        Tok::LParen | Tok::LBracket | Tok::LBrace => depth -= 1,
                        Tok::Newline if depth == 0 => break,
                        Tok::Eq | Tok::Arrow | Tok::Do | Tok::Then | Tok::Else => break,
                        // `fn name(x) = ...` and `fn(x) = ...`: `name` is a
                        // function, and the parameters are found below.
                        Tok::Fn => {
                            found.retain(|&k| k != j + 1);
                            break;
                        }
                        Tok::Ident(_) => found.push(j),
                        _ => {}
                    }
                }
                for k in found.into_iter().rev() {
                    if let Tok::Ident(s) = &toks[k].tok {
                        out.entry(*s).or_insert(toks[k].span);
                    }
                }
            }
            // `fn name(params)` and `fn(params)`.
            Tok::Fn => {
                let mut j = i + 1;
                while matches!(toks.get(j).map(|t| &t.tok), Some(Tok::Ident(_) | Tok::Question)) {
                    j += 1;
                }
                if !matches!(toks.get(j).map(|t| &t.tok), Some(Tok::LParen)) {
                    continue;
                }
                let mut depth = 0usize;
                while let Some(t) = toks.get(j) {
                    match &t.tok {
                        Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                        Tok::RParen | Tok::RBracket | Tok::RBrace => {
                            depth = depth.saturating_sub(1);
                            if depth == 0 {
                                break;
                            }
                        }
                        Tok::Ident(s) => {
                            out.entry(*s).or_insert(t.span);
                        }
                        Tok::Eof => break,
                        _ => {}
                    }
                    j += 1;
                }
            }
            // `for x in xs`, `for key value in ages`.
            Tok::For => {
                for t in toks[i + 1..].iter().take_while(|t| !matches!(&t.tok, Tok::Newline | Tok::Eof | Tok::Do)) {
                    match &t.tok {
                        Tok::Ident(s) if &*s.name() == "in" => break,
                        Tok::Ident(s) => {
                            out.entry(*s).or_insert(t.span);
                        }
                        _ => {}
                    }
                }
            }
            // `do |x, y|` and `{ |x| ... }`.
            Tok::Do | Tok::LBrace if matches!(toks.get(i + 1).map(|t| &t.tok), Some(Tok::Bar)) => {
                for t in toks[i + 2..].iter().take_while(|t| !matches!(t.tok, Tok::Bar | Tok::Newline | Tok::Eof)) {
                    if let Tok::Ident(s) = &t.tok {
                        out.entry(*s).or_insert(t.span);
                    }
                }
            }
            Tok::Str(parts) => {
                for part in parts {
                    if let StrPart::Code(code) = part {
                        names_of_values(code, out);
                    }
                }
            }
            _ => {}
        }
    }
}

/// A call without parentheses, as in Ruby: `puts "Hello"`, `print x, y`,
/// `assert_eq total, 42`. It starts a statement or a result (see
/// `Parser::result`): a name (`even?` too), then,
/// on the same line, the start of a value: a number, a text, a symbol, a
/// name, a constructor, `true`, `false`, `not`, `if`, `match` or `fn`. A `[` after a space
/// (`puts [1 2]`) or a `-` after a space and right before a number or a
/// name (`puts -1`) starts an argument too, but only when the code gives no
/// value this name (see [`value_names`]): like in Ruby, `x [0]` and `x -1`
/// keep their meaning, `x[0]` and `x - 1`, when `x` is a value. A `(` right
/// after the name, or after a space, is the usual call. Gives the index of
/// the first token of the arguments.
/// An `async fn` inside a function or a block.
fn nested_async(span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "E001",
        t!(
            "an `async fn` can only be defined at the top level of a file",
            "une `async fn` ne peut être définie qu'au premier niveau d'un fichier"
        ),
    )
    .at(span)
    .help(t!(
        "move it outside of the function or block: its task runs on its own, apart from the values around it",
        "déplacez-la en dehors de la fonction ou du bloc : sa tâche tourne seule, à part des valeurs qui l'entourent"
    ))
    .boxed()
}

/// `async fn name`: the start of an `async fn`, never a call of `async`.
pub fn async_fn_at(toks: &[Token], i: usize) -> bool {
    matches!(toks.get(i).map(|t| &t.tok), Some(Tok::Ident(s)) if &*s.name() == "async")
        && matches!(toks.get(i + 1).map(|t| &t.tok), Some(Tok::Fn))
        && matches!(toks.get(i + 2).map(|t| &t.tok), Some(Tok::Ident(_)))
}

/// `requires n > 0`: is it a promise? Only where the word starts a line and a
/// condition follows, written in a way that was never accepted before (a call
/// without parentheses). `requires - n`, `requires = 1` and `requires` alone
/// still use the name `requires`; and so does `requires (a + b) > 0`, unless
/// the program gives no value to this name and the line is in the `place` of
/// such a promise: the top of a function (`fn`) or of a loop.
pub fn promise_at(toks: &[Token], i: usize, preds: &[Sym], values: &HashSet<Sym>, place: Option<&str>) -> Option<PromiseKind> {
    let Tok::Ident(s) = &toks[i].tok else { return None };
    let kind = PromiseKind::of(&s.name())?;
    let next = toks.get(i + 1)?;
    let paren = next.tok == Tok::LParen && next.span.start > toks[i].span.end && !values.contains(s);
    let function = |t: &[Token]| t[0].tok == Tok::Fn && matches!(&t[1].tok, Tok::Ident(n) if n == s);
    let paren = paren && !toks.windows(2).any(function);
    let here = place.is_some_and(|what| promise_goes_in(kind, what));
    (paren && here || !matches!(next.tok, Tok::Fn) && command_at(toks, i, preds, values) == Some(i + 1)).then_some(kind)
}

/// Is `what` (`fn`, `for`, `while`...) what this promise speaks of?
fn promise_goes_in(kind: PromiseKind, what: &str) -> bool {
    match kind {
        PromiseKind::Invariant => matches!(what, "for" | "while"),
        PromiseKind::Requires | PromiseKind::Ensures => what == "fn",
    }
}

pub fn command_at(toks: &[Token], i: usize, preds: &[Sym], values: &HashSet<Sym>) -> Option<usize> {
    let Tok::Ident(s) = &toks[i].tok else { return None };
    if &*s.name() == "_" || unless_at(toks, i) || async_fn_at(toks, i) {
        return None;
    }
    let (name, j) = match predicate_at(toks, i, preds) {
        Some(name) => (name, i + 2),
        None => (*s, i + 1),
    };
    let next = toks.get(j)?;
    let spaced = next.span.start > toks[j - 1].span.end;
    let free = || !values.contains(&name);
    let ok = match &next.tok {
        Tok::Int(_)
        | Tok::Big(_)
        | Tok::Float(_)
        | Tok::Str(_)
        | Tok::Symbol(_)
        | Tok::Ident(_)
        | Tok::Ctor(_)
        | Tok::True
        | Tok::False
        | Tok::Not
        | Tok::If
        | Tok::Match
        | Tok::Fn => true,
        Tok::LBracket => spaced && free(),
        Tok::Minus => {
            spaced
                && free()
                && toks.get(j + 1).is_some_and(|n| {
                    n.span.start == next.span.end && matches!(n.tok, Tok::Int(_) | Tok::Big(_) | Tok::Float(_) | Tok::Ident(_))
                })
        }
        _ => false,
    };
    ok.then_some(j)
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    /// Are new lines significant here? (no inside brackets)
    sig: Vec<bool>,
    docs: HashMap<usize, String>,
    /// Span of the last consumed token.
    last: Span,
    /// How many expressions are being read inside each other.
    depth: usize,
    /// Reading the `{...}` of a text.
    in_text: bool,
    /// The functions defined with a name ending with `?` (see `predicates`).
    preds: Rc<Vec<Sym>>,
    /// The names given to values (see `value_names`).
    values: Rc<HashSet<Sym>>,
    /// The same names, with the first place where each is given a value.
    value_spans: Rc<HashMap<Sym, Span>>,
    /// `break` and `continue`, when the code uses them as names (see `jump_names`).
    jump_names: Rc<HashSet<Sym>>,
    /// Reading the arguments of a call without parentheses: a `do` block
    /// that follows is given to that call, not to its last argument.
    no_do: bool,
    /// The places of the calls without parentheses read so far.
    commands: HashSet<Span>,
    /// Where those calls end, to know that one ends just before a comma.
    command_ends: HashSet<u32>,
    /// Reading the elements of a sequence (a list, the arguments of a call, a
    /// record...): a `[`, `(`, `-x` or `..x` after a space starts the next
    /// element instead of continuing this one (`[1 -2]`, `[[1] [2]]`).
    jux: bool,
    /// The brackets and their separators, for the formatter.
    layout: Layout,
    /// Where each token is on its line (empty inside a text).
    places: Rc<[lexer::Place]>,
    if_ends: IfEnds,
    /// The place of a token that starts a statement or a result: an `if` there
    /// is an action, which may have no `else`.
    action: Option<usize>,
    /// The names of the files used so far (`use geometry`).
    uses: Vec<Sym>,
}

/// What the formatter needs to know of the separators of a program: where a
/// comma is implied (`[1 2]`), and every bracket with its commas.
#[derive(Default, Debug, Clone)]
pub struct Layout {
    /// The places (offsets in the file) after an element where a comma is
    /// implied, because the next element follows without one.
    pub implied: Vec<u32>,
    pub brackets: Vec<Bracket>,
    /// How each `if` is written, by its place in the file.
    pub ifs: HashMap<u32, IfForm>,
    /// Each loop, by its place in the file: is it written on one line,
    /// without `end` (`for x in xs do print(x)`)?
    pub loops: HashMap<u32, bool>,
    /// Where the last `if` on several lines without its `end` stops: at the
    /// end of what is typed in the interactive mode, its `end` may still come.
    pub open_if: Option<u32>,
}

/// A list of things separated by commas: `[a b]`, `f(a b)`, `{a: 1}`,
/// `print a, b`, `fn f(a b)`, `|a, b|`...
#[derive(Debug, Clone)]
pub struct Bracket {
    /// From the first element to the last (offsets in the file).
    pub start: u32,
    pub end: u32,
    /// Its elements are expressions, read with the rules of `jux`.
    pub values: bool,
    pub seps: Vec<Sep>,
}

/// The place between two elements of a bracket.
#[derive(Debug, Clone)]
pub struct Sep {
    /// The comma written there, if any (its offset).
    pub comma: Option<u32>,
    /// The next element starts with a token that would continue the one
    /// before if nothing separated them: `[`, `(`, `-`, `..`.
    pub joins: bool,
    /// The element before ends with a call without parentheses, which would
    /// take the next element as one more argument.
    pub absorbs: bool,
    /// A comma after the last element (`[a b]`).
    pub trailing: bool,
}

/// Deeper nesting is surely a mistake, and would exhaust the stack.
const MAX_NESTING: usize = 256;

/// The deepest expression accepted (see `Expr::depth`): a chain like
/// `a + b + c + ...` nests one level per operator, without brackets.
const MAX_DEPTH: u32 = 1000;

/// Tokens that may start a line and still continue the previous expression.
pub fn is_continuation(t: &Tok) -> bool {
    matches!(
        t,
        Tok::PipeGt
            | Tok::Dot
            | Tok::Plus
            | Tok::Star
            | Tok::Slash
            | Tok::SlashSlash
            | Tok::Percent
            | Tok::StarStar
            | Tok::EqEq
            | Tok::NotEq
            | Tok::Lt
            | Tok::Le
            | Tok::Gt
            | Tok::Ge
            | Tok::And
            | Tok::Or
            | Tok::DotDot
    )
}

/// Can an element of a bracket start with this token (written without a comma
/// before it)? An expression, a spread `..x`, a negative number, a pattern, a
/// type or a field.
fn starts_element(t: &Tok) -> bool {
    starts_expression(t) || matches!(t, Tok::Minus | Tok::DotDot | Tok::Not | Tok::If | Tok::Match | Tok::For)
}

/// Would this token, after an element, continue it if no comma separated
/// them? `[a, [0]]` without its comma is `[a[0]]` (see `Parser::splits`).
fn joins(t: &Tok) -> bool {
    matches!(t, Tok::LBracket | Tok::LParen | Tok::Minus | Tok::DotDot)
}

fn starts_expression(t: &Tok) -> bool {
    matches!(
        t,
        Tok::Int(_)
            | Tok::Big(_)
            | Tok::Float(_)
            | Tok::Str(_)
            | Tok::Ident(_)
            | Tok::Ctor(_)
            | Tok::True
            | Tok::False
            | Tok::LBracket
            | Tok::LBrace
            | Tok::LParen
            | Tok::Fn
            | Tok::Symbol(_)
    )
}

fn merge_fn(prev: &mut Rc<FnDef>, new: &mut Option<Rc<FnDef>>) -> Fallible<()> {
    let Some(n) = new.as_ref() else { return Ok(()) };
    if prev.name.is_none() || prev.name != n.name {
        return Ok(());
    }
    if let Some(value) = prev.clauses.iter().chain(&n.clauses).find_map(|c| c.defaults.first()) {
        return Err(default_in_cases(prev, n, value.span));
    }
    if let Some(at) = prev.clauses.iter().chain(&n.clauses).find_map(|c| crate::ast::promises(&c.body).next()) {
        let name = n.name.unwrap();
        return Err(Diagnostic::error(
            "E001",
            t!(
                "`{name}` has several definitions: a promise needs a function with only one",
                "`{name}` a plusieurs définitions : une promesse demande une fonction qui n'en a qu'une"
            ),
        )
        .at(at.written().span)
        .label(t!("a promise", "une promesse"))
        .secondary(n.span, t!("another definition of `{name}`", "une autre définition de `{name}`"))
        .help(t!(
            "keep one definition, and choose the case in it with `match`",
            "gardez une seule définition, et choisissez le cas dedans avec `match`"
        ))
        .boxed());
    }
    if prev.arity != n.arity {
        let name = n.name.unwrap();
        return Err(Diagnostic::error(
            "E004",
            t!(
                "all the definitions of `{name}` must have the same number of parameters",
                "toutes les définitions de `{name}` doivent avoir le même nombre de paramètres"
            ),
        )
        .at(n.span)
        .label(t!("{} parameter(s) here", "{} paramètre(s) ici", n.arity))
        .secondary(prev.span, t!("{} parameter(s) here", "{} paramètre(s) ici", prev.arity))
        .help(t!("to keep both, give one of them another name", "pour garder les deux, donnez un autre nom à l'une d'elles"))
        .boxed());
    }
    let n = Rc::try_unwrap(new.take().unwrap()).expect("fresh definition");
    let p = Rc::get_mut(prev).expect("fresh definition");
    p.clauses.extend(n.clauses);
    p.is_async |= n.is_async;
    if p.doc.is_none() {
        p.doc = n.doc;
    }
    Ok(())
}

/// A function with several definitions, one of which has a parameter with a
/// default value, written at `value`.
fn default_in_cases(prev: &FnDef, new: &FnDef, value: Span) -> Box<Diagnostic> {
    let name = new.name.map(|n| n.to_string()).unwrap_or_default();
    let mine = new.clauses.iter().any(|c| !c.defaults.is_empty());
    let other = if mine { prev.span } else { new.span };
    Diagnostic::error(
        "E001",
        t!(
            "`{name}` has several definitions: none of them can give a parameter a default value",
            "`{name}` a plusieurs définitions : aucune ne peut donner une valeur par défaut à un paramètre"
        ),
    )
    .at(value)
    .label(t!("a default value", "une valeur par défaut"))
    .secondary(other, t!("another definition of `{name}`", "une autre définition de `{name}`"))
    .help(t!(
        "keep one definition, and choose the case in it with `match`; or give the other definitions another name",
        "gardez une seule définition, et choisissez le cas dedans avec `match` ; ou donnez un autre nom aux autres définitions"
    ))
    .boxed()
}

/// `cond` as a function of the names it may use besides those around it.
/// `span`: its place, with the parentheses around it.
fn condition_of(params: Vec<Pattern>, cond: Expr, span: Span) -> Expr {
    let arity = params.len();
    let clause = Clause { params, defaults: Vec::new(), guard: None, body: cond, span, ret: None };
    let def = FnDef { name: None, clauses: vec![Rc::new(clause)], arity, doc: None, span, is_async: false };
    Expr::new(ExprKind::Lambda(Rc::new(def)), span)
}

/// Adds a statement to a block; consecutive `fn` with the same name become one function.
fn push_stmt(stmts: &mut Vec<Stmt>, s: Stmt) -> Fallible<()> {
    let Stmt::Fn(new) = s else {
        stmts.push(s);
        return Ok(());
    };
    let mut new = Some(new);
    if let Some(Stmt::Fn(prev)) = stmts.last_mut() {
        merge_fn(prev, &mut new)?;
    }
    if let Some(new) = new {
        stmts.push(Stmt::Fn(new));
    }
    Ok(())
}

fn push_item(items: &mut Vec<Item>, it: Item) -> Fallible<()> {
    let Item::Stmt(Stmt::Fn(new)) = it else {
        items.push(it);
        return Ok(());
    };
    let mut new = Some(new);
    if let Some(Item::Stmt(Stmt::Fn(prev))) = items.last_mut() {
        merge_fn(prev, &mut new)?;
    }
    if let Some(new) = new {
        items.push(Item::Stmt(Stmt::Fn(new)));
    }
    Ok(())
}

impl Parser {
    // ----- token access -------------------------------------------------

    fn significant(&self) -> bool {
        *self.sig.last().unwrap_or(&true)
    }

    fn skip_soft(&mut self) {
        if !self.significant() {
            while matches!(self.toks[self.pos].tok, Tok::Newline) {
                self.pos += 1;
            }
        }
    }

    fn peek(&mut self) -> &Tok {
        self.skip_soft();
        &self.toks[self.pos].tok
    }

    fn peek_token(&mut self) -> Token {
        self.skip_soft();
        self.toks[self.pos].clone()
    }

    fn raw(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn advance(&mut self) -> Token {
        self.skip_soft();
        let t = self.toks[self.pos].clone();
        if t.tok != Tok::Eof {
            self.pos += 1;
        }
        self.last = t.span;
        t
    }

    fn skip_newlines(&mut self) {
        while matches!(self.toks[self.pos].tok, Tok::Newline) {
            self.pos += 1;
        }
    }

    fn past_newlines(&self) -> &Tok {
        let mut i = self.pos;
        while matches!(self.toks[i].tok, Tok::Newline) {
            i += 1;
        }
        &self.toks[i].tok
    }

    /// The next token, looking past new lines only if the next line continues
    /// the current expression (it starts with `|>`, `.`, `+`...).
    fn peek_cont(&mut self) -> &Tok {
        self.skip_soft();
        let mut i = self.pos;
        while matches!(self.toks[i].tok, Tok::Newline) {
            i += 1;
        }
        if i != self.pos && !is_continuation(&self.toks[i].tok) {
            return &self.toks[self.pos].tok;
        }
        &self.toks[i].tok
    }

    fn take_cont(&mut self) -> Token {
        if is_continuation(self.past_newlines()) {
            self.skip_newlines();
        }
        self.advance()
    }

    fn eat(&mut self, t: &Tok) -> bool {
        if self.peek() == t {
            self.advance();
            true
        } else {
            false
        }
    }

    fn nested<T, E>(&mut self, sig: bool, f: impl FnOnce(&mut Self) -> Result<T, E>) -> Result<T, E> {
        self.sig.push(sig);
        let no_do = std::mem::replace(&mut self.no_do, false);
        let jux = std::mem::replace(&mut self.jux, false);
        let r = f(self);
        self.jux = jux;
        self.no_do = no_do;
        self.sig.pop();
        r
    }

    /// Reads a part of an element that a keyword closes (the condition of an
    /// `if`, its `then` branch, what a `for` goes through): no element can
    /// end there, so a space separates nothing (`[if x -1 > 0 then a else
    /// b]` subtracts).
    fn whole<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let jux = std::mem::replace(&mut self.jux, false);
        let r = f(self);
        self.jux = jux;
        r
    }

    /// In a sequence (a list, the arguments of a call...), does the token
    /// here start the next element, after a space, rather than continue this
    /// one? `[a [0]]`, `[a (b)]`, `[a -1]`, `[a ..b]` (a `-` or `..` touching
    /// what follows).
    fn splits(&self) -> bool {
        if !self.jux {
            return false;
        }
        let t = &self.toks[self.pos];
        if t.span.start <= self.last.end {
            return false;
        }
        match t.tok {
            Tok::LBracket | Tok::LParen => true,
            Tok::Minus | Tok::DotDot => self.toks.get(self.pos + 1).is_some_and(|n| n.span.start == t.span.end && n.tok != Tok::Newline),
            _ => false,
        }
    }

    /// The position of the next token that is not a new line.
    fn next_pos(&self) -> usize {
        let mut i = self.pos;
        while matches!(self.toks[i].tok, Tok::Newline) {
            i += 1;
        }
        i
    }

    // ----- errors -------------------------------------------------------

    fn unexpected(&mut self, expected: String) -> Box<Diagnostic> {
        let comma = self.after_command();
        let tok = self.peek_token();
        let mut d = self.unexpected_token(&tok, expected);
        if comma && d.helps.is_empty() {
            d.helps.push(commas_help());
        }
        d
    }

    fn unexpected_token(&self, tok: &Token, expected: String) -> Box<Diagnostic> {
        let found = describe(&tok.tok);
        let mut d = Diagnostic::error("E001", t!("expected {expected}, found {found}", "il faut ici {expected}, mais il y a {found}"))
            .at(tok.span)
            .label(t!("expected {expected} here", "il faut ici {expected}"));
        d = self.hint_for(d, &tok.tok);
        if tok.tok == Tok::Eof {
            d = d.incomplete();
        }
        d.boxed()
    }

    /// `a et b`, `non a`: `and` and `not` in another language, at this token
    /// or just before it (not the name of a value of the program).
    fn logic_word(&self) -> Option<(String, crate::diagnostic::Fix)> {
        let word = |i: usize| match &self.toks[i].tok {
            Tok::Ident(s) if self.values.contains(s) => None,
            _ => mistakes::logic_word(&self.toks, i),
        };
        word(self.pos).or_else(|| word(self.pos.checked_sub(1)?))
    }

    fn hint_for(&self, d: Diagnostic, tok: &Tok) -> Diagnostic {
        match tok {
            Tok::Eq => d.help(t!("to compare two values, use `==`", "pour comparer deux valeurs, utilisez `==`")),
            Tok::FatArrow => d.help(t!(
                "use `->` in `match` cases; a dict is built with `dict([[key value] ...])`",
                "utilisez `->` dans les cas d'un `match` ; un dictionnaire se construit avec `dict([[clé valeur] ...])`"
            )),
            Tok::AmpAmp => d.help(t!("use `and` to combine conditions", "utilisez `and` pour combiner des conditions")),
            Tok::BarBar => d.help(t!("use `or` to combine conditions", "utilisez `or` pour combiner des conditions")),
            Tok::Bang => d.help(t!("use `not` to negate a condition: `not done`", "utilisez `not` pour inverser une condition : `not fini`")),
            Tok::Reserved(s) => d.help(lexer::reserved_help(&s.name())),
            // `print("a", end="")`: a name, for its author.
            Tok::End if matches!(self.toks.get(self.next_pos() + 1).map(|t| &t.tok), Some(Tok::Eq)) => d,
            // `for x in xs do print(x)`, more lines, then `end`.
            Tok::End => d.help(t!(
                "this `end` closes nothing. A loop or an `if` whose body follows on the same line is complete without `end`:\n  for x in xs do print(x)\nTo give it several lines, start them on the line after `do` (or `then`):\n  for x in xs do\n    print(x)\n  end",
                "ce `end` ne ferme rien. Une boucle ou un `if` dont le corps suit sur la même ligne est complet sans `end` :\n  for x in xs do print(x)\nPour lui donner plusieurs lignes, commencez-les sur la ligne après `do` (ou `then`) :\n  for x in xs do\n    print(x)\n  end"
            )),
            // Inside `"{...}"`, braces and `:` are rather meant literally (see `text`).
            Tok::LBrace | Tok::Colon if self.in_text => d,
            Tok::LBrace => d.help(t!(
                "Rythme does not use braces for blocks: write `do` ... `end`, or put a function body on the following lines and finish with `end`",
                "Rythme n'utilise pas d'accolades pour les blocs : écrivez `do` ... `end`, ou mettez le corps d'une fonction sur les lignes suivantes et terminez par `end`"
            )),
            Tok::Colon => d.help(mistakes::block_help()),
            // `read %notes.txt`: REBOL names its files with `%`.
            Tok::Percent => d.help(t!(
                "a file is named by a text: `read(\"notes.txt\")` (REBOL writes `%notes.txt`); `%` gives the remainder of a division: `7 % 3`",
                "un fichier se nomme par un texte : `read(\"notes.txt\")` (REBOL écrit `%notes.txt`) ; `%` donne le reste d'une division : `7 % 3`"
            )),
            _ => d,
        }
    }

    fn reserved_error(&self, s: Sym, span: Span) -> Box<Diagnostic> {
        let word = s.name();
        // `import csv`: functions of the language, not a file to use.
        let library = match self.toks.get(self.pos + 1).map(|t| &t.tok) {
            Some(Tok::Ident(name)) if &*word == "import" && self.toks[self.pos].span == span => crate::suggest::library_hint(&name.name()),
            _ => None,
        };
        Diagnostic::error("E001", t!("`{word}` is not used in Rythme", "`{word}` n'est pas utilisé en Rythme"))
            .at(span)
            .label(t!("comes from another language", "vient d'un autre langage"))
            .help(library.unwrap_or_else(|| lexer::reserved_help(&word)))
            .boxed()
    }

    // ----- program and statements --------------------------------------

    fn program(&mut self) -> Fallible<Vec<Item>> {
        let mut items = Vec::new();
        loop {
            self.skip_newlines();
            if matches!(self.raw(), Tok::Eof) {
                return Ok(items);
            }
            let async_fn = self.at_async_fn();
            let item = match self.peek() {
                Tok::Type => self.type_def()?,
                Tok::Test => self.test_def()?,
                Tok::Use => self.use_def()?,
                _ if async_fn => Item::Stmt(self.async_fn_def()?),
                _ => Item::Stmt(self.stmt()?),
            };
            let stmt = if let Item::Stmt(s) = &item { Some(s) } else { None };
            self.stmt_end(stmt)?;
            if let Item::Use(u) = &item {
                self.uses.extend(u.name.map(|(n, _)| n));
            }
            push_item(&mut items, item)?;
        }
    }

    fn stmt_end(&mut self, stmt: Option<&Stmt>) -> Fallible<()> {
        if matches!(self.raw(), Tok::Newline | Tok::Eof | Tok::End) {
            return Ok(());
        }
        let tok = self.toks[self.pos].clone();
        if let Tok::Reserved(s) = tok.tok {
            return Err(self.reserved_error(s, tok.span));
        }
        if let Some(d) = self.foreign_end_of(stmt) {
            return Err(d);
        }
        let found = describe(&tok.tok);
        let mut d = Diagnostic::error("E001", t!("unexpected here: {found}", "inattendu ici : {found}"))
            .at(tok.span)
            .label(t!("the statement should end before this", "l'instruction devrait se terminer avant ceci"));
        let callee = match stmt {
            Some(Stmt::Expr(Expr { kind: ExprKind::Var(s), .. })) => Some(s.name().to_string()),
            _ => None,
        };
        // `total:Float = 0.0`, read as the call `total(:Float)`.
        let glued = match stmt {
            Some(Stmt::Expr(Expr { kind: ExprKind::Call(f, args), .. })) => match (&f.kind, args.as_slice()) {
                (ExprKind::Var(name), [Expr { kind: ExprKind::Symbol(ty), span, .. }]) if span.start == f.span.end => Some((*name, *ty)),
                _ => None,
            },
            _ => None,
        };
        match (&callee, &tok.tok) {
            (_, Tok::Eq) if glued.is_some() => {
                let (name, ty) = glued.unwrap();
                d = d.help(t!(
                    "to write the type of `{name}`, put a space after `:`: `{name}: {ty} = ...`",
                    "pour écrire le type de `{name}`, mettez une espace après `:` : `{name}: {ty} = ...`"
                ));
            }
            _ if stmt.is_some_and(|s| self.meant_help(&mut d, s)) => {}
            // `x = a et b`, `x = non a`: the word is here, or just before.
            (None, _) if self.logic_word().is_some() => {
                let (help, fix) = self.logic_word().unwrap();
                d = d.help(help).fix(fix);
            }
            (None, _) if self.after_command() => d = d.help(commas_help()),
            (Some(name), t) if starts_expression(t) => {
                d = d.help(mistakes::call_help(&format!("{name}(...)")));
            }
            (_, Tok::LBrace) | (_, Tok::Colon) | (_, Tok::PlusEq) | (_, Tok::MinusEq) | (_, Tok::StarEq) | (_, Tok::SlashEq) => {
                d = self.hint_for(d, &tok.tok);
            }
            (_, Tok::Do) => {
                d = d.help(t!(
                    "to go through a list, write `for name in names do print(name) end`; to give a function, `fn(x) = ...`",
                    "pour parcourir une liste, écrivez `for nom in noms do print(nom) end` ; pour donner une fonction, `fn(x) = ...`"
                ));
            }
            (_, Tok::Else) => {
                d = d.help(t!(
                    "`else` must follow `if condition then value`; on several lines, an `if` is closed by `end`, after its `else`",
                    "`else` doit suivre `if condition then valeur` ; sur plusieurs lignes, un `if` est fermé par `end`, après son `else`"
                ));
            }
            _ => {
                d = self.hint_for(d, &tok.tok);
                if d.helps.is_empty() {
                    let start = stmt.map_or(self.pos, |s| self.start_of(s));
                    mistakes::end_help(&self.toks, start, self.pos, |s| self.values.contains(&s), &mut d);
                }
            }
        }
        Err(d.boxed())
    }

    /// The first token of a statement just read.
    fn start_of(&self, stmt: &Stmt) -> usize {
        let span = match stmt {
            Stmt::Let(p, _) => p.span,
            Stmt::Expr(e) => e.span,
            Stmt::Fn(def) => def.clauses.last().map_or(def.span, |c| c.span),
        };
        self.toks.partition_point(|t| t.span.start < span.start).min(self.pos)
    }

    /// `si (x > 2) alors`, `String greet(String name)`: a statement that starts
    /// with a word of another language, and does not end where it should.
    fn foreign_end_of(&self, stmt: Option<&Stmt>) -> Option<Box<Diagnostic>> {
        let start = self.start_of(stmt.filter(|s| matches!(s, Stmt::Expr(_)))?);
        mistakes::foreign_statement(&self.toks, start, |s| self.values.contains(&s))
    }

    /// The statement does not end where it should: adds to `d` the help that
    /// fits what is written there, if any (see [`mistakes`]).
    fn meant_help(&self, d: &mut Diagnostic, stmt: &Stmt) -> bool {
        let (toks, i, start) = (&self.toks, self.pos, self.start_of(stmt));
        let help = match &toks[i].tok {
            Tok::Eq | Tok::PlusEq | Tok::MinusEq | Tok::StarEq | Tok::SlashEq => match stmt {
                Stmt::Fn(def) if toks[i].tok != Tok::Eq => self.change_help(def),
                _ => mistakes::spaced_name(toks, start, i)
                    .map(|(help, fix)| {
                        d.fixes.extend(fix);
                        help
                    })
                    .or_else(|| mistakes::given_twice(toks, start, i, d)),
            },
            Tok::Comma => mistakes::comma_help(toks, start, i),
            Tok::Str(_) => mistakes::triple_quotes(toks, start, i),
            // `String name = "Ada"`.
            Tok::Ident(_) if start + 1 == i && matches!(toks[i + 1].tok, Tok::Eq) => {
                mistakes::spaced_name(toks, start, i + 1).map(|(help, fix)| {
                    d.fixes.extend(fix);
                    help
                })
            }
            Tok::Ident(_) | Tok::Not => mistakes::test_help(toks, i),
            Tok::If => {
                let value = match stmt {
                    Stmt::Let(_, e) => e,
                    Stmt::Expr(Expr { kind: ExprKind::Return(e), .. }) => e,
                    Stmt::Expr(e) => e,
                    Stmt::Fn(def) => &def.clauses.last().expect("a clause").body,
                };
                let at = toks.partition_point(|t| t.span.start < value.span.start);
                let at = Some(at).filter(|&at| at > start || !matches!(stmt, Stmt::Let(..)));
                Some(mistakes::if_after(toks, start, at, i, !matches!(stmt, Stmt::Fn(_))))
            }
            _ => None,
        };
        let found = help.is_some();
        d.helps.extend(help);
        found
    }

    /// `fn add(n) = total += n`: the change of a name at the end of a function
    /// written on one line.
    fn change_help(&self, def: &FnDef) -> Option<String> {
        let clause = def.clauses.last()?;
        let ExprKind::Var(total) = clause.body.kind else { return None };
        let params: Option<Vec<Sym>> = clause.params.iter().map(|p| if let PatKind::Bind(s) = p.kind { Some(s) } else { None }).collect();
        let op = lexer::symbol_text(self.raw()).trim_end_matches('=');
        mistakes::change_help(&def.name?.name(), &params?, &total.name(), op, &self.toks, self.pos)
    }

    /// `async fn name(...)`: `async` is a word like any other, except right
    /// before `fn` and a function name (so a program using `async` as a name
    /// keeps working).
    fn at_async_fn(&self) -> bool {
        async_fn_at(&self.toks, self.pos)
    }

    /// `async fn name(params) = body`, at the top level of a file.
    fn async_fn_def(&mut self) -> Fallible<Stmt> {
        let start = self.advance().span;
        let mut def = self.fn_def(true)?;
        if let Some(p) = crate::ast::promises(&def.clauses[0].body).next() {
            return Err(Diagnostic::error(
                "E001",
                t!("an `async` function makes no promise yet", "une fonction `async` ne fait pas encore de promesse"),
            )
            .at(p.written().span)
            .help(t!(
                "put the promise in an ordinary function, and call it from this one",
                "mettez la promesse dans une fonction ordinaire, et appelez-la depuis celle-ci"
            ))
            .boxed());
        }
        def.is_async = true;
        def.span = start.to(def.span);
        Ok(Stmt::Fn(Rc::new(def)))
    }

    fn stmt(&mut self) -> Fallible<Stmt> {
        let tok = self.peek_token();
        if self.at_async_fn() {
            return Err(nested_async(tok.span));
        }
        match tok.tok {
            Tok::Fn if matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Ident(_))) => {
                return Ok(Stmt::Fn(Rc::new(self.fn_def(true)?)));
            }
            Tok::Type | Tok::Test | Tok::Use => {
                let word = lexer::keyword_text(&tok.tok).unwrap_or("");
                return Err(Diagnostic::error(
                    "E001",
                    t!(
                        "`{word}` can only be used at the top level of a file",
                        "`{word}` ne peut être utilisé qu'au premier niveau d'un fichier"
                    ),
                )
                .at(tok.span)
                .help(t!("move it outside of the function or block", "déplacez-le en dehors de la fonction ou du bloc"))
                .boxed());
            }
            Tok::Reserved(s) => return Err(self.reserved_error(s, tok.span)),
            _ => {}
        }
        // `total: Float = 0.0`: a name, its type, then its value.
        if let (Tok::Ident(s), Some(Tok::Colon)) = (&tok.tok, self.toks.get(self.pos + 1).map(|t| &t.tok)) {
            let kind = if &*s.name() == "_" { PatKind::Wildcard } else { PatKind::Bind(*s) };
            let (name, colon) = (*s, self.toks[self.pos + 1].span);
            let set_word = !eq_on_line(&self.toks, self.pos + 2);
            // Only a mistake on the line of the `:` comes from it: `v: Int({a: Int,`
            // left open until the end stays open after `v =`.
            let line_end =
                self.toks.iter().skip(self.pos + 2).find(|t| matches!(t.tok, Tok::Newline | Tok::Eof)).map_or(u32::MAX, |t| t.span.start);
            self.advance();
            let pat = self.typed(Pattern::new(kind, tok.span)).map_err(|d| {
                if set_word && d.span.is_some_and(|s| s.start < line_end) {
                    set_word_help(d, name, colon)
                } else {
                    d
                }
            })?;
            return self.typed_value(pat);
        }
        if let Some(e) = self.jump()? {
            return Ok(Stmt::Expr(e));
        }
        if let Some(first) = command_at(&self.toks, self.pos, &self.preds, &self.values) {
            return Ok(Stmt::Expr(self.command(first)?));
        }
        if self.pattern_before_eq() {
            // Read as a pattern, so that a definition accepts what `match` accepts.
            let pat = self.pattern().map_err(|mut d| {
                if !d.helps.is_empty() {
                    return d;
                }
                d.helps.push(t!(
                    "before `=` comes a name or a pattern, like `[first ..rest]`, `{{name ..}}` or `Some(x)`",
                    "avant `=` vient un nom ou un motif, comme `[premier ..reste]`, `{{nom ..}}` ou `Some(x)`"
                ));
                d
            })?;
            if matches!(self.raw(), Tok::Colon) {
                let pat = self.typed(pat)?;
                return self.typed_value(pat);
            }
            if !matches!(self.raw(), Tok::Eq) {
                return Err(self.unexpected(t!("`=`", "`=`")));
            }
            self.advance();
            self.skip_newlines();
            let value = self.expr()?;
            return Ok(Stmt::Let(pat, value));
        }
        let far = self.value_elsewhere();
        self.action = Some(self.pos);
        let mut e = self.expr().map_err(|d| far_help(d, far))?;
        mark_value_elsewhere(&mut e, far);
        self.assignment(e)
    }

    /// What follows an expression that starts a statement: `= value` makes
    /// it the name (or the pattern) that receives the value, `+= value`
    /// changes the name; after a part of a name (`p.x`, `xs[0]`), both change
    /// the name; anything else leaves the expression as it is.
    fn assignment(&mut self, e: Expr) -> Fallible<Stmt> {
        let op = match self.raw() {
            Tok::Eq => None,
            // `total += x` is `total = total + x`.
            Tok::PlusEq => Some(BinOp::Add),
            Tok::MinusEq => Some(BinOp::Sub),
            Tok::StarEq => Some(BinOp::Mul),
            Tok::SlashEq => Some(BinOp::Div),
            _ => return Ok(Stmt::Expr(e)),
        };
        let sign = self.advance().span;
        if matches!(e.kind, ExprKind::Field(..) | ExprKind::Index(..)) {
            return self.change(e, op, sign);
        }
        let Some(op) = op else {
            let pat = self.expr_to_pattern(e, sign)?;
            self.skip_newlines();
            let value = self.expr()?;
            return Ok(Stmt::Let(pat, value));
        };
        let ExprKind::Var(name) = e.kind else {
            let sign = op.symbol();
            let mut d = Diagnostic::error(
                "E001",
                t!("`{sign}=` changes a name, and this is not a name", "`{sign}=` change un nom, et ceci n'est pas un nom"),
            )
            .at(e.span)
            .label(t!("not a name", "pas un nom"));
            if !matches!(e.kind, ExprKind::Call(..) | ExprKind::Method(..)) {
                d = d.help(change_help());
            } else {
                d = d.help(name_first_help(&e, "", sign));
            }
            return Err(d.boxed());
        };
        let target = e.span;
        self.skip_newlines();
        let value = self.expr()?;
        let span = target.to(value.span);
        let old = Expr::new(ExprKind::Var(name), target);
        let new = Expr::new(ExprKind::Binary(op, Box::new(old), Box::new(value), sign), span);
        let pat = self.expr_to_pattern(Expr::new(ExprKind::Var(name), target), sign)?;
        Ok(Stmt::Let(pat, new))
    }

    /// `p.x = 3`, `grid[y][x] += 1`, once the sign is read (at `sign`): the
    /// name `p`, `grid` gets its value with another one for this part.
    fn change(&mut self, target: Expr, op: Option<BinOp>, sign: Span) -> Fallible<Stmt> {
        let place = target.span;
        let mut path = Vec::new();
        let mut from = target;
        loop {
            let at = from.span;
            from = match from.kind {
                ExprKind::Field(x, name, span) => {
                    path.push(Step::Field(name, span));
                    *x
                }
                ExprKind::Index(x, i) => {
                    path.push(Step::Index(*i, at));
                    *x
                }
                kind => {
                    from = Expr::new(kind, at);
                    break;
                }
            };
        }
        path.reverse();
        let shown = op.map_or("", BinOp::symbol);
        match (&from.kind, &path[0]) {
            // `geometry.unit = 5`.
            (ExprKind::Var(s), Step::Field(name, span)) if self.uses.contains(s) => {
                let new = written_after(sign).unwrap_or_else(|| "value".into());
                let new = match (op, path.len()) {
                    (None, 1) => new,
                    (Some(_), 1) => format!("{s}.{name} {shown} {}", in_parentheses(new, shown)),
                    // `geometry.sizes.small = 5`: a copy, then its part.
                    _ => match written(Span { start: span.end, ..place }) {
                        Some(part) => format!("{s}.{name}\n  {name}{part} {shown}= {new}"),
                        None => format!("{s}.{name}"),
                    },
                };
                return Err(Diagnostic::error("E001", t!("cannot give a value to this", "impossible de donner une valeur à ceci"))
                    .at(place)
                    .label(t!("a name of another file", "un nom d'un autre fichier"))
                    .help(other_file_help(name, &new))
                    .boxed());
            }
            (ExprKind::Var(s), _) if &*s.name() != "_" && !s.name().ends_with('?') => {}
            _ => {
                let part = Span { start: from.span.end, ..place };
                return Err(Diagnostic::error(
                    "E001",
                    t!("only a part of a name can get a new value", "seule une partie d'un nom peut recevoir une nouvelle valeur"),
                )
                .at(from.span)
                .label(t!("this is not a name", "ceci n'est pas un nom"))
                .help(name_first_help(&from, &written(part).unwrap_or_else(|| ".x".into()), shown))
                .boxed());
            }
        }
        let ExprKind::Var(name) = from.kind else { unreachable!("a name") };
        self.skip_newlines();
        let value = self.expr()?;
        let pat = Pattern::new(PatKind::Bind(name), from.span);
        let change = Change { from, path, op: op.map(|op| (op, sign)), value };
        let span = place.to(change.value.span);
        Ok(Stmt::Let(pat, self.limit(Expr::new(ExprKind::Change(Box::new(change)), span), span)?))
    }

    /// `= value` after a name or a pattern and its type: `total: Float = 0.0`.
    fn typed_value(&mut self, pat: Pattern) -> Fallible<Stmt> {
        if !matches!(self.raw(), Tok::Eq) {
            let mut d = self.unexpected(t!("`=` and a value", "`=` et une valeur"));
            d.helps.push(t!(
                "a name with a written type is given its value right away: `total: Float = 0.0`",
                "un nom avec un type écrit reçoit sa valeur tout de suite : `total: Float = 0.0`"
            ));
            return Err(d);
        }
        self.advance();
        self.skip_newlines();
        let value = self.expr()?;
        Ok(Stmt::Let(pat, value))
    }

    /// A call without parentheses (see [`command_at`]): `print x, y`, then
    /// a `do` block that is given to it, as its last argument.
    fn command(&mut self, first: usize) -> Fallible<Expr> {
        if let Some(kind) = promise_at(&self.toks, self.pos, &self.preds, &self.values, None) {
            return Err(self.promise_misplaced(kind, false));
        }
        if let Some(d) = mistakes::foreign_statement(&self.toks, self.pos, |s| self.values.contains(&s)) {
            return Err(d);
        }
        // `x in xs`, `x is None`, where `x` has a value: not a call of `x`.
        if matches!(&self.toks[self.pos].tok, Tok::Ident(s) if self.values.contains(s)) {
            if let Some(help) = mistakes::test_help(&self.toks, first) {
                let tok = &self.toks[first];
                let found = describe(&tok.tok);
                return Err(Diagnostic::error("E001", t!("unexpected here: {found}", "inattendu ici : {found}"))
                    .at(tok.span)
                    .help(help)
                    .boxed());
            }
        }
        self.deeper(|p| {
            let callee = p.primary()?;
            debug_assert_eq!(p.pos, first);
            let start = callee.span;
            let no_do = std::mem::replace(&mut p.no_do, true);
            let args = p.command_args();
            p.no_do = no_do;
            let args = args?;
            let span = start.to(p.last);
            // `await task` keeps its word without parentheses, as a keyword would.
            let awaits = matches!(&callee.kind, ExprKind::Var(s) if &*s.name() == "await");
            if let (Some(a), Some(b), false) = (args.first(), args.last(), awaits) {
                crate::removed::note(command_removed(&callee, a.span, b.span));
            }
            let mut e = p.limit(Expr::new(ExprKind::Call(Box::new(callee), args), span), span)?;
            if matches!(p.raw(), Tok::Do) {
                let block = p.block_arg()?;
                crate::removed::note(block_removed(&e, &block, true));
                e = with_block(e, block);
            }
            p.commands.insert(e.span);
            p.command_ends.insert(e.span.end);
            Ok(e)
        })
    }

    /// Did a call without parentheses just end, before the start of a value
    /// (a forgotten comma: `print a b`)?
    fn after_command(&self) -> bool {
        starts_expression(self.raw()) && self.commands.iter().any(|s| s.end == self.last.end)
    }

    /// A result: a branch of `if` or `unless`, the body of a case of `match`,
    /// or what follows the `=` of a function or a test (`fn greet(n) = puts
    /// n`, `fn(x) = puts x`). As at the start of a statement, a call without
    /// parentheses may be written there (see [`command_at`]): `if ok then
    /// puts "yes" else puts "no"`. Its arguments end where an expression
    /// would: at `else`, `end`, `}`, `)`, a new line...
    fn result(&mut self) -> Fallible<Expr> {
        self.skip_soft();
        if self.at_async_fn() {
            return Err(nested_async(self.toks[self.pos].span));
        }
        if let Some(e) = self.jump()? {
            return Ok(e);
        }
        if let Some(first) = command_at(&self.toks, self.pos, &self.preds, &self.values) {
            return self.command(first);
        }
        let far = self.value_elsewhere();
        self.action = Some(self.pos);
        let mut e = self.expr().map_err(|d| far_help(d, far))?;
        mark_value_elsewhere(&mut e, far);
        // `else name`: a value written after it without a comma would make
        // it a call without parentheses (`else name x`).
        if matches!(e.kind, ExprKind::Var(_)) {
            self.command_ends.insert(e.span.end);
        }
        Ok(e)
    }

    /// `show [1 2]` or `show -1` where a call without parentheses may start,
    /// read as an index or a subtraction only because the code gives the name
    /// `show` a value somewhere (see [`command_at`]): where the name starts,
    /// and that place.
    fn value_elsewhere(&self) -> Option<(Sym, u32, Span)> {
        command_at(&self.toks, self.pos, &self.preds, &HashSet::new())?;
        let Tok::Ident(s) = &self.toks[self.pos].tok else { return None };
        let name = predicate_at(&self.toks, self.pos, &self.preds).unwrap_or(*s);
        self.value_spans.get(&name).map(|at| (name, self.toks[self.pos].span.start, *at))
    }

    /// After the arguments of a call without parentheses, on the same line,
    /// the start of one more (a `do` block is given to the call).
    fn command_goes_on(&self) -> bool {
        starts_element(self.raw()) && !matches!(self.raw(), Tok::Do)
    }

    /// `a b c`: the arguments of a call without parentheses, up to the end
    /// of the line, a sequence like the elements of a list (see
    /// [`comma_list`](Self::comma_list)): `print x -1` gives two arguments.
    /// Commas may separate them (`print a, b`), and a new line may follow one.
    fn command_args(&mut self) -> Fallible<Vec<Expr>> {
        let start = self.toks[self.pos].span.start;
        let jux = std::mem::replace(&mut self.jux, true);
        let r = (|| {
            let mut seps = Vec::new();
            let mut args = vec![self.expr()?];
            loop {
                let absorbs = self.command_ends.contains(&self.last.end);
                if matches!(self.raw(), Tok::Comma) {
                    let comma = self.advance();
                    self.skip_newlines();
                    seps.push(Sep { comma: Some(comma.span.start), joins: joins(self.raw()), absorbs, trailing: false });
                    args.push(self.expr()?);
                } else if self.command_goes_on() {
                    self.layout.implied.push(self.last.end);
                    seps.push(Sep { comma: None, joins: joins(self.raw()), absorbs, trailing: false });
                    args.push(self.expr()?);
                } else {
                    self.push_bracket(start, true, seps);
                    return Ok(args);
                }
            }
        })();
        self.jux = jux;
        r
    }

    /// Does a definition with a bracketed pattern start here: `[first ..] = list`,
    /// `{name ..} = person`, `Some(x) = value`?
    fn pattern_before_eq(&self) -> bool {
        let mut i = self.pos;
        if matches!(self.toks[i].tok, Tok::Ctor(_)) {
            i += 1;
        }
        if !matches!(self.toks[i].tok, Tok::LParen | Tok::LBracket | Tok::LBrace) {
            return false;
        }
        let mut depth = 0usize;
        loop {
            match self.toks[i].tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                Tok::Eof => return false,
                _ => {}
            }
            i += 1;
        }
        // `[a b]: List(Int) = xs`: with its type.
        matches!(self.toks[i + 1].tok, Tok::Eq | Tok::Colon)
    }

    /// `{name, ..others}`: the other fields cannot be given a name.
    fn named_record_rest(&self, span: Span) -> Box<Diagnostic> {
        Diagnostic::error(
            "E001",
            t!("a record pattern cannot give a name to the other fields", "un motif d'enregistrement ne peut pas nommer les autres champs"),
        )
        .at(span)
        .help(t!(
            "write `{{name ..}}` to ignore the other fields; for a record without some fields, use `remove(record \"name\")`",
            "écrivez `{{nom ..}}` pour ignorer les autres champs ; pour un enregistrement sans certains champs, utilisez `remove(enregistrement \"nom\")`"
        ))
        .boxed()
    }

    fn expr_to_pattern(&self, e: Expr, eq: Span) -> Fallible<Pattern> {
        let span = e.span;
        let kind = match e.kind {
            ExprKind::Var(s) if &*s.name() == "_" => PatKind::Wildcard,
            // `ok? = 1`: the `?` is read as the operator, unless a function `ok?` exists.
            ExprKind::Try(x) if matches!(x.kind, ExprKind::Var(_)) && x.span.end + 1 == span.end => {
                let ExprKind::Var(s) = x.kind else { unreachable!() };
                let s = format!("{s}?");
                return Err(Diagnostic::error(
                    "E001",
                    t!("only a function can have a name that ends with `?`", "seule une fonction peut avoir un nom qui finit par `?`"),
                )
                .at(span)
                .help(t!(
                    "define it with `fn`: `fn {s}(x) = ...`; for a value, use a name without `?`",
                    "définissez-la avec `fn` : `fn {s}(x) = ...` ; pour une valeur, utilisez un nom sans `?`"
                ))
                .boxed());
            }
            ExprKind::Var(s) if s.name().ends_with('?') => {
                return Err(Diagnostic::error(
                    "E001",
                    t!("only a function can have a name that ends with `?`", "seule une fonction peut avoir un nom qui finit par `?`"),
                )
                .at(span)
                .help(t!(
                    "define it with `fn`: `fn {s}(x) = ...`; for a value, use a name without `?`",
                    "définissez-la avec `fn` : `fn {s}(x) = ...` ; pour une valeur, utilisez un nom sans `?`"
                ))
                .boxed());
            }
            ExprKind::Var(s) => PatKind::Bind(s),
            ExprKind::Symbol(s) => PatKind::Symbol(s),
            ExprKind::Ctor(s) => PatKind::Ctor(s, Vec::new()),
            ExprKind::Call(callee, args) if matches!(callee.kind, ExprKind::Ctor(_)) => {
                let ExprKind::Ctor(s) = callee.kind else { unreachable!() };
                let pats = args.into_iter().map(|a| self.expr_to_pattern(a, eq)).collect::<Fallible<Vec<_>>>()?;
                PatKind::Ctor(s, pats)
            }
            ExprKind::List(items) => {
                let mut pats = Vec::new();
                let mut rest = None;
                let n = items.len();
                for (i, item) in items.into_iter().enumerate() {
                    match item {
                        ListItem::One(x) => pats.push(self.expr_to_pattern(x, eq)?),
                        ListItem::Spread(x) => {
                            let ok = i + 1 == n;
                            match x.kind {
                                ExprKind::Var(s) if ok => {
                                    rest = Some(if &*s.name() == "_" { None } else { Some((s, x.span)) });
                                }
                                _ => {
                                    return Err(Diagnostic::error(
                                        "E001",
                                        t!("invalid `..` in this pattern", "`..` invalide dans ce motif"),
                                    )
                                    .at(x.span)
                                    .help(t!(
                                        "`..name` must be last: `[first ..rest]`",
                                        "`..nom` doit être en dernier : `[premier ..reste]`"
                                    ))
                                    .boxed())
                                }
                            }
                        }
                    }
                }
                PatKind::List(pats, rest)
            }
            ExprKind::Record(items) => {
                let mut fields = Vec::new();
                for item in items {
                    match item {
                        RecordItem::Field(k, _, v) => fields.push((k, self.expr_to_pattern(v, eq)?)),
                        RecordItem::Spread(x) => return Err(self.named_record_rest(x.span)),
                    }
                }
                PatKind::Record(fields)
            }
            ExprKind::Range(lo, hi) if expr_num(&lo).is_some() && expr_num(&hi).is_some() => {
                PatKind::Range(expr_num(&lo).unwrap(), expr_num(&hi).unwrap())
            }
            ExprKind::Binary(BinOp::Add, l, r, _) if matches!(l.kind, ExprKind::Text(_)) && matches!(r.kind, ExprKind::Var(_)) => {
                let ExprKind::Text(start) = l.kind else { unreachable!() };
                PatKind::Prefix(start, Box::new(self.expr_to_pattern(*r, eq)?))
            }
            ExprKind::Int(n) => PatKind::Int(n),
            ExprKind::Big(n) => PatKind::Big(n),
            ExprKind::Float(f) => PatKind::Float(f),
            ExprKind::Text(t) => PatKind::Text(t),
            ExprKind::Bool(b) => PatKind::Bool(b),
            ExprKind::Unit => PatKind::Unit,
            other => {
                let mut d = Diagnostic::error("E001", t!("cannot give a value to this", "impossible de donner une valeur à ceci"))
                    .at(span)
                    .label(t!("this is not a name", "ceci n'est pas un nom"))
                    .secondary(eq, t!("`=` gives a name to a value", "`=` donne un nom à une valeur"));
                d = match other {
                    ExprKind::Call(callee, _) if matches!(callee.kind, ExprKind::Var(_)) => {
                        d.help(t!("to define a function, write `fn name(x) = ...`", "pour définir une fonction, écrivez `fn nom(x) = ...`"))
                    }
                    ExprKind::Field(..) | ExprKind::Index(..) => d.help(t!(
                        "a part of a name gets a value alone, on its own line: `p.x = 3`",
                        "une partie d'un nom reçoit une valeur seule, sur sa ligne : `p.x = 3`"
                    )),
                    // `ma-note = 12`.
                    ExprKind::Binary(BinOp::Sub, ..) if mistakes::hyphen_name(&self.toks, span, eq).is_some() => {
                        d.help(mistakes::hyphen_name(&self.toks, span, eq).unwrap_or_default())
                    }
                    _ => d.help(t!("to compare two values, use `==`", "pour comparer deux valeurs, utilisez `==`")),
                };
                return Err(d.boxed());
            }
        };
        Ok(Pattern::new(kind, span))
    }

    fn block(&mut self, opener: Span, what: &str) -> Fallible<Vec<Stmt>> {
        self.deeper(|p| p.block_inner(opener, what))
    }

    fn block_inner(&mut self, opener: Span, what: &str) -> Fallible<Vec<Stmt>> {
        self.nested(true, |p| {
            let mut stmts = Vec::new();
            loop {
                p.skip_newlines();
                match p.raw() {
                    Tok::End => {
                        p.advance();
                        return Ok(stmts);
                    }
                    Tok::Eof => {
                        let span = p.toks[p.pos].span;
                        return Err(missing_end(span, opener, what));
                    }
                    _ => {}
                }
                let s = match p.promise(what, stmts.iter().all(|s| matches!(s, Stmt::Expr(Expr { kind: ExprKind::Promise(_), .. }))))? {
                    Some(promise) => Stmt::Expr(promise),
                    None => p.stmt()?,
                };
                p.stmt_end(Some(&s))?;
                push_stmt(&mut stmts, s)?;
            }
        })
    }

    /// A promise on its line, in the body of `what` (`fn`, `for`...):
    /// `first`, before every other line.
    fn promise(&mut self, what: &str, first: bool) -> Fallible<Option<Expr>> {
        let at = first.then_some(what);
        let Some(kind) = promise_at(&self.toks, self.pos, &self.preds, &self.values, at) else { return Ok(None) };
        let place = promise_goes_in(kind, what);
        if !place || !first {
            return Err(self.promise_misplaced(kind, place));
        }
        let word = self.advance().span;
        let start = self.peek_token().span;
        let cond = self.expr()?;
        let at = start.to(self.last);
        let cond = if kind == PromiseKind::Ensures {
            let result = Pattern::new(PatKind::Bind(Sym::new("result")), word);
            condition_of(vec![result], cond, at)
        } else {
            cond
        };
        Ok(Some(Expr::new(ExprKind::Promise(Box::new(Promise { kind, cond, at })), word.to(at))))
    }

    /// A promise written where none can be. `place`: after another line of
    /// the function or the loop it speaks of.
    fn promise_misplaced(&self, kind: PromiseKind, place: bool) -> Box<Diagnostic> {
        let word = kind.word();
        let d = Diagnostic::error(
            "E001",
            match kind {
                PromiseKind::Invariant => t!("`{word}` goes at the top of a loop", "`{word}` s'écrit en haut d'une boucle"),
                _ => t!("`{word}` goes at the top of a function", "`{word}` s'écrit en haut d'une fonction"),
            },
        )
        .at(self.toks[self.pos].span);
        if place {
            return d.help(t!("move this line up, before the others", "remontez cette ligne, avant les autres")).boxed();
        }
        d.help(match kind {
            PromiseKind::Requires => t!(
                "write it on the line after the name of the function:\n  fn half(n)\n    requires n % 2 == 0\n    n // 2\n  end",
                "écrivez-la sur la ligne qui suit le nom de la fonction :\n  fn moitie(n)\n    requires n % 2 == 0\n    n // 2\n  end"
            ),
            PromiseKind::Ensures => t!(
                "write it on the line after the name of the function:\n  fn double(n)\n    ensures result == n + n\n    n * 2\n  end",
                "écrivez-la sur la ligne qui suit le nom de la fonction :\n  fn double(n)\n    ensures result == n + n\n    n * 2\n  end"
            ),
            PromiseKind::Invariant => t!(
                "write it on the line after `do`:\n  for x in xs do\n    invariant total >= 0\n    total += x * x\n  end",
                "écrivez-la sur la ligne qui suit `do` :\n  for x in xs do\n    invariant total >= 0\n    total += x * x\n  end"
            ),
        })
        .boxed()
    }

    // ----- definitions -------------------------------------------------

    fn fn_def(&mut self, named: bool) -> Fallible<FnDef> {
        self.skip_soft();
        let doc = self.docs.get(&self.pos).map(|d| Rc::from(d.as_str()));
        let fn_tok = self.advance();
        let (name, name_span) = if named {
            let t = self.advance();
            match t.tok {
                // `fn adult?(person)`: a name may end with `?`.
                Tok::Ident(s) if self.raw() == &Tok::Question && self.toks[self.pos].span.start == t.span.end => {
                    let q = self.advance();
                    (Some(Sym::new(&format!("{s}?"))), t.span.to(q.span))
                }
                Tok::Ident(s) => (Some(s), t.span),
                _ => return Err(self.unexpected_token(&t, t!("a function name", "un nom de fonction"))),
            }
        } else {
            (None, fn_tok.span)
        };
        if !matches!(self.peek(), Tok::LParen) {
            let mut d = self.unexpected(t!("`(` and the parameters", "`(` et les paramètres"));
            // `fn greet = ...`: the `=` is right, only the parentheses are missing.
            if matches!(self.peek(), Tok::Eq) {
                d.helps.clear();
            }
            d.helps.push(t!(
                "even without parameters, write the parentheses: `fn greet() = print(\"hi\")`",
                "même sans paramètres, écrivez les parenthèses : `fn saluer() = print(\"salut\")`"
            ));
            return Err(d);
        }
        self.advance();
        let mut defaults = Vec::new();
        let params = self.comma_list(&Tok::RParen, |p| {
            let pat = p.pattern()?;
            let pat = p.typed(pat)?;
            p.default_value(&pat, &mut defaults)?;
            Ok(pat)
        })?;
        let ret = self.result_type(named)?;
        let guard = if named && matches!(self.raw(), Tok::If) {
            self.advance();
            Some(self.expr()?)
        } else {
            None
        };
        let head = fn_tok.span.to(self.last);
        let body = match self.raw() {
            Tok::Eq => {
                self.advance();
                self.skip_newlines();
                self.result()?
            }
            Tok::Newline => {
                let stmts = self.block(fn_tok.span, "fn")?;
                Expr::new(ExprKind::Block(stmts), head.to(self.last))
            }
            _ => {
                let tok = self.toks[self.pos].clone();
                let mut d = if matches!(tok.tok, Tok::Arrow | Tok::FatArrow) {
                    let arrow = lexer::symbol_text(&tok.tok);
                    Diagnostic::error("E001", t!("functions use `=`, not `{arrow}`", "les fonctions utilisent `=`, pas `{arrow}`"))
                        .at(tok.span)
                        .help(t!("write `fn(x) = x * 2`", "écrivez `fn(x) = x * 2`"))
                        .boxed()
                } else {
                    self.unexpected_token(&tok, t!("`=` or a new line", "`=` ou une nouvelle ligne"))
                };
                d.helps.push(t!(
                    "a function is written `fn name(x) = expression`,\nor with its body on the following lines, finished by `end`",
                    "une fonction s'écrit `fn nom(x) = expression`,\nou avec son corps sur les lignes suivantes, terminé par `end`"
                ));
                return Err(d);
            }
        };
        let arity = params.len();
        if let Some(p) = crate::ast::promises(&body).find(|p| p.kind == PromiseKind::Ensures) {
            let result = Sym::new("result");
            let names = |p: &Pattern| {
                let mut b = Vec::new();
                p.bindings(&mut b);
                b.iter().any(|(s, _)| *s == result)
            };
            if let Some(other) = params.iter().find(|p| names(p)) {
                return Err(Diagnostic::error(
                    "E001",
                    t!(
                        "in `ensures`, `result` is the result of the function: a parameter cannot have this name",
                        "dans `ensures`, `result` est le résultat de la fonction : un paramètre ne peut pas porter ce nom"
                    ),
                )
                .at(other.span)
                .secondary(p.written().span, t!("which `result` is it?", "de quel `result` s'agit-il ?"))
                .help(t!("give the parameter another name", "donnez un autre nom au paramètre"))
                .boxed());
            }
        }
        Ok(FnDef {
            name,
            clauses: vec![Rc::new(Clause { params, defaults, guard, body, span: head, ret })],
            arity,
            doc,
            span: name_span,
            is_async: false,
        })
    }

    /// `= value` after a parameter: its default value, read as an element of
    /// a list (`fn f(a = 1 b = -2)`).
    fn default_value(&mut self, pat: &Pattern, defaults: &mut Vec<Expr>) -> Fallible<()> {
        if !matches!(self.peek(), Tok::Eq) {
            let Some(before) = defaults.last() else { return Ok(()) };
            let d = Diagnostic::error(
                "E001",
                t!(
                    "a parameter without a default value cannot follow one that has a default value",
                    "un paramètre sans valeur par défaut ne peut pas suivre un paramètre qui en a une"
                ),
            )
            .at(pat.span)
            .label(t!("every call must give this one", "chaque appel doit donner celui-ci"))
            .secondary(before.span, t!("a default value", "une valeur par défaut"));
            return Err(d
                .help(t!(
                    "write the parameters that every call gives first: `fn greet(name greeting = \"Hello\") = ...`",
                    "écrivez d'abord les paramètres que chaque appel donne : `fn saluer(nom salut = \"Bonjour\") = ...`"
                ))
                .boxed());
        }
        let eq = self.advance();
        if !matches!(pat.kind, PatKind::Bind(_)) {
            return Err(Diagnostic::error("E001", t!("only a name can have a default value", "seul un nom peut avoir une valeur par défaut"))
                .at(pat.span)
                .secondary(eq.span, t!("a default value", "une valeur par défaut"))
                .help(t!(
                    "give the parameter a name, then take it apart in the function:\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end",
                    "donnez un nom au paramètre, puis décomposez-le dans la fonction :\n  fn premier(xs = [1 2])\n    [x ..] = xs\n    x\n  end"
                ))
                .boxed());
        }
        let jux = std::mem::replace(&mut self.jux, true);
        let value = self.expr();
        self.jux = jux;
        defaults.push(value?);
        Ok(())
    }

    // ----- written types -----------------------------------------------

    /// A parameter, or a pattern before `=`, and its type when one is
    /// written after `:`: `w: Int`.
    fn typed(&mut self, mut pat: Pattern) -> Fallible<Pattern> {
        match self.peek() {
            Tok::Colon => {
                self.advance();
                pat.ty = Some(Rc::new(self.type_expr()?));
            }
            // `|n :Int|`: the `:` touches the type, which makes a symbol (a
            // symbol in lowercase, `fn best(scores :x)`, is the next pattern,
            // written without a comma).
            Tok::Symbol(s) if s.name().starts_with(char::is_uppercase) => {
                let s = *s;
                let mut d = self.unexpected(t!("`,`", "`,`"));
                d.helps.clear();
                d.helps.push(t!(
                    "to write the type of a parameter, put `:` right after its name, then a space: `x: {s}`",
                    "pour écrire le type d'un paramètre, mettez `:` juste après son nom, puis une espace : `x: {s}`"
                ));
                return Err(d);
            }
            _ => {}
        }
        Ok(pat)
    }

    /// `-> Int` after the parameters of a function: the type of its result,
    /// when `=`, a new line or (for a named function) `if` follows it.
    /// Otherwise nothing is read, and `fn(x) -> x * 2` keeps its message
    /// (functions use `=`).
    fn result_type(&mut self, named: bool) -> Fallible<Option<Rc<TypeExpr>>> {
        if !matches!(self.raw(), Tok::Arrow) {
            return Ok(None);
        }
        let (pos, last) = (self.pos, self.last);
        self.advance();
        match self.type_expr() {
            Ok(t) if matches!(self.raw(), Tok::Eq | Tok::Newline) || (named && matches!(self.raw(), Tok::If)) => {
                return Ok(Some(Rc::new(t)));
            }
            // `fn f(x: Int) -> Int:`: the mistake is what follows the type.
            Ok(t) if named && !matches!(t.kind, TypeKind::Var(_)) && matches!(self.raw(), Tok::Colon | Tok::LBrace) => {
                return Ok(Some(Rc::new(t)));
            }
            // `-> List<Text>`: surely a type.
            Err(d) if named && matches!(self.raw(), Tok::Lt | Tok::Question | Tok::LBracket) => return Err(d),
            _ => {}
        }
        (self.pos, self.last) = (pos, last);
        Ok(None)
    }

    /// A written type: `Int`, `List(Int)`, `[Int]`, `{name: Text}`,
    /// `fn(Int) -> Int`, `Shape`, `geo.Shape`, or a type variable `a`.
    fn type_expr(&mut self) -> Fallible<TypeExpr> {
        self.deeper(|p| p.type_inner())
    }

    fn type_inner(&mut self) -> Fallible<TypeExpr> {
        let tok = self.peek_token();
        let span = tok.span;
        let kind = match tok.tok {
            Tok::Ctor(s) => {
                self.advance();
                self.type_args(s)?
            }
            // `geo.Shape`: a type of the file used as `geo`.
            Tok::Ident(m)
                if matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Dot))
                    && matches!(self.toks.get(self.pos + 2).map(|t| &t.tok), Some(Tok::Ctor(_))) =>
            {
                self.advance();
                self.advance();
                let Tok::Ctor(s) = self.advance().tok else { unreachable!() };
                self.type_args(Sym::new(&format!("{m}.{s}")))?
            }
            Tok::Ident(s) => {
                self.advance();
                TypeKind::Var(s)
            }
            Tok::LBracket => {
                self.advance();
                let inner = self.nested(false, |p| {
                    let t = p.type_expr()?;
                    if !p.eat(&Tok::RBracket) {
                        return Err(p.unexpected(t!("`]`", "`]`")));
                    }
                    Ok(t)
                })?;
                TypeKind::List(Box::new(inner))
            }
            Tok::LBrace => {
                self.advance();
                let fields = self.comma_list(&Tok::RBrace, |p| {
                    let t = p.advance();
                    let Some(key) = field_key(&t.tok) else {
                        let mut d = p.unexpected_token(&t, t!("a field name", "un nom de champ"));
                        d.helps.push(type_help());
                        return Err(d);
                    };
                    if !p.eat(&Tok::Colon) {
                        let mut d = p.unexpected(t!("`:` and the type of the field", "`:` et le type du champ"));
                        d.helps.push(type_help());
                        return Err(d);
                    }
                    Ok((key, p.type_expr()?))
                })?;
                TypeKind::Record(fields)
            }
            Tok::Fn => {
                self.advance();
                if !self.eat(&Tok::LParen) {
                    let mut d = self.unexpected(t!("`(`", "`(`"));
                    d.helps.push(type_help());
                    return Err(d);
                }
                let params = self.comma_list(&Tok::RParen, |p| p.type_expr())?;
                if !self.eat(&Tok::Arrow) {
                    let mut d = self.unexpected(t!("`->` and the type of the result", "`->` et le type du résultat"));
                    d.helps.push(type_help());
                    return Err(d);
                }
                let ret = self.type_expr()?;
                TypeKind::Func(params, Box::new(ret))
            }
            _ => {
                let mut d = self.unexpected(t!("a type", "un type"));
                d.helps.push(type_help());
                return Err(d);
            }
        };
        Ok(TypeExpr { kind, span: span.to(self.last) })
    }

    /// `List(Int)`: the types a type name takes, between parentheses.
    fn type_args(&mut self, name: Sym) -> Fallible<TypeKind> {
        let mut args = Vec::new();
        if matches!(self.raw(), Tok::Lt | Tok::Question | Tok::LBracket) {
            let start = if self.pos > 2 && matches!(self.toks[self.pos - 2].tok, Tok::Dot) { self.pos - 3 } else { self.pos - 1 };
            if let Some(d) = mistakes::type_error(&self.toks, start, self.pos) {
                return Err(d);
            }
        }
        if matches!(self.raw(), Tok::LParen) {
            self.advance();
            args = self.comma_list(&Tok::RParen, |p| p.type_expr())?;
        }
        Ok(TypeKind::Named(name, args))
    }

    fn type_def(&mut self) -> Fallible<Item> {
        self.skip_soft();
        let doc = self.docs.get(&self.pos).map(|d| Rc::from(d.as_str()));
        let kw = self.advance();
        let t = self.advance();
        let name = match t.tok {
            Tok::Ctor(s) => s,
            Tok::Ident(s) => {
                let n = s.name();
                let cap = capitalize(&n);
                return Err(Diagnostic::error(
                    "E001",
                    t!("type names start with an uppercase letter", "les noms de types commencent par une majuscule"),
                )
                .at(t.span)
                .help(t!("write `type {cap} = ...`", "écrivez `type {cap} = ...`"))
                .boxed());
            }
            _ => return Err(self.unexpected_token(&t, t!("a type name", "un nom de type"))),
        };
        // `type Tree(a) = ...`: the type variables it takes. Before them,
        // a `(` here was always a mistake (`=` was expected).
        let mut params = Vec::new();
        if matches!(self.raw(), Tok::LParen) {
            self.advance();
            params = self.comma_list(&Tok::RParen, |p| {
                let t = p.advance();
                match t.tok {
                    Tok::Ident(s) => Ok((s, t.span)),
                    _ => {
                        let mut d = p.unexpected_token(&t, t!("a type variable, like `a`", "une variable de type, comme `a`"));
                        d.helps.push(type_params_help());
                        Err(d)
                    }
                }
            })?;
            if params.is_empty() {
                let close = self.last;
                let mut d = self.unexpected_token(
                    &Token { tok: Tok::RParen, span: close },
                    t!("a type variable, like `a`", "une variable de type, comme `a`"),
                );
                d.helps.push(t!(
                    "a type without parameters is written without parentheses: `type {name} = ...`",
                    "un type sans paramètres s'écrit sans parenthèses : `type {name} = ...`"
                ));
                return Err(d);
            }
        }
        if !self.eat(&Tok::Eq) {
            let mut d = self.unexpected(t!("`=`", "`=`"));
            d.helps
                .push(t!("example: `type Shape = Circle(radius) | Square(side)`", "exemple : `type Forme = Cercle(rayon) | Carre(cote)`"));
            return Err(d);
        }
        self.skip_newlines();
        self.eat(&Tok::Bar);
        let mut variants = Vec::new();
        loop {
            self.skip_newlines();
            let t = self.advance();
            let vname = match t.tok {
                Tok::Ctor(s) => s,
                Tok::Ident(s) => {
                    let cap = capitalize(&s.name());
                    return Err(Diagnostic::error(
                        "E001",
                        t!("variant names start with an uppercase letter", "les noms de variantes commencent par une majuscule"),
                    )
                    .at(t.span)
                    .help(t!("write `{cap}`", "écrivez `{cap}`"))
                    .boxed());
                }
                _ => {
                    let mut d = self.unexpected_token(&t, t!("a variant name, like `Circle`", "un nom de variante, comme `Cercle`"));
                    if t.tok == Tok::LBrace && variants.is_empty() {
                        d.helps = vec![self.record_type_help(name)];
                    }
                    return Err(d);
                }
            };
            let mut fields = Vec::new();
            if matches!(self.raw(), Tok::LParen) {
                self.advance();
                fields = self.comma_list(&Tok::RParen, |p| {
                    let t = p.advance();
                    match t.tok {
                        // `Circle(radius: Float)`: the type of the field may be written.
                        Tok::Ident(s) if matches!(p.peek(), Tok::Colon) => {
                            p.advance();
                            Ok((s, Some(Rc::new(p.type_expr()?))))
                        }
                        Tok::Ident(s) => Ok((s, None)),
                        _ => {
                            let mut d = p.unexpected_token(&t, t!("a field name", "un nom de champ"));
                            d.helps.push(t!(
                                "fields are named in lowercase: `Circle(radius)`",
                                "les champs se nomment en minuscules : `Cercle(rayon)`"
                            ));
                            if matches!(t.tok, Tok::Ctor(_)) {
                                d.helps.push(t!(
                                    "to write the type of a field, write its name first: `Circle(radius: Float)`",
                                    "pour écrire le type d'un champ, écrivez d'abord son nom : `Cercle(rayon: Float)`"
                                ));
                            }
                            Err(d)
                        }
                    }
                })?;
            }
            let (fields, types) = fields.into_iter().unzip();
            variants.push(VariantDef { name: vname, fields, span: t.span.to(self.last), types });
            if matches!(self.past_newlines(), Tok::Bar) {
                self.skip_newlines();
                self.advance();
                continue;
            }
            break;
        }
        let rule = self.type_rule(&variants)?;
        Ok(Item::Type(TypeDef { name, params, variants, rule, doc, span: kw.span.to(t.span) }))
    }

    /// `where value >= 0`, at the end of a type: the condition on the fields
    /// of its only constructor.
    fn type_rule(&mut self, variants: &[VariantDef]) -> Fallible<Option<Rc<FnDef>>> {
        if !matches!(self.raw(), Tok::Ident(s) if &*s.name() == "where") {
            return Ok(None);
        }
        let word = self.advance().span;
        let [v] = variants else {
            let last = variants.last().expect("a constructor");
            return Err(Diagnostic::error(
                "E001",
                t!(
                    "`where` needs a type with only one constructor: this one has {}",
                    "`where` demande un type qui n'a qu'un constructeur : celui-ci en a {}",
                    variants.len()
                ),
            )
            .at(word)
            .help(t!(
                "give this constructor a type of its own: `type Age = Age(value: Int) where value >= 0`",
                "donnez à ce constructeur un type à lui : `type Age = Age(valeur: Int) where valeur >= 0`"
            ))
            .secondary(last.span, t!("a constructor", "un constructeur"))
            .boxed());
        };
        let start = self.peek_token().span;
        let cond = self.expr()?;
        let at = start.to(self.last);
        let fields = v.fields.iter().zip(&v.types).map(|(f, t)| {
            let mut p = Pattern::new(PatKind::Bind(*f), v.span);
            p.ty = t.clone();
            p
        });
        let Expr { kind: ExprKind::Lambda(def), .. } = condition_of(fields.collect(), cond, at) else { unreachable!("a function") };
        Ok(Some(def))
    }

    /// `type Account = {owner: String, balance: Int}`, after its `{`: a type
    /// has constructors, and a record needs no type.
    fn record_type_help(&self, name: Sym) -> String {
        let at = |i: usize| self.toks.get(i).map(|t| &t.tok);
        let named = |i: usize| matches!((at(i), at(i + 1)), (Some(Tok::Ident(_)), Some(Tok::Colon)));
        let mut fields = Vec::new();
        let mut i = self.pos;
        while named(i) {
            let (field, from, mut depth) = (self.toks[i].tok.clone(), i + 2, 0);
            i = from;
            // The type goes up to a comma, the next field or the `}`.
            while let Some(t) = at(i) {
                match t {
                    Tok::Eof => break,
                    Tok::Comma | Tok::Newline | Tok::RBrace if depth == 0 => break,
                    Tok::Ident(_) if depth == 0 && named(i) => break,
                    Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                    Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
                    _ => {}
                }
                i += 1;
            }
            let ty = if i > from { written(self.toks[from].span.to(self.toks[i - 1].span)) } else { None };
            let (Tok::Ident(field), Some(ty)) = (field, ty) else { break };
            let ty = match &*ty {
                "String" | "string" | "str" | "Str" => "Text",
                "int" | "Integer" | "integer" => "Int",
                "float" | "double" | "Double" | "number" | "Number" => "Float",
                "bool" | "Boolean" | "boolean" => "Bool",
                other => other,
            };
            fields.push(format!("{field}: {ty}"));
            while matches!(at(i), Some(Tok::Comma | Tok::Newline)) {
                i += 1;
            }
        }
        let read = matches!(at(i), Some(Tok::RBrace)) && !fields.is_empty();
        let fields = if read { fields.join(" ") } else { "name: Text age: Int".into() };
        t!(
            "a record needs no type: write it directly, like `{{name: \"Ada\" age: 36}}`;\nto make a type of your own, give it a constructor: `type {name} = {name}({fields})`",
            "un enregistrement n'a pas besoin de type : écrivez-le directement, comme `{{nom: \"Ada\" age: 36}}` ;\npour créer votre propre type, donnez-lui un constructeur : `type {name} = {name}({fields})`"
        )
    }

    fn test_def(&mut self) -> Fallible<Item> {
        let kw = self.advance();
        let t = self.advance();
        let name = match t.tok {
            Tok::Str(parts) if parts.iter().all(|p| matches!(p, StrPart::Lit(_))) => {
                parts.into_iter().map(|p| if let StrPart::Lit(s) = p { s } else { String::new() }).collect::<String>()
            }
            _ => {
                let mut d = self.unexpected_token(&t, t!("the name of the test, as a text", "le nom du test, sous forme de texte"));
                d.helps.push(t!(
                    "example: `test \"addition works\" = assert_eq(1 + 1 2)`",
                    "exemple : `test \"l'addition marche\" = assert_eq(1 + 1 2)`"
                ));
                return Err(d);
            }
        };
        let body = match self.raw() {
            Tok::Eq => {
                self.advance();
                self.skip_newlines();
                self.result()?
            }
            Tok::Newline => {
                let stmts = self.block(kw.span, "test")?;
                Expr::new(ExprKind::Block(stmts), kw.span.to(self.last))
            }
            _ => return Err(self.unexpected(t!("`=` or a new line", "`=` ou une nouvelle ligne"))),
        };
        Ok(Item::Test(Rc::from(name), Rc::new(body), kw.span.to(t.span)))
    }

    fn use_def(&mut self) -> Fallible<Item> {
        let kw = self.advance();
        let t = self.advance();
        let (path, path_span, short) = match t.tok {
            Tok::Str(parts) if parts.iter().all(|p| matches!(p, StrPart::Lit(_))) => {
                let path: String = parts.into_iter().map(|p| if let StrPart::Lit(s) = p { s } else { String::new() }).collect();
                (path, t.span, false)
            }
            // `use geometry`, `use shapes/circle`, `use ../common/tools`.
            Tok::Ident(_) | Tok::DotDot => {
                let mut path = String::new();
                let mut last = t.clone();
                loop {
                    match &last.tok {
                        Tok::Ident(s) => path.push_str(&s.name()),
                        Tok::DotDot => path.push_str(".."),
                        _ => return Err(self.use_path_error(&last)),
                    }
                    if !matches!(self.raw(), Tok::Slash) {
                        break;
                    }
                    self.advance();
                    path.push('/');
                    last = self.advance();
                }
                if !matches!(last.tok, Tok::Ident(_)) {
                    return Err(self.use_path_error(&last));
                }
                if matches!(self.raw(), Tok::Dot) {
                    let dot = self.toks[self.pos].span;
                    return Err(Diagnostic::error(
                        "E001",
                        t!("write the name of the file without `.ry`", "écrivez le nom du fichier sans `.ry`"),
                    )
                    .at(dot)
                    .help(t!("example: `use {path}`", "exemple : `use {path}`"))
                    .boxed());
                }
                path.push_str(".ry");
                (path, t.span.to(last.span), true)
            }
            _ => return Err(self.use_path_error(&t)),
        };
        let mut name = None;
        if matches!(self.raw(), Tok::Ident(s) if &*s.name() == "as") {
            self.advance();
            let n = self.advance();
            match n.tok {
                Tok::Ident(s) if &*s.name() != "_" => name = Some((s, n.span)),
                _ => {
                    let mut d = self.unexpected_token(&n, t!("a name for the file, in lowercase", "un nom pour le fichier, en minuscules"));
                    d.helps.push(t!(
                        "example: `use geometry as geo`, then `geo.area(2)`",
                        "exemple : `use geometrie as geo`, puis `geo.aire(2)`"
                    ));
                    return Err(d);
                }
            }
        } else if short {
            // `use shapes/circle`: the name of the file, `circle`.
            let stem = path.trim_end_matches(".ry").rsplit('/').next().unwrap_or_default().to_string();
            name = Some((Sym::new(&stem), self.last));
        }
        Ok(Item::Use(Use { path: Rc::from(path), span: kw.span.to(path_span), path_span, name, short }))
    }

    fn use_path_error(&self, t: &Token) -> Box<Diagnostic> {
        let mut d = self.unexpected_token(t, t!("the name of a file", "le nom d'un fichier"));
        d.helps.push(t!(
            "example: `use geometry` for the file `geometry.ry`, then `geometry.area(2)`",
            "exemple : `use geometrie` pour le fichier `geometrie.ry`, puis `geometrie.aire(2)`"
        ));
        if matches!(t.tok, Tok::Ctor(_)) {
            d.helps.push(t!(
                "for a file whose name starts with an uppercase letter, write its path as a text: `use \"Shapes.ry\" as shapes`",
                "pour un fichier dont le nom commence par une majuscule, écrivez son chemin comme un texte : `use \"Formes.ry\" as formes`"
            ));
        }
        d
    }

    // ----- expressions -------------------------------------------------

    pub fn expr(&mut self) -> Fallible<Expr> {
        self.or_expr()
    }

    fn or_expr(&mut self) -> Fallible<Expr> {
        let mut l = self.and_expr()?;
        loop {
            let key = self.key_follows();
            match self.peek_cont() {
                Tok::Or if !key => {
                    let op = self.take_cont();
                    self.skip_newlines();
                    let r = self.and_expr()?;
                    l = self.limit(binary(BinOp::Or, l, r, op.span), op.span)?;
                }
                Tok::BarBar => return Err(self.unexpected(t!("the end of the expression", "la fin de l'expression"))),
                _ => return Ok(l),
            }
        }
    }

    /// Is the next token (past new lines that do not count) followed by `:`?
    /// Then it is the name of the next field of a record, even a keyword that
    /// would otherwise continue the value before: `{a: 1 and: 2}`, `{a:
    /// Some(1) do: 2}`.
    fn key_follows(&mut self) -> bool {
        self.skip_soft();
        let i = self.next_pos();
        matches!(self.toks.get(i + 1).map(|t| &t.tok), Some(Tok::Colon))
    }

    fn and_expr(&mut self) -> Fallible<Expr> {
        let mut l = self.not_expr()?;
        loop {
            let key = self.key_follows();
            match self.peek_cont() {
                Tok::And if !key => {
                    let op = self.take_cont();
                    self.skip_newlines();
                    let r = self.not_expr()?;
                    l = self.limit(binary(BinOp::And, l, r, op.span), op.span)?;
                }
                Tok::AmpAmp => return Err(self.unexpected(t!("the end of the expression", "la fin de l'expression"))),
                _ => return Ok(l),
            }
        }
    }

    fn not_expr(&mut self) -> Fallible<Expr> {
        if matches!(self.peek(), Tok::Not) {
            let t = self.advance();
            let e = self.deeper(|p| p.not_expr())?;
            let span = t.span.to(e.span);
            return Ok(Expr::new(ExprKind::Unary(UnOp::Not, Box::new(e)), span));
        }
        self.cmp_expr()
    }

    fn cmp_op(t: &Tok) -> Option<BinOp> {
        Some(match t {
            Tok::EqEq => BinOp::Eq,
            Tok::NotEq => BinOp::Ne,
            Tok::Lt => BinOp::Lt,
            Tok::Le => BinOp::Le,
            Tok::Gt => BinOp::Gt,
            Tok::Ge => BinOp::Ge,
            _ => return None,
        })
    }

    fn cmp_expr(&mut self) -> Fallible<Expr> {
        let l = self.pipe_expr()?;
        let Some(op) = Self::cmp_op(self.peek_cont()) else { return Ok(l) };
        let t = self.take_cont();
        self.skip_newlines();
        let r = self.pipe_expr()?;
        let e = binary(op, l, r, t.span);
        if Self::cmp_op(self.peek_cont()).is_some() {
            let t2 = self.take_cont();
            return Err(Diagnostic::error("E001", t!("comparisons cannot be chained", "les comparaisons ne peuvent pas s'enchaîner"))
                .at(t2.span)
                .help(t!("combine them with `and`: `a < b and b < c`", "combinez-les avec `and` : `a < b and b < c`"))
                .boxed());
        }
        Ok(e)
    }

    fn pipe_expr(&mut self) -> Fallible<Expr> {
        let mut l = self.range_expr()?;
        let mut piped = false;
        while matches!(self.peek_cont(), Tok::PipeGt) {
            let op = self.take_cont();
            self.skip_newlines();
            l = self.deeper(|p| p.pipe_step(l))?;
            l = self.limit(l, op.span)?;
            piped = true;
        }
        let arithmetic = matches!(
            self.peek_cont(),
            Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::SlashSlash | Tok::Percent | Tok::StarStar | Tok::DotDot
        ) && !self.splits();
        if piped && arithmetic {
            let op = self.peek_token();
            let sym = lexer::symbol_text(&op.tok);
            return Err(Diagnostic::error("E001", t!("`{sym}` cannot follow a `|>` step directly", "`{sym}` ne peut pas suivre directement une étape `|>`"))
                .at(op.span)
                .help(t!(
                    "`|>` comes after the calculations: put the pipeline in parentheses,\nlike `(x |> f) {sym} 1`, or continue it with a function: `x |> f |> fn(v) = v {sym} 1`",
                    "`|>` passe après les calculs : mettez l'enchaînement entre parenthèses,\ncomme `(x |> f) {sym} 1`, ou continuez-le avec une fonction : `x |> f |> fn(v) = v {sym} 1`"
                ))
                .boxed());
        }
        Ok(l)
    }

    /// After `|>`: a function, with its other arguments if any. The value on the
    /// left becomes the first argument; `?`, `[i]` and `.field` written after
    /// the step apply to its result.
    fn pipe_step(&mut self, input: Expr) -> Fallible<Expr> {
        let start = input.span;
        let mut callee = self.primary()?;
        // `x |> record.field` or `x |> value.method(args)`.
        while matches!(self.raw(), Tok::Dot) {
            self.advance();
            let (name, name_span) = self.member()?;
            if matches!(self.raw(), Tok::LParen) {
                self.advance();
                let mut args = self.value_list(&Tok::RParen, |p| p.expr())?;
                args.insert(0, input);
                let call = Expr::new(ExprKind::Method(Box::new(callee), Sym::new(&name), args, name_span), start.to(self.last));
                return self.postfix_ops(call);
            }
            let span = callee.span.to(name_span);
            callee = Expr::new(ExprKind::Field(Box::new(callee), name, name_span), span);
        }
        let mut args = vec![input];
        if matches!(self.raw(), Tok::LParen) {
            self.advance();
            args.extend(self.value_list(&Tok::RParen, |p| p.expr())?);
        }
        let call = Expr::new(ExprKind::Call(Box::new(callee), args), start.to(self.last));
        self.postfix_ops(call)
    }

    /// The name after a `.`, and where it is: `even?` too (see `predicate_at`).
    fn member(&mut self) -> Fallible<(Rc<str>, Span)> {
        let t = self.advance();
        let name = self.member_name(&t)?;
        if let Some(pred) = predicate_at(&self.toks, self.pos - 1, &self.preds) {
            let q = self.advance();
            return Ok((pred.name(), t.span.to(q.span)));
        }
        Ok((name, t.span))
    }

    /// Is the `do` or `{` here followed by the parameters of a block: `|x|`?
    fn block_follows(&self) -> bool {
        matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Bar | Tok::BarBar))
    }

    /// `do |x| ... end` or `{ |x| ... }` written alone, not after a call.
    fn lone_block(&mut self) -> Box<Diagnostic> {
        let t = self.peek_token();
        Diagnostic::error("E001", t!("a block must follow a call", "un bloc doit suivre un appel"))
            .at(t.span)
            .label(t!("not given to a function", "donné à aucune fonction"))
            .help(t!(
                "a function without a name is written `fn(x) = x * 2`: `xs |> map(fn(x) = x * 2)`",
                "une fonction sans nom s'écrit `fn(x) = x * 2` : `xs |> map(fn(x) = x * 2)`"
            ))
            .boxed()
    }

    /// A block given to a call, `do |x, y| ... end` or `{ |x| ... }`: a
    /// function, the same as `fn(x, y) = ...`.
    fn block_arg(&mut self) -> Fallible<Expr> {
        self.deeper(|p| {
            let open = p.advance();
            let brace = open.tok == Tok::LBrace;
            let mut params = Vec::new();
            match p.raw() {
                Tok::BarBar => {
                    p.advance();
                }
                Tok::Bar => {
                    p.advance();
                    params = p.nested(false, |p| {
                        let mut params = Vec::new();
                        let start = p.next_offset();
                        let mut seps = Vec::new();
                        loop {
                            if p.eat(&Tok::Bar) {
                                p.push_bracket(start, false, seps);
                                return Ok(params);
                            }
                            let param = p.deeper(|p| p.pattern_atom())?;
                            params.push(p.typed(param)?);
                            if matches!(p.peek(), Tok::Comma) {
                                let comma = p.advance();
                                let trailing = matches!(p.peek(), Tok::Bar);
                                seps.push(Sep {
                                    comma: Some(comma.span.start),
                                    joins: matches!(p.peek(), Tok::LParen | Tok::Symbol(_)),
                                    absorbs: false,
                                    trailing,
                                });
                                continue;
                            }
                            if p.eat(&Tok::Bar) {
                                p.push_bracket(start, false, seps);
                                return Ok(params);
                            }
                            // `do |acc x|`: the parameters without commas.
                            if starts_element(p.peek()) {
                                p.layout.implied.push(p.last.end);
                                seps.push(Sep { comma: None, joins: matches!(p.peek(), Tok::LParen), absorbs: false, trailing: false });
                                continue;
                            }
                            let mut d = p.unexpected(t!("`,` or `|`", "`,` ou `|`"));
                            d.helps.push(t!(
                                "the parameters of a block go between bars: `do |name, age| ... end`",
                                "les paramètres d'un bloc vont entre deux barres : `do |nom, age| ... end`"
                            ));
                            return Err(d);
                        }
                    })?;
                }
                _ => {}
            }
            let head = open.span.to(p.last);
            let stmts = if brace { p.brace_block(open.span)? } else { p.block_inner(open.span, "do")? };
            let span = open.span.to(p.last);
            let body = Expr::new(ExprKind::Block(stmts), span);
            let arity = params.len();
            let def = FnDef {
                name: None,
                clauses: vec![Rc::new(Clause { params, defaults: Vec::new(), guard: None, body, span: head, ret: None })],
                arity,
                doc: None,
                span: open.span,
                is_async: false,
            };
            Ok(Expr::new(ExprKind::Lambda(Rc::new(def)), span))
        })
    }

    /// The statements of `{ |x| ... }`, up to `}`.
    fn brace_block(&mut self, opener: Span) -> Fallible<Vec<Stmt>> {
        self.nested(true, |p| {
            let mut stmts = Vec::new();
            loop {
                p.skip_newlines();
                match p.raw() {
                    Tok::RBrace => {
                        p.advance();
                        return Ok(stmts);
                    }
                    Tok::Eof => {
                        let d = p.unexpected(t!("`}}`", "`}}`"));
                        return Err(d.secondary(opener, t!("the block starts here", "le bloc commence ici")).boxed());
                    }
                    _ => {}
                }
                let s = p.stmt()?;
                if !matches!(p.raw(), Tok::RBrace) {
                    p.stmt_end(Some(&s))?;
                }
                push_stmt(&mut stmts, s)?;
            }
        })
    }

    /// The name after a `.`: a field or a function. Keywords are allowed, so
    /// that records can have fields like `type` or `class`.
    fn member_name(&self, t: &Token) -> Fallible<Rc<str>> {
        match &t.tok {
            Tok::Ident(s) | Tok::Ctor(s) | Tok::Reserved(s) => Ok(s.name()),
            other => match lexer::keyword_text(other) {
                Some(k) => Ok(Rc::from(k)),
                None => Err(self.unexpected_token(t, t!("a field or function name after `.`", "un nom de champ ou de fonction après `.`"))),
            },
        }
    }

    fn range_expr(&mut self) -> Fallible<Expr> {
        let l = self.add_expr()?;
        if matches!(self.peek_cont(), Tok::DotDot) && !self.splits() {
            self.take_cont();
            self.skip_newlines();
            // Rust's `0..=9`, Swift's and Ruby's ranges without their end.
            if matches!(self.raw(), Tok::Lt | Tok::Eq) {
                let mut d = self.unexpected(t!("an expression", "une expression"));
                d.helps.push(t!(
                    "`a..b` includes `b`: `0..2` is `[0 1 2]`; to stop before `n`, write `0..n - 1`",
                    "`a..b` comprend `b` : `0..2` donne `[0 1 2]` ; pour s'arrêter avant `n`, écrivez `0..n - 1`"
                ));
                return Err(d);
            }
            let r = self.add_expr()?;
            let span = l.span.to(r.span);
            return Ok(Expr::new(ExprKind::Range(Box::new(l), Box::new(r)), span));
        }
        Ok(l)
    }

    fn add_expr(&mut self) -> Fallible<Expr> {
        let mut l = self.mul_expr()?;
        loop {
            let op = match self.peek_cont() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => return Ok(l),
            };
            if op == BinOp::Sub && self.splits() {
                return Ok(l);
            }
            let t = self.take_cont();
            self.skip_newlines();
            let r = self.mul_expr()?;
            l = self.limit(binary(op, l, r, t.span), t.span)?;
        }
    }

    fn mul_expr(&mut self) -> Fallible<Expr> {
        let mut l = self.unary()?;
        loop {
            let op = match self.peek_cont() {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::SlashSlash => BinOp::IntDiv,
                Tok::Percent => BinOp::Mod,
                _ => return Ok(l),
            };
            let t = self.take_cont();
            self.skip_newlines();
            let r = self.unary()?;
            l = self.limit(binary(op, l, r, t.span), t.span)?;
        }
    }

    fn unary(&mut self) -> Fallible<Expr> {
        self.peek();
        if self.at_await() {
            // `await task`: the call `await(task)`, written like a keyword.
            let t = self.advance();
            let e = self.deeper(|p| p.unary())?;
            let span = t.span.to(e.span);
            let callee = Expr::new(ExprKind::Var(Sym::new("await")), t.span);
            return Ok(Expr::new(ExprKind::Call(Box::new(callee), vec![e]), span));
        }
        match self.peek() {
            Tok::Minus => {
                let t = self.advance();
                let e = self.deeper(|p| p.unary())?;
                let span = t.span.to(e.span);
                Ok(match e.kind {
                    kind @ (ExprKind::Int(_) | ExprKind::Big(_)) => Expr::new(negated(kind), span),
                    ExprKind::Float(f) => Expr::new(ExprKind::Float(-f), span),
                    kind => Expr::new(ExprKind::Unary(UnOp::Neg, Box::new(Expr::new(kind, e.span))), span),
                })
            }
            Tok::Bang => Err(self.unexpected(t!("an expression", "une valeur"))),
            _ => self.power(),
        }
    }

    /// `await` followed on the same line by a name, a constructor or a list:
    /// `await task`, `await fetch(url)`. Anywhere else `await` is a name like
    /// any other (`await(task)` is a call, and a program may use the name).
    fn at_await(&self) -> bool {
        matches!(self.toks.get(self.pos).map(|t| &t.tok), Some(Tok::Ident(s)) if &*s.name() == "await")
            && matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Ident(_) | Tok::Ctor(_) | Tok::LBracket))
    }

    fn power(&mut self) -> Fallible<Expr> {
        let base = self.postfix()?;
        if matches!(self.peek_cont(), Tok::StarStar) {
            let t = self.take_cont();
            self.skip_newlines();
            // `**` groups to the right: `2 ** 3 ** 2` is `2 ** (3 ** 2)`.
            let exp = self.deeper(|p| p.unary())?;
            return self.limit(binary(BinOp::Pow, base, exp, t.span), t.span);
        }
        Ok(base)
    }

    fn postfix(&mut self) -> Fallible<Expr> {
        // The arguments of the calls that follow are nested inside this level too.
        self.deeper(|p| {
            let e = p.primary_inner()?;
            let e = p.limit(e, p.last)?;
            p.postfix_ops(e)
        })
    }

    /// Calls, `[index]`, `?`, `.field`, `.method()` and blocks (`do |x| ...
    /// end`) after an expression.
    fn postfix_ops(&mut self, mut e: Expr) -> Fallible<Expr> {
        loop {
            e = self.limit(e, self.last)?;
            // A block starts on the line of the call it is given to.
            let do_block =
                matches!(self.raw(), Tok::Do) && !self.no_do && !matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Colon));
            if do_block || (matches!(self.raw(), Tok::LBrace) && self.block_follows()) {
                if !matches!(e.kind, ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::Field(..) | ExprKind::Var(_)) {
                    return Ok(e);
                }
                let block = self.block_arg()?;
                crate::removed::note(block_removed(&e, &block, false));
                e = with_block(e, block);
                continue;
            }
            self.skip_soft();
            if self.splits() {
                return Ok(e);
            }
            match self.raw() {
                Tok::LParen => {
                    self.advance();
                    let args = self.value_list(&Tok::RParen, |p| p.expr())?;
                    let span = e.span.to(self.last);
                    e = Expr::new(ExprKind::Call(Box::new(e), args), span);
                }
                Tok::LBracket => {
                    self.advance();
                    let idx = self.nested(false, |p| {
                        let i = p.expr()?;
                        if !p.eat(&Tok::RBracket) {
                            return Err(p.unexpected(t!("`]`", "`]`")));
                        }
                        Ok(i)
                    });
                    let idx = idx?;
                    let span = e.span.to(self.last);
                    e = Expr::new(ExprKind::Index(Box::new(e), Box::new(idx)), span);
                }
                Tok::Question => {
                    let t = self.advance();
                    if matches!(e.kind, ExprKind::Try(_)) && e.span.end == t.span.start {
                        self.default_after(&e, t.span)?;
                    }
                    let span = e.span.to(t.span);
                    e = Expr::new(ExprKind::Try(Box::new(e)), span);
                }
                _ => {
                    if !matches!(self.peek_cont(), Tok::Dot) {
                        return Ok(e);
                    }
                    self.take_cont();
                    let (name, name_span) = self.member()?;
                    if matches!(self.raw(), Tok::LParen) && !self.splits() {
                        self.advance();
                        let args = self.value_list(&Tok::RParen, |p| p.expr())?;
                        let span = e.span.to(self.last);
                        e = Expr::new(ExprKind::Method(Box::new(e), Sym::new(&name), args, name_span), span);
                    } else {
                        let span = e.span.to(name_span);
                        e = Expr::new(ExprKind::Field(Box::new(e), name, name_span), span);
                    }
                }
            }
        }
    }

    /// `get(p "age") ?? 0`, the default value of other languages, once its
    /// second `?` is read (`e` is what is before it). Between values, it reads
    /// as `?` twice, then another value: such a program runs, with a warning.
    fn default_after(&self, e: &Expr, second: Span) -> Fallible<()> {
        let ExprKind::Try(value) = &e.kind else { return Ok(()) };
        let marks = Span::new(second.file, second.start as usize - 1, second.end as usize);
        let next = &self.toks[self.pos];
        let spaced = (value.span.end < marks.start, second.end < next.span.start);
        // `x??` with its two `?` on `x` is an Option in an Option; `x??(1)` calls what it holds.
        let calls = matches!(next.tok, Tok::LParen | Tok::LBracket) && !(self.jux && spaced.1);
        if !starts_expression(&next.tok) || calls || spaced == (false, true) {
            return Ok(());
        }
        let left = match &value.kind {
            ExprKind::Index(x, i) => written(x.span).zip(written(i.span)).map(|(x, i)| format!("get({x} {i})")),
            ExprKind::Field(x, name, _) => written(x.span).map(|x| format!("get({x} \"{name}\")")),
            _ => written(value.span),
        };
        let more = self.toks.get(self.pos + 1).is_some_and(|t| t.span.start == next.span.end && !matches!(t.tok, Tok::Newline | Tok::Eof));
        let closed = self.toks.get(self.pos + 1).is_some_and(|t| matches!(t.tok, Tok::RParen | Tok::RBracket | Tok::RBrace | Tok::Comma));
        let default = if more && !closed { None } else { written(next.span) };
        let left = left.unwrap_or_else(|| "get(x i)".into());
        let default = default.unwrap_or_else(|| t!("default", "defaut"));
        let help = t!(
            "for a default value, write `unwrap_or({left} {default})`",
            "pour une valeur par défaut, écrivez `unwrap_or({left} {default})`"
        );
        if self.jux {
            let what = t!(
                "`??` is not an operator in Rythme: this is `?` twice, then another value",
                "`??` n'est pas un opérateur en Rythme : c'est `?` deux fois, puis une autre valeur"
            );
            crate::removed::note(Diagnostic::warning("W012", what).at(marks).help(help));
            return Ok(());
        }
        Err(Diagnostic::error("E018", t!("`??` is not an operator in Rythme", "`??` n'est pas un opérateur en Rythme"))
            .at(marks)
            .help(help)
            .boxed())
    }

    /// Parses `item item ...` up to `close` (the opening bracket is already
    /// consumed). The commas may be left out, as in REBOL: `[1 2 3]`,
    /// `f(a b)`, `{name: "Ada" age: 36}`; a comma, when there is one, separates
    /// too. Among expressions, a space separates: a `[`, a `(`, a `-x` or a
    /// `..x` after a space starts the next element (`[1 -2]` is two numbers,
    /// `[[1] [2]]` two lists, `[f (x)]` a function and a value), while `x - 1`,
    /// `x-1`, `xs[0]` and `f(x)` stay one.
    fn comma_list<T>(&mut self, close: &Tok, item: impl FnMut(&mut Self) -> Fallible<T>) -> Fallible<Vec<T>> {
        self.separated(close, false, item)
    }

    /// A [`comma_list`](Self::comma_list) of expressions: a list, a record,
    /// the arguments of a call.
    fn value_list<T>(&mut self, close: &Tok, item: impl FnMut(&mut Self) -> Fallible<T>) -> Fallible<Vec<T>> {
        self.separated(close, true, item)
    }

    fn separated<T>(&mut self, close: &Tok, values: bool, mut item: impl FnMut(&mut Self) -> Fallible<T>) -> Fallible<Vec<T>> {
        let open_span = self.last;
        self.nested(false, |p| p.items(close, values, open_span, &mut item))
    }

    /// The elements of a bracket, separated by commas or not.
    fn items<T>(
        &mut self,
        close: &Tok,
        values: bool,
        open_span: Span,
        item: &mut impl FnMut(&mut Self) -> Fallible<T>,
    ) -> Fallible<Vec<T>> {
        let start = self.next_offset();
        let mut seps = Vec::new();
        let mut items = Vec::new();
        loop {
            if self.eat(close) {
                self.push_bracket(start, values, seps);
                return Ok(items);
            }
            let jux = std::mem::replace(&mut self.jux, values);
            let one = item(self);
            self.jux = jux;
            items.push(one?);
            let absorbs = self.command_ends.contains(&self.last.end);
            if matches!(self.peek(), Tok::Comma) {
                let before = self.toks[self.pos - 1].tok.clone();
                let comma = self.advance();
                let trailing = matches!(self.peek(), t if t == close);
                // `fn best(scores, :x)`: without the comma, `scores :x` gives
                // `scores` the type `x`.
                let typed = !values && matches!(before, Tok::Ident(_)) && matches!(self.peek(), Tok::Symbol(_));
                // Between parameters, patterns or types, a `[` or a `-` cannot
                // continue what is before it: nothing is indexed or subtracted there.
                // Nor does `..` after a name: only a number or a text starts a range (`1..9`).
                let bound = matches!(before, Tok::Int(_) | Tok::Big(_) | Tok::Float(_) | Tok::Str(_));
                let joins = match self.peek() {
                    t if values => joins(t),
                    Tok::LParen => true,
                    Tok::DotDot => bound,
                    _ => false,
                } || typed;
                seps.push(Sep { comma: Some(comma.span.start), joins, absorbs, trailing });
                continue;
            }
            if self.eat(close) {
                self.push_bracket(start, values, seps);
                return Ok(items);
            }
            // `xs.map { x -> x * 2 }`: a block written as in another language,
            // not a record without a comma before it.
            let block = matches!(self.peek(), Tok::LBrace)
                && matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Ident(_)))
                && matches!(self.toks.get(self.pos + 2).map(|t| &t.tok), Some(Tok::Arrow | Tok::FatArrow | Tok::Comma));
            if !block && self.element_follows() {
                self.layout.implied.push(self.last.end);
                seps.push(Sep { comma: None, joins: joins(self.peek()), absorbs, trailing: false });
                continue;
            }
            let closing = lexer::symbol_text(close);
            let mut d = self.unexpected(t!("`,` or `{closing}`", "`,` ou `{closing}`"));
            if d.incomplete {
                d.secondary.push((open_span, t!("opened here", "ouvert ici")));
            }
            return Err(d);
        }
    }

    /// Does an element start here, after one written without a comma? Also a
    /// field whose name is a keyword: `{on_click: :zero class: "small"}`.
    fn element_follows(&mut self) -> bool {
        if starts_element(self.peek()) {
            return true;
        }
        let i = self.next_pos();
        field_key(&self.toks[i].tok).is_some() && matches!(self.toks.get(i + 1).map(|t| &t.tok), Some(Tok::Colon))
    }

    /// The offset of the next token, new lines skipped.
    fn next_offset(&self) -> u32 {
        self.toks[self.next_pos()].span.start
    }

    fn push_bracket(&mut self, start: u32, values: bool, seps: Vec<Sep>) {
        let end = self.last.end;
        self.layout.brackets.push(Bracket { start, end, values, seps });
    }

    /// Runs `f` one nesting level deeper, refusing absurdly deep code.
    fn deeper<T>(&mut self, f: impl FnOnce(&mut Self) -> Fallible<T>) -> Fallible<T> {
        if self.depth >= MAX_NESTING {
            let at = self.peek_token().span;
            return Err(Diagnostic::error(
                "E001",
                t!(
                    "this code is nested too deeply (more than {MAX_NESTING} levels)",
                    "ce code est imbriqué trop profondément (plus de {MAX_NESTING} niveaux)"
                ),
            )
            .at(at)
            .help(t!("split it into several named values or functions", "découpez-le en plusieurs valeurs ou fonctions nommées"))
            .boxed());
        }
        self.depth += 1;
        let r = f(self);
        self.depth -= 1;
        r
    }

    /// Refuses an expression that is too deep (see `MAX_DEPTH`); `at` is
    /// where it became too deep.
    fn limit(&self, e: Expr, at: Span) -> Fallible<Expr> {
        if e.depth <= MAX_DEPTH {
            return Ok(e);
        }
        Err(Diagnostic::error(
            "E001",
            t!(
                "this expression is too long or nested too deeply (more than {MAX_DEPTH} levels)",
                "cette expression est trop longue ou imbriquée trop profondément (plus de {MAX_DEPTH} niveaux)"
            ),
        )
        .at(at)
        .help(t!(
            "split it into several named values or functions;\nto combine many values, put them in a list: `sum([a b c])`, `join([x y z])`",
            "découpez-la en plusieurs valeurs ou fonctions nommées ;\npour combiner beaucoup de valeurs, mettez-les dans une liste : `sum([a b c])`, `join([x y z])`"
        ))
        .boxed())
    }

    fn primary(&mut self) -> Fallible<Expr> {
        self.deeper(|p| {
            let e = p.primary_inner()?;
            p.limit(e, p.last)
        })
    }

    fn primary_inner(&mut self) -> Fallible<Expr> {
        let tok = self.peek_token();
        let span = tok.span;
        match tok.tok {
            Tok::Int(n) => {
                self.advance();
                Ok(Expr::new(ExprKind::Int(n), span))
            }
            Tok::Big(n) => {
                self.advance();
                Ok(Expr::new(ExprKind::Big(n), span))
            }
            Tok::Float(f) => {
                self.advance();
                Ok(Expr::new(ExprKind::Float(f), span))
            }
            Tok::True | Tok::False => {
                self.advance();
                Ok(Expr::new(ExprKind::Bool(tok.tok == Tok::True), span))
            }
            Tok::Str(parts) => {
                self.advance();
                self.text(parts, span)
            }
            Tok::Ident(_) if unless_at(&self.toks, self.pos) => self.if_expr(true),
            Tok::Ident(s) => {
                self.advance();
                if let Some(name) = predicate_at(&self.toks, self.pos - 1, &self.preds) {
                    let q = self.advance();
                    return Ok(Expr::new(ExprKind::Var(name), span.to(q.span)));
                }
                Ok(Expr::new(ExprKind::Var(s), span))
            }
            Tok::Symbol(s) => {
                self.advance();
                Ok(Expr::new(ExprKind::Symbol(s), span))
            }
            Tok::Ctor(s) => {
                self.advance();
                Ok(Expr::new(ExprKind::Ctor(s), span))
            }
            Tok::Reserved(s) => Err(self.reserved_error(s, span)),
            Tok::LParen => {
                // `[f (1, 2)]`: in a sequence, a function and a value in
                // parentheses, maybe a call written with a space.
                let called = match self.toks.get(self.pos.wrapping_sub(1)) {
                    Some(Token { tok: Tok::Ident(s) | Tok::Ctor(s), span: before }) if self.jux && before.end < span.start => Some(*s),
                    _ => None,
                };
                self.advance();
                let group = self.nested(false, |p| {
                    if p.eat(&Tok::RParen) {
                        return Ok(Expr::new(ExprKind::Unit, span.to(p.last)));
                    }
                    let e = p.expr()?;
                    if matches!(p.peek(), Tok::Comma) {
                        let c = p.advance();
                        return Err(Diagnostic::error("E001", t!("Rythme has no tuples", "Rythme n'a pas de tuples"))
                            .at(c.span)
                            .help(t!(
                                "group values in a list `[a b]` or a record `{{x: a y: b}}`",
                                "regroupez les valeurs dans une liste `[a b]` ou un enregistrement `{{x: a y: b}}`"
                            ))
                            .boxed());
                    }
                    if !p.eat(&Tok::RParen) {
                        return Err(p.unexpected(t!("`)`", "`)`")));
                    }
                    Ok(e)
                });
                group.map_err(|mut d| {
                    if let (Some(f), "E001") = (called, d.code) {
                        d.helps.insert(0, t!(
                            "to call `{f}`, write `{f}(...)` without a space: in a list or the arguments of a call, a space before `(` starts a new value",
                            "pour appeler `{f}`, écrivez `{f}(...)` sans espace : dans une liste ou les arguments d'un appel, une espace avant `(` commence une nouvelle valeur"
                        ));
                    }
                    d
                })
            }
            Tok::LBracket => {
                self.advance();
                let items = self.value_list(&Tok::RBracket, |p| {
                    if p.eat(&Tok::DotDot) {
                        Ok(ListItem::Spread(p.expr()?))
                    } else {
                        Ok(ListItem::One(p.expr()?))
                    }
                })?;
                Ok(Expr::new(ExprKind::List(items), span.to(self.last)))
            }
            Tok::LBrace if self.block_follows() => Err(self.lone_block()),
            Tok::LBrace => {
                self.advance();
                let items = self.value_list(&Tok::RBrace, |p| p.record_item())?;
                Ok(Expr::new(ExprKind::Record(items), span.to(self.last)))
            }
            Tok::Fn => {
                if matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Ident(_))) {
                    return Err(Diagnostic::error(
                        "E001",
                        t!(
                            "a named function cannot be used inside an expression",
                            "une fonction nommée ne peut pas être utilisée dans une expression"
                        ),
                    )
                    .at(span)
                    .help(t!(
                        "define it on its own line, or use an anonymous function: `fn(x) = x * 2`",
                        "définissez-la sur sa propre ligne, ou utilisez une fonction anonyme : `fn(x) = x * 2`"
                    ))
                    .boxed());
                }
                let def = self.fn_def(false)?;
                Ok(Expr::new(ExprKind::Lambda(Rc::new(def)), span.to(self.last)))
            }
            Tok::If => self.if_expr(false),
            Tok::Match => self.match_expr(),
            Tok::For => self.for_expr(),
            Tok::While => self.while_expr(),
            Tok::Return => self.return_expr(),
            Tok::Do if self.block_follows() => Err(self.lone_block()),
            Tok::Do => {
                self.advance();
                let stmts = self.block(span, "do")?;
                Ok(Expr::new(ExprKind::Block(stmts), span.to(self.last)))
            }
            Tok::SlashSlash => {
                let mut d = self.unexpected(t!("an expression", "une valeur"));
                d.helps.push(t!("comments start with `#`", "les commentaires commencent par `#`"));
                Err(d)
            }
            Tok::Else => {
                let mut d = self.unexpected(t!("an expression", "une valeur"));
                d.helps.push(t!(
                    "`else` must follow `if condition then value`; on several lines, an `if` is closed by `end`, after its `else`",
                    "`else` doit suivre `if condition then valeur` ; sur plusieurs lignes, un `if` est fermé par `end`, après son `else`"
                ));
                Err(d)
            }
            _ => {
                if let Some(mut d) = mistakes::missing_value(&self.toks, self.pos) {
                    d.incomplete = matches!(self.raw(), Tok::Eof);
                    return Err(d.boxed());
                }
                Err(self.unexpected(t!("an expression", "une valeur")))
            }
        }
    }

    fn record_item(&mut self) -> Fallible<RecordItem> {
        if self.eat(&Tok::DotDot) {
            return Ok(RecordItem::Spread(self.expr()?));
        }
        let t = self.advance();
        // `{x: x * x for x in xs}`, as in Python.
        if t.tok == Tok::For && matches!(self.peek(), Tok::Ident(_)) {
            if let Some(d) = mistakes::comprehension(&self.toks, t.span) {
                return Err(d);
            }
        }
        let Some(key) = field_key(&t.tok) else {
            // `{1: "a"}`: a dict, for Python.
            if matches!(t.tok, Tok::Int(_) | Tok::Float(_) | Tok::Minus) {
                let mut d = self.unexpected_token(&t, t!("a field name", "un nom de champ"));
                let key = written(t.span).filter(|_| matches!(self.raw(), Tok::Colon)).unwrap_or_else(|| "1".into());
                d.helps.push(t!(
                    "the fields of a record are names; for any other key, use a dict: `dict([[{key} \"a\"]])`",
                    "les champs d'un enregistrement sont des noms ; pour toute autre clé, utilisez un dictionnaire : `dict([[{key} \"a\"]])`"
                ));
                return Err(d);
            }
            let mut d = self.unexpected_token(&t, t!("a field name", "un nom de champ"));
            // `{[key]: 1}` of JavaScript.
            if let (Tok::LBracket, Some(Tok::Ident(key)), Some(Tok::RBracket)) =
                (&t.tok, self.toks.get(self.pos).map(|t| &t.tok), self.toks.get(self.pos + 1).map(|t| &t.tok))
            {
                d.helps.push(t!(
                    "for a field whose name is in `{key}`, write `put(record {key} value)`, or `from_entries([[{key} value]])`",
                    "pour un champ dont le nom est dans `{key}`, écrivez `put(enregistrement {key} valeur)`, ou `from_entries([[{key} valeur]])`"
                ));
                return Err(d);
            }
            d.helps.push(t!(
                "a record is written `{{name: \"Ada\" age: 36}}`; for a block of code, use `do ... end`",
                "un enregistrement s'écrit `{{nom: \"Ada\" age: 36}}` ; pour un bloc de code, utilisez `do ... end`"
            ));
            return Err(d);
        };
        if self.eat(&Tok::Colon) {
            return Ok(RecordItem::Field(key, t.span, self.expr()?));
        }
        match t.tok {
            Tok::Ident(s) => Ok(RecordItem::Field(key, t.span, Expr::new(ExprKind::Var(s), t.span))),
            // `{class}` would read a variable named `class`, which cannot exist.
            Tok::Reserved(s) => Err(self.reserved_error(s, t.span)),
            _ => Err(self.unexpected(t!("`:` and a value", "`:` et une valeur"))),
        }
    }

    fn text(&mut self, parts: Vec<StrPart>, span: Span) -> Fallible<Expr> {
        if let [StrPart::Lit(s)] = parts.as_slice() {
            return Ok(Expr::new(ExprKind::Text(Rc::from(s.as_str())), span));
        }
        let mut out = Vec::new();
        for part in parts {
            match part {
                StrPart::Lit(s) => out.push(TemplatePart::Lit(Rc::from(s))),
                StrPart::Code(tokens) => {
                    let mut sub = Parser {
                        toks: tokens,
                        pos: 0,
                        sig: vec![false],
                        docs: HashMap::new(),
                        last: span,
                        depth: self.depth,
                        in_text: true,
                        preds: self.preds.clone(),
                        values: self.values.clone(),
                        value_spans: self.value_spans.clone(),
                        jump_names: self.jump_names.clone(),
                        no_do: false,
                        commands: HashSet::new(),
                        command_ends: HashSet::new(),
                        jux: false,
                        layout: Layout::default(),
                        places: Rc::from([]),
                        if_ends: self.if_ends,
                        action: None,
                        uses: Vec::new(),
                    };
                    let e =
                        sub.expr().and_then(
                            |e| {
                                if matches!(sub.peek(), Tok::Eof) {
                                    Ok(e)
                                } else {
                                    Err(sub.unexpected(t!("`}}`", "`}}`")))
                                }
                            },
                        );
                    match e {
                        Ok(e) => out.push(TemplatePart::Expr(e)),
                        Err(mut d) => {
                            d.incomplete = false;
                            lexer::add_literal_brace_help(&mut d);
                            return Err(d);
                        }
                    }
                }
            }
        }
        Ok(Expr::new(ExprKind::Template(out), span))
    }

    /// `if c then a else b`, on one line, or on several lines closed by `end`:
    /// each branch then holds statements. Where it is an action (a statement,
    /// the last line of a function...), `else` may be left out. `unless c then
    /// a else b`, removed in Rythme 3.0, is still read to say what to write.
    fn if_expr(&mut self, unless: bool) -> Fallible<Expr> {
        let action = self.action.take() == Some(self.pos);
        self.if_chain(unless, action, None, self.pos)
    }

    /// `action`: it may have no `else`. `chain`: the `if` after an `else`; the
    /// first `if` of the chain, at `top`, knows if an `end` closes them all.
    fn if_chain(&mut self, unless: bool, action: bool, chain: Option<bool>, top: usize) -> Fallible<Expr> {
        let at = self.pos;
        let kw = self.advance();
        let word = if unless { "unless" } else { "if" };
        let cond = self.whole(|p| p.expr())?;
        if matches!(self.past_newlines(), Tok::Then) {
            self.skip_newlines();
        }
        if !self.eat(&Tok::Then) {
            let mut d = self.unexpected(t!("`then`", "`then`"));
            // `if (x > 2) {`, `if x > 2 do`.
            if matches!(self.raw(), Tok::LBrace | Tok::Do) {
                let cond = written(cond.span).unwrap_or_else(|| "x > 2".into());
                d.helps = vec![t!(
                    "on several lines, write `then`, then `end` after the last line:\n  {word} {cond} then\n    ...\n  end",
                    "sur plusieurs lignes, écrivez `then`, puis `end` après la dernière ligne :\n  {word} {cond} then\n    ...\n  end"
                )];
                return Err(d);
            }
            d.helps.push(t!(
                "an `{word}` is written: `{word} condition then value else other_value`",
                "un `{word}` s'écrit : `{word} condition then valeur else autre_valeur`"
            ));
            mistakes::after_condition(&self.toks, self.pos, "then", &mut d);
            return Err(d);
        }
        let mut form = IfForm::default();
        // Do the branches hold lines, up to an `end`?
        let mut closed = chain.unwrap_or(false);
        let on_lines = matches!(self.raw(), Tok::Newline);
        closed |= on_lines && chain.is_none() && self.closed_by_end(at);
        let then_branch = if closed {
            form.lines.0 = true;
            self.branch(kw.span, word)?
        } else {
            self.skip_newlines();
            self.whole(|p| p.branch_on_line(action))?
        };
        if matches!(self.past_newlines(), Tok::Else) && (closed || self.else_is_mine(top)) {
            self.skip_newlines();
        }
        if !matches!(self.peek(), Tok::Else) {
            // `if ready then print("go")`: nothing to do otherwise. On several
            // lines, only an `end` says where the branch stops.
            let elif = matches!(self.past_newlines(), Tok::Reserved(s) if matches!(&*s.name(), "elif" | "elsif"));
            let ends = closed && matches!(self.raw(), Tok::End);
            if action && !elif && (ends || !on_lines) {
                if unless {
                    crate::removed::note(unless_removed(kw.span, &cond));
                }
                form.end = chain.is_none() && self.eat_if_end(closed, at);
                self.layout.ifs.insert(kw.span.start, form);
                let after = then_branch.span.end as usize;
                let nothing = Expr::new(ExprKind::Unit, Span::new(kw.span.file, after, after));
                let span = kw.span.to(if form.end { self.last } else { then_branch.span });
                return Ok(Expr::new(ExprKind::If(Box::new(cond), Box::new(then_branch), Box::new(nothing)), span));
            }
            // An action on several lines: its `end` is missing, not its `else`.
            if action && on_lines && !unless && !elif {
                let next = (self.pos..self.toks.len()).find(|&i| self.toks[i].tok != Tok::Newline).unwrap_or(self.pos);
                // `elseif x > 1 then`, `sinon si x > 1 alors`.
                let tested = self.toks[next..].iter().take_while(|t| t.tok != Tok::Newline).any(|t| t.tok == Tok::Then);
                if tested || command_at(&self.toks, next, &self.preds, &self.values).is_some() {
                    if let Some(d) = mistakes::foreign_statement(&self.toks, next, |s| self.values.contains(&s)) {
                        self.pos = next;
                        return Err(d);
                    }
                }
                let mut d = missing_end(self.toks[next].span, kw.span, word);
                // (Typed line by line, that `end` may still come.)
                if self.toks[next].tok != Tok::Eof {
                    d.secondary.clear();
                }
                return Err(d);
            }
            if self.at_assignment() {
                return Err(self.assignment_in_value(kw.span));
            }
            if unless {
                return Err(unless_removed(kw.span, &cond).boxed());
            }
            return Err(self.no_else(kw.span, on_lines));
        }
        self.advance();
        form.has_else = true;
        let else_branch = if matches!(self.past_newlines(), Tok::If) && !(closed && matches!(self.raw(), Tok::Newline)) {
            self.skip_newlines();
            self.if_chain(false, action, Some(closed), top)?
        } else {
            if !closed && matches!(self.raw(), Tok::Newline) && chain.is_none() {
                closed = self.closed_by_end(at);
            }
            if closed {
                form.lines.1 = true;
                self.branch(kw.span, word)?
            } else {
                let below = matches!(self.raw(), Tok::Newline);
                self.skip_newlines();
                let e = self.branch_on_line(action)?;
                if !action && self.at_assignment() {
                    return Err(self.assignment_in_value(kw.span));
                }
                if below {
                    self.layout.open_if = Some(e.span.end);
                }
                e
            }
        };
        if closed && chain.is_none() && !matches!(self.raw(), Tok::End) {
            return Err(self.unexpected(t!("`end`", "`end`")));
        }
        form.end = chain.is_none() && self.eat_if_end(closed, at);
        self.layout.ifs.insert(kw.span.start, form);
        let span = kw.span.to(if form.end { self.last } else { else_branch.span });
        if unless {
            crate::removed::note(unless_removed(kw.span, &cond));
        }
        let (yes, no) = if unless { (else_branch, then_branch) } else { (then_branch, else_branch) };
        Ok(Expr::new(ExprKind::If(Box::new(cond), Box::new(yes), Box::new(no)), span))
    }

    /// A branch written after `then`, `else` or `->`, without `end`. When
    /// nothing uses its value (`gives`), it may give a value to a name:
    /// `if x > max then max = x`, `Some(v) -> total += v`.
    fn branch_on_line(&mut self, gives: bool) -> Fallible<Expr> {
        let e = self.result()?;
        if !gives || !self.at_assignment() {
            return Ok(e);
        }
        let start = e.span;
        let s = self.assignment(e)?;
        Ok(Expr::new(ExprKind::Block(vec![s]), start.to(self.last)))
    }

    /// `break` or `continue` where a statement or a result starts, in a loop
    /// (a word like any other elsewhere, see `jump_names`).
    fn jump(&mut self) -> Fallible<Option<Expr>> {
        self.skip_soft();
        let tok = self.toks[self.pos].clone();
        let Tok::Ident(s) = tok.tok else { return Ok(None) };
        if !is_jump(s) || self.jump_names.contains(&s) {
            return Ok(None);
        }
        let next = self.toks.get(self.pos + 1).cloned();
        let ends = matches!(
            next.as_ref().map(|t| &t.tok),
            None | Some(Tok::Newline | Tok::Eof | Tok::End | Tok::Else | Tok::RParen | Tok::RBracket | Tok::RBrace | Tok::Comma)
        );
        if ends {
            self.advance();
            let kind = if &*s.name() == "break" { ExprKind::Break } else { ExprKind::Continue };
            return Ok(Some(Expr::new(kind, tok.span)));
        }
        let next = next.expect("a token");
        // `break(...)`, `break.x`: the name of something of another file, perhaps.
        if !starts_expression(&next.tok) && !matches!(next.tok, Tok::If | Tok::Not | Tok::Minus | Tok::Match)
            || matches!(next.tok, Tok::LParen | Tok::LBracket)
        {
            return Ok(None);
        }
        let mut d = jump_alone(s, next.span).label(t!("nothing can follow `{s}`", "rien ne peut suivre `{s}`"));
        // `break if x > 3`, as in Ruby.
        let line = self.toks[self.pos..].iter().take_while(|t| !matches!(t.tok, Tok::Newline | Tok::Eof)).last().map(|t| t.span);
        let test = line
            .filter(|_| next.tok == Tok::If)
            .and_then(|last| written(Span::new(next.span.file, next.span.end as usize, last.end as usize)));
        d = match (&next.tok, test) {
            (Tok::If, Some(test)) if !self.toks[self.pos..].iter().take_while(|t| t.tok != Tok::Newline).any(|t| t.tok == Tok::Then) => {
                let last = line.expect("a line");
                let all = Span::new(tok.span.file, tok.span.start as usize, last.end as usize);
                d.help(t!("write the condition first: `if {test} then {s}`", "écrivez d'abord la condition : `if {test} then {s}`"))
                    .fix(Fix::replace(all, format!("if {test} then {s}"), true))
            }
            (Tok::If, _) => {
                d.help(t!("write the condition first: `if x > 3 then {s}`", "écrivez d'abord la condition : `if x > 3 then {s}`"))
            }
            _ => d.help(t!(
                "to keep a value, give it to a name first, then write `{s}` alone on its line; to give the result of a function, use `return value`",
                "pour garder une valeur, donnez-la d'abord à un nom, puis écrivez `{s}` seul sur sa ligne ; pour donner le résultat d'une fonction, utilisez `return valeur`"
            )),
        };
        Err(d.boxed())
    }

    fn at_assignment(&self) -> bool {
        matches!(self.raw(), Tok::Eq | Tok::PlusEq | Tok::MinusEq | Tok::StarEq | Tok::SlashEq)
    }

    /// `y = if c then x = 1 else x = 2`: the value of the `if` is used, and
    /// its branches give none.
    fn assignment_in_value(&mut self, kw: Span) -> Box<Diagnostic> {
        Diagnostic::error(
            "E019",
            t!(
                "a branch of this `if` gives a value to a name, but the value of the `if` is used",
                "une branche de ce `if` donne une valeur à un nom, alors que la valeur du `if` est utilisée"
            ),
        )
        .at(self.toks[self.pos].span)
        .label(t!("write a value here", "écrivez une valeur ici"))
        .secondary(kw, t!("the value of this `if` is used", "la valeur de ce `if` est utilisée"))
        .help(t!(
            "give the value of the `if` to the name:\n  x = if ready then 1 else 2\nor write the `if` alone on its line:\n  if ready then x = 1 else x = 2",
            "donnez la valeur du `if` au nom :\n  x = if ok then 1 else 2\nou écrivez le `if` seul sur sa ligne :\n  if ok then x = 1 else x = 2"
        ))
        .boxed()
    }

    /// The error of an `if` whose value is used, without its `else`.
    fn no_else(&mut self, kw: Span, on_lines: bool) -> Box<Diagnostic> {
        let comma = self.after_command();
        let next = self.past_newlines().clone();
        let at = {
            let mut i = self.pos;
            while matches!(self.toks[i].tok, Tok::Newline) {
                i += 1;
            }
            self.toks[i].span
        };
        let mut d = Diagnostic::error("E019", t!("this `if` has no `else`", "ce `if` n'a pas de `else`"))
            .at(kw)
            .label(match &next {
                Tok::Reserved(s) if matches!(&*s.name(), "elif" | "elsif") => {
                    t!("its next case is not read", "son cas suivant n'est pas lu")
                }
                _ => t!("its value is used: it needs both cases", "sa valeur est utilisée : il lui faut les deux cas"),
            })
            .secondary(at, t!("expected `else` here", "`else` attendu ici"));
        match next {
            Tok::Reserved(s) if matches!(&*s.name(), "elif" | "elsif") => {
                d = d.help(t!("write `else if`", "écrivez `else if`"));
            }
            Tok::Eof => d = d.incomplete(),
            _ => {}
        }
        d = d.help(t!(
            "to give a value, `if` needs both cases:\n  if age >= 18 then \"adult\" else \"minor\"",
            "pour donner une valeur, `if` a besoin des deux cas :\n  if age >= 18 then \"majeur\" else \"mineur\""
        ));
        if comma {
            d = d.help(commas_help());
        } else if on_lines && !matches!(next, Tok::RParen) {
            d = d.help(t!(
                "on several lines, an `if` is closed by `end`:\n  if age >= 18 then\n    print(\"adult\")\n  end",
                "sur plusieurs lignes, un `if` est fermé par `end` :\n  if age >= 18 then\n    print(\"majeur\")\n  end"
            ));
        }
        d.boxed()
    }

    /// The lines of a branch, up to `else` or `end` (left to read). A single
    /// expression is itself, as in a branch without `end`.
    fn branch(&mut self, opener: Span, what: &str) -> Fallible<Expr> {
        self.deeper(|p| {
            let start = p.toks[p.pos].span;
            let mut stmts = p.nested(true, |p| {
                let mut stmts = Vec::new();
                loop {
                    p.skip_newlines();
                    match p.raw() {
                        Tok::Else | Tok::End => return Ok(stmts),
                        Tok::Eof => return Err(missing_end(p.toks[p.pos].span, opener, what)),
                        // `elif`: said by the `if`.
                        Tok::Reserved(s) if matches!(&*s.name(), "elif" | "elsif") => return Ok(stmts),
                        _ => {}
                    }
                    let s = p.stmt()?;
                    if !matches!(p.raw(), Tok::Else) {
                        p.stmt_end(Some(&s))?;
                    }
                    push_stmt(&mut stmts, s)?;
                }
            })?;
            if matches!(stmts.as_slice(), [Stmt::Expr(_)]) {
                let Some(Stmt::Expr(e)) = stmts.pop() else { unreachable!("one expression") };
                return Ok(e);
            }
            Ok(Expr::new(ExprKind::Block(stmts), start.to(p.last)))
        })
    }

    /// Is the `if` at `at`, whose branch starts on a new line, closed by an
    /// `end`? See [`IfEnds`].
    fn closed_by_end(&self, at: usize) -> bool {
        match self.if_ends {
            IfEnds::None => false,
            IfEnds::All => true,
            IfEnds::Indented | IfEnds::Unfinished => {
                let Some(&lexer::Place { column, indent, .. }) = self.places.get(at) else { return false };
                // `x = if ready then` may have its `end` under `x` or under `if`:
                // there only when every line before it is further right.
                let mut under_if = true;
                // `else do`, `else match x`, `|> each(fn(x)`: what such a line
                // opens is closed first.
                let mut open = 0;
                for (i, (t, p)) in self.toks.iter().zip(self.places.iter()).enumerate().skip(self.pos) {
                    if !p.first && t.tok != Tok::Eof {
                        continue;
                    }
                    let here = p.column == indent || under_if && p.column == column;
                    match t.tok {
                        Tok::Eof => return self.if_ends == IfEnds::Unfinished,
                        Tok::End if here && open == 0 => return true,
                        Tok::End if here => open -= 1,
                        _ if p.column < indent => return false,
                        Tok::Else if here => open += self.left_open(i),
                        _ if p.column == indent && !is_continuation(&t.tok) => return false,
                        _ if p.column == indent => open += self.left_open(i),
                        _ => under_if &= p.column > column,
                    }
                }
                false
            }
        }
    }

    /// How many blocks does the line that starts at the token `i` leave open?
    fn left_open(&self, i: usize) -> usize {
        let line: Vec<&Tok> = self.toks[i..].iter().map(|t| &t.tok).take_while(|t| !matches!(t, Tok::Newline | Tok::Eof)).collect();
        // `fn(x)` at the end of the line: its body is on the next ones.
        let body = line.last() == Some(&&Tok::RParen) && body_below(&line);
        let opened = line.iter().filter(|t| matches!(t, Tok::Do | Tok::Match)).count() + usize::from(body);
        opened.saturating_sub(line.iter().filter(|t| ***t == Tok::End).count())
    }

    /// Reads the `end` of the `if` at `at`: always when its branches hold
    /// lines; on one line, `if ready then go() end`, only when no `do` or
    /// `match` of this line needs it.
    fn eat_if_end(&mut self, closed: bool, at: usize) -> bool {
        // (Between brackets, new lines are already read.)
        if !matches!(self.raw(), Tok::End) || !closed && matches!(self.toks[self.pos - 1].tok, Tok::Newline) {
            return false;
        }
        let mine = closed
            || match self.if_ends {
                IfEnds::None => false,
                IfEnds::All => true,
                IfEnds::Indented | IfEnds::Unfinished => {
                    let opens = |t: &&Token| matches!(t.tok, Tok::Do | Tok::Match);
                    let ends = |t: &&Token| t.tok == Tok::End;
                    let first = (0..=at).rev().find(|&i| self.places.get(i).is_some_and(|p| p.first)).unwrap_or(at);
                    let before = &self.toks[first..at];
                    let after: Vec<&Token> = self.toks[self.pos..].iter().take_while(|t| t.tok != Tok::Newline).collect();
                    let needed = before.iter().filter(opens).count().saturating_sub(before.iter().filter(ends).count());
                    let left = after.iter().copied().filter(|t| ends(t)).count();
                    left > needed + after.iter().copied().filter(|t| opens(t)).count()
                }
            };
        if mine {
            self.advance();
        }
        mine
    }

    /// May the `else` on a line below belong to the `if` at `at`, whose branch
    /// is one expression? Not when it is less indented: it is then the `else`
    /// of an `if` around it.
    fn else_is_mine(&self, at: usize) -> bool {
        if self.if_ends == IfEnds::None || matches!(self.raw(), Tok::Else) {
            return true;
        }
        let next = (self.pos..self.toks.len()).find(|&i| self.toks[i].tok != Tok::Newline);
        match (self.places.get(at), next.and_then(|i| self.places.get(i))) {
            (Some(me), Some(other)) => other.column >= me.indent,
            _ => true,
        }
    }

    /// `for x in xs do ... end`: the same as `each(xs fn(x) ... end)`. The
    /// names are patterns, as the parameters of a block (`for [i x] in
    /// enumerate(xs) do`), two for a dict (`for key value in ages do`). `in`
    /// is a word like any other elsewhere: only here does it end the names.
    fn for_expr(&mut self) -> Fallible<Expr> {
        let kw = self.advance();
        let shape = || {
            t!(
                "a `for` loop is written:\n  for x in list do\n    print(x)\n  end",
                "une boucle `for` s'écrit :\n  for x in liste do\n    print(x)\n  end"
            )
        };
        let mut params = Vec::new();
        let first = self.pos;
        loop {
            match self.peek() {
                Tok::Ident(s) if &*s.name() == "in" && !params.is_empty() => break,
                Tok::Ident(_) | Tok::Ctor(_) | Tok::LBracket | Tok::LBrace | Tok::LParen => {
                    let paren = params.is_empty() && matches!(self.peek(), Tok::LParen);
                    let param = self.deeper(|p| p.pattern_atom()).map_err(|mut d| {
                        let meant =
                            if paren && first + 2 < self.toks.len() { mistakes::for_help(&self.toks, first, first + 2) } else { None };
                        if let Some((help, _)) = meant {
                            d.helps = vec![help];
                        } else if paren {
                            d.helps.push(t!(
                                "a `for` loop needs no parentheses or braces: `for x in list do ... end`",
                                "une boucle `for` n'a besoin ni de parenthèses ni d'accolades : `for x in liste do ... end`"
                            ));
                        }
                        d
                    })?;
                    params.push(self.typed(param)?);
                }
                _ => {
                    let what = if params.is_empty() { t!("a name after `for`", "un nom après `for`") } else { t!("`in`", "`in`") };
                    let mut d = self.unexpected(what);
                    d.helps.clear();
                    let here = self.pos;
                    match mistakes::for_help(&self.toks, first, here) {
                        Some((help, fix)) if here > first => {
                            d.helps.push(help);
                            d.fixes.extend(fix);
                        }
                        _ => d.helps.push(shape()),
                    }
                    return Err(d);
                }
            }
        }
        let head = kw.span.to(self.last);
        self.advance();
        let no_do = std::mem::replace(&mut self.no_do, true);
        let list = self.whole(|p| p.expr());
        self.no_do = no_do;
        let list = list?;
        if !matches!(self.raw(), Tok::Do) {
            let mut d = self.unexpected(t!("`do`", "`do`"));
            d.helps.clear();
            if let Some(d) = mistakes::comprehension(&self.toks, kw.span) {
                return Err(d);
            }
            if matches!(self.peek(), Tok::Colon | Tok::LBrace) {
                d.helps.push(t!(
                    "the body of a loop starts with `do` and ends with `end`, not with `:` or braces",
                    "le corps d'une boucle commence par `do` et finit par `end`, pas par `:` ni par des accolades"
                ));
            }
            d.helps.push(shape());
            mistakes::after_condition(&self.toks, self.pos, "do", &mut d);
            return Err(d);
        }
        self.advance();
        let stmts = self.loop_body(kw.span, "for")?;
        let span = kw.span.to(self.last);
        let body = Expr::new(ExprKind::Block(stmts), span);
        let arity = params.len();
        let def = FnDef {
            name: None,
            clauses: vec![Rc::new(Clause { params, defaults: Vec::new(), guard: None, body, span: head, ret: None })],
            arity,
            doc: None,
            span: kw.span,
            is_async: false,
        };
        let body = Expr::new(ExprKind::Lambda(Rc::new(def)), span);
        Ok(Expr::new(ExprKind::For(Box::new(list), Box::new(body)), span))
    }

    /// The body of a loop, after its `do`: the lines up to its `end`, or the
    /// statement that follows on the same line when the loop is written on
    /// one line (`for x in xs do print(x)`).
    fn loop_body(&mut self, opener: Span, what: &str) -> Fallible<Vec<Stmt>> {
        let one_line = self.on_one_line();
        self.layout.loops.insert(opener.start, one_line);
        if !one_line {
            return self.block(opener, what);
        }
        let s = self.deeper(|p| p.nested(true, |p| p.stmt()))?;
        let mut stmts = Vec::new();
        push_stmt(&mut stmts, s)?;
        Ok(stmts)
    }

    /// Is the loop being read written on one line, without `end`? Its body
    /// starts right after `do`, and the line has no `end` for it: the loop
    /// is then this one statement (`for x in xs do print(x)`).
    fn on_one_line(&self) -> bool {
        if matches!(self.raw(), Tok::Newline | Tok::Eof | Tok::End) {
            return false;
        }
        // Brackets and blocks opened after `do`: their lines are part of the statement.
        let (mut brackets, mut blocks) = (0usize, 0usize);
        for (t, p) in self.toks.iter().zip(self.places.iter()).skip(self.pos) {
            if p.first && brackets == 0 && blocks == 0 {
                return true;
            }
            match t.tok {
                Tok::Eof => return true,
                Tok::LParen | Tok::LBracket | Tok::LBrace => brackets += 1,
                // The bracket around the loop closes: the loop ends there.
                Tok::RParen | Tok::RBracket | Tok::RBrace if brackets == 0 => return true,
                Tok::RParen | Tok::RBracket | Tok::RBrace => brackets -= 1,
                Tok::Do | Tok::Match if brackets == 0 => blocks += 1,
                // An `end` on the line of the loop closes it.
                Tok::End if brackets == 0 && blocks == 0 => return false,
                Tok::End if brackets == 0 => blocks -= 1,
                _ => {}
            }
        }
        true
    }

    fn while_expr(&mut self) -> Fallible<Expr> {
        let kw = self.advance();
        let shape = || {
            t!(
                "a `while` loop is written:\n  while i < 10 do\n    i += 1\n  end",
                "une boucle `while` s'écrit :\n  while i < 10 do\n    i += 1\n  end"
            )
        };
        let no_do = std::mem::replace(&mut self.no_do, true);
        let cond = self.whole(|p| p.expr());
        self.no_do = no_do;
        let cond = cond.map_err(|mut d| {
            if d.code == "E001" && !d.incomplete {
                d.helps.push(shape());
            }
            d
        })?;
        if !matches!(self.raw(), Tok::Do) {
            let mut d = self.unexpected(t!("`do`", "`do`"));
            d.helps.clear();
            if matches!(self.peek(), Tok::Colon | Tok::LBrace) {
                d.helps.push(t!(
                    "the body of a loop starts with `do` and ends with `end`, not with `:` or braces",
                    "le corps d'une boucle commence par `do` et finit par `end`, pas par `:` ni par des accolades"
                ));
            }
            d.helps.push(shape());
            mistakes::after_condition(&self.toks, self.pos, "do", &mut d);
            return Err(d);
        }
        self.advance();
        let stmts = self.loop_body(kw.span, "while")?;
        let span = kw.span.to(self.last);
        let body = Expr::new(ExprKind::Block(stmts), span);
        Ok(Expr::new(ExprKind::While(Box::new(cond), Box::new(body)), span))
    }

    /// `return value`, or `return` alone at the end of a line.
    fn return_expr(&mut self) -> Fallible<Expr> {
        let kw = self.advance();
        let alone =
            matches!(self.raw(), Tok::Newline | Tok::Eof | Tok::End | Tok::Else | Tok::RParen | Tok::RBracket | Tok::RBrace | Tok::Comma);
        let value = if alone { Expr::new(ExprKind::Unit, Span { start: kw.span.end, ..kw.span }) } else { self.expr()? };
        let span = kw.span.to(self.last);
        Ok(Expr::new(ExprKind::Return(Box::new(value)), span))
    }

    fn match_expr(&mut self) -> Fallible<Expr> {
        let kw = self.advance();
        // New lines are significant while reading the subject, even inside brackets:
        // the cases must start on a new line.
        let subject = self.nested(true, |p| p.expr())?;
        if !matches!(self.raw(), Tok::Newline) {
            let mut d = self.unexpected(t!("a new line", "une nouvelle ligne"));
            d.helps.push(t!(
                "write each case on its own line, then `end`:\n  match x\n    0 -> \"zero\"\n    _ -> \"other\"\n  end",
                "écrivez chaque cas sur sa propre ligne, puis `end` :\n  match x\n    0 -> \"zéro\"\n    _ -> \"autre\"\n  end"
            ));
            return Err(d);
        }
        let arms = self.nested(true, |p| {
            let mut arms = Vec::new();
            // The column of the pattern of the previous case, and whether
            // its result started on the line after `->`.
            let mut previous: Option<(usize, bool)> = None;
            loop {
                p.skip_newlines();
                match p.raw() {
                    Tok::End => {
                        p.advance();
                        break;
                    }
                    Tok::Eof => return Err(missing_end(p.toks[p.pos].span, kw.span, "match")),
                    Tok::Bar => {
                        let t = p.advance();
                        return Err(Diagnostic::error(
                            "E001",
                            t!("no `|` is needed before a case", "aucun `|` n'est nécessaire avant un cas"),
                        )
                        .at(t.span)
                        .help(t!("write each case as `pattern -> result`", "écrivez chaque cas sous la forme `motif -> résultat`"))
                        .boxed());
                    }
                    _ => {}
                }
                let column = column_of(p.toks[p.pos].span);
                // A line indented under the previous case, read as a case: the
                // second line of a result written on several lines.
                let deeper = previous.is_some_and(|(c, _)| column > c);
                let pat = p.pattern().map_err(|d| if deeper { multi_line_case(d) } else { d })?;
                let guard = if p.eat(&Tok::If) { Some(p.expr()?) } else { None };
                if !p.eat(&Tok::Arrow) {
                    let mut d = p.unexpected(t!("`->`", "`->`"));
                    if deeper {
                        return Err(multi_line_case(d));
                    }
                    d.helps.push(t!("each case is written `pattern -> result`", "chaque cas s'écrit `motif -> résultat`"));
                    return Err(d);
                }
                let arrow_line = line_of(p.last);
                p.skip_newlines();
                let next_line = line_of(p.toks[p.pos].span) > arrow_line;
                let body = p.branch_on_line(true)?;
                arms.push(Arm { pat, guard, body });
                previous = Some((column, next_line));
                match p.raw() {
                    Tok::Newline | Tok::End => {}
                    Tok::Eof => return Err(missing_end(p.toks[p.pos].span, kw.span, "match")),
                    _ => {
                        let comma = p.after_command();
                        let d = p.unexpected(t!("a new line", "une nouvelle ligne"));
                        if next_line {
                            return Err(multi_line_case(d));
                        }
                        let mut d = d;
                        if !comma {
                            d.helps.push(t!("put each case on its own line", "mettez chaque cas sur sa propre ligne"));
                        }
                        return Err(d);
                    }
                }
            }
            Ok(arms)
        })?;
        if arms.is_empty() {
            return Err(Diagnostic::error("E001", t!("a `match` needs at least one case", "un `match` doit avoir au moins un cas"))
                .at(kw.span)
                .boxed());
        }
        let span = kw.span.to(self.last);
        Ok(Expr::new(ExprKind::Match(Box::new(subject), arms), span))
    }

    // ----- patterns ----------------------------------------------------

    fn pattern(&mut self) -> Fallible<Pattern> {
        self.deeper(|p| p.pattern_inner())
    }

    fn pattern_inner(&mut self) -> Fallible<Pattern> {
        let first = self.pattern_part()?;
        if !matches!(self.peek(), Tok::Bar) {
            return Ok(first);
        }
        let mut span = first.span;
        let mut alts = vec![first];
        while self.eat(&Tok::Bar) {
            let p = self.pattern_part()?;
            span = span.to(p.span);
            alts.push(p);
        }
        Ok(Pattern::new(PatKind::Or(alts), span))
    }

    /// A pattern, a range of numbers `1..9`, or a text that starts with a
    /// text, `"Mr " + name`.
    fn pattern_part(&mut self) -> Fallible<Pattern> {
        let first = self.pattern_atom()?;
        self.peek();
        // `[first ..rest]`: a list pattern without commas, not a range (only a
        // number can start one, and end it: `[1 ..rest]` is not a range).
        let rest = matches!(self.raw(), Tok::DotDot)
            && (range_bound(&first).is_err() || self.toks[self.pos].span.start > first.span.end)
            && self.toks.get(self.pos + 1).is_some_and(|n| {
                matches!(n.tok, Tok::RBracket | Tok::Comma)
                    || (matches!(n.tok, Tok::Ident(_)) && n.span.start == self.toks[self.pos].span.end)
            });
        if rest {
            return Ok(first);
        }
        match self.peek() {
            Tok::DotDot => {
                self.advance();
                let lo = range_bound(&first)?;
                let second = match self.peek() {
                    Tok::Int(_) | Tok::Big(_) | Tok::Float(_) | Tok::Minus => self.pattern_atom()?,
                    _ => {
                        let mut d = self.unexpected(t!("a number after `..`", "un nombre après `..`"));
                        d.helps.push(range_help());
                        return Err(d);
                    }
                };
                let hi = range_bound(&second)?;
                Ok(Pattern::new(PatKind::Range(lo, hi), first.span.to(second.span)))
            }
            Tok::Plus => {
                let plus = self.advance();
                let PatKind::Text(start) = first.kind else {
                    return Err(Diagnostic::error(
                        "E001",
                        t!("only a text can come before `+` in a pattern", "seul un texte peut venir avant `+` dans un motif"),
                    )
                    .at(first.span.to(plus.span))
                    .help(prefix_help())
                    .help(t!(
                        "to look at the end of a text, use a guard: `s if ends_with(s \"!\") -> ...`",
                        "pour regarder la fin d'un texte, utilisez une condition : `s if ends_with(s \"!\") -> ...`"
                    ))
                    .boxed());
                };
                let rest = self.pattern_atom()?;
                if !matches!(rest.kind, PatKind::Bind(_) | PatKind::Wildcard) {
                    return Err(Diagnostic::error(
                        "E001",
                        t!("after `+`, a pattern takes a name or `_`", "après `+`, un motif prend un nom ou `_`"),
                    )
                    .at(rest.span)
                    .help(prefix_help())
                    .boxed());
                }
                let span = first.span.to(rest.span);
                Ok(Pattern::new(PatKind::Prefix(start, Box::new(rest)), span))
            }
            _ => Ok(first),
        }
    }

    fn pattern_atom(&mut self) -> Fallible<Pattern> {
        let tok = self.peek_token();
        let span = tok.span;
        let kind = match tok.tok {
            // `geo.Circle(r)`: a constructor of the file used as `geo`.
            Tok::Ident(m)
                if matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Dot))
                    && matches!(self.toks.get(self.pos + 2).map(|t| &t.tok), Some(Tok::Ctor(_))) =>
            {
                self.advance();
                self.advance();
                let c = self.advance();
                let Tok::Ctor(c) = c.tok else { unreachable!() };
                let s = Sym::new(&format!("{m}.{c}"));
                if matches!(self.raw(), Tok::LParen) {
                    self.advance();
                    let args = self.comma_list(&Tok::RParen, |p| p.pattern())?;
                    return Ok(Pattern::new(PatKind::Ctor(s, args), span.to(self.last)));
                }
                return Ok(Pattern::new(PatKind::Ctor(s, Vec::new()), span.to(self.last)));
            }
            Tok::Ident(s) => {
                self.advance();
                if &*s.name() == "_" {
                    PatKind::Wildcard
                } else {
                    PatKind::Bind(s)
                }
            }
            Tok::Ctor(s) => {
                self.advance();
                if matches!(self.raw(), Tok::LParen) {
                    self.advance();
                    let args = self.comma_list(&Tok::RParen, |p| p.pattern())?;
                    return Ok(Pattern::new(PatKind::Ctor(s, args), span.to(self.last)));
                }
                PatKind::Ctor(s, Vec::new())
            }
            Tok::Int(n) => {
                self.advance();
                PatKind::Int(n)
            }
            Tok::Big(n) => {
                self.advance();
                PatKind::Big(n)
            }
            Tok::Float(f) => {
                self.advance();
                PatKind::Float(f)
            }
            Tok::Minus => {
                self.advance();
                let t = self.advance();
                let kind = match t.tok {
                    Tok::Int(n) => PatKind::Int(-n),
                    Tok::Big(n) => match negated(ExprKind::Big(n)) {
                        ExprKind::Int(n) => PatKind::Int(n),
                        ExprKind::Big(n) => PatKind::Big(n),
                        _ => unreachable!(),
                    },
                    Tok::Float(f) => PatKind::Float(-f),
                    _ => return Err(self.unexpected_token(&t, t!("a number", "un nombre"))),
                };
                return Ok(Pattern::new(kind, span.to(t.span)));
            }
            Tok::True | Tok::False => {
                self.advance();
                PatKind::Bool(tok.tok == Tok::True)
            }
            Tok::Symbol(s) => {
                self.advance();
                PatKind::Symbol(s)
            }
            Tok::Str(parts) => {
                self.advance();
                if !parts.iter().all(|p| matches!(p, StrPart::Lit(_))) {
                    return Err(Diagnostic::error("E001", template_in_pattern())
                        .at(span)
                        .help(t!(
                            "use a guard instead: `s if s == \"...\" -> ...`",
                            "utilisez plutôt une condition : `s if s == \"...\" -> ...`"
                        ))
                        .boxed());
                }
                PatKind::Text(Rc::from(parts.iter().map(|p| if let StrPart::Lit(s) = p { s.as_str() } else { "" }).collect::<String>()))
            }
            Tok::LParen => {
                self.advance();
                return self.nested(false, |p| {
                    if p.eat(&Tok::RParen) {
                        return Ok(Pattern::new(PatKind::Unit, span.to(p.last)));
                    }
                    let inner = p.pattern()?;
                    if !p.eat(&Tok::RParen) {
                        return Err(p.unexpected(t!("`)`", "`)`")));
                    }
                    Ok(inner)
                });
            }
            Tok::LBracket => {
                self.advance();
                return self.nested(false, |p| {
                    let mut elems = Vec::new();
                    let mut rest = None;
                    let start = p.next_offset();
                    let mut seps = Vec::new();
                    loop {
                        if matches!(p.peek(), Tok::RBracket) {
                            break;
                        }
                        if p.eat(&Tok::DotDot) {
                            let name = match p.peek_token().tok {
                                Tok::Ident(s) => {
                                    let t = p.advance();
                                    if &*s.name() == "_" {
                                        None
                                    } else {
                                        Some((s, t.span))
                                    }
                                }
                                _ => None,
                            };
                            rest = Some(name);
                            if matches!(p.peek(), Tok::Comma) {
                                let comma = p.advance();
                                seps.push(Sep { comma: Some(comma.span.start), joins: false, absorbs: false, trailing: true });
                            }
                            if !matches!(p.peek(), Tok::RBracket) {
                                let mut d = p.unexpected(t!("`]`", "`]`"));
                                d.helps.push(t!(
                                    "`..rest` must be the last element: `[first ..rest]`",
                                    "`..reste` doit être le dernier élément : `[premier ..reste]`"
                                ));
                                return Err(d);
                            }
                            break;
                        }
                        let elem = p.pattern()?;
                        // `[1, ..9]` without its comma is the range `1..9`.
                        let joins = |p: &mut Self, elem: &Pattern| match p.peek() {
                            Tok::LParen => true,
                            Tok::DotDot => range_bound(elem).is_ok(),
                            _ => false,
                        };
                        if matches!(p.peek(), Tok::Comma) {
                            let comma = p.advance();
                            let trailing = matches!(p.peek(), Tok::RBracket);
                            seps.push(Sep { comma: Some(comma.span.start), joins: joins(p, &elem), absorbs: false, trailing });
                            elems.push(elem);
                            continue;
                        }
                        // `[first second ..rest]`: the elements without commas.
                        if starts_element(p.peek()) {
                            p.layout.implied.push(p.last.end);
                            seps.push(Sep { comma: None, joins: joins(p, &elem), absorbs: false, trailing: false });
                            elems.push(elem);
                            continue;
                        }
                        elems.push(elem);
                        break;
                    }
                    if !p.eat(&Tok::RBracket) {
                        return Err(p.unexpected(t!("`,` or `]`", "`,` ou `]`")));
                    }
                    p.push_bracket(start, false, seps);
                    Ok(Pattern::new(PatKind::List(elems, rest), span.to(p.last)))
                });
            }
            Tok::LBrace => {
                self.advance();
                let fields = self.comma_list(&Tok::RBrace, |p| {
                    if p.eat(&Tok::DotDot) {
                        if let Tok::Ident(_) = p.peek() {
                            let name = p.peek_token();
                            return Err(p.named_record_rest(name.span));
                        }
                        return Ok(None);
                    }
                    let t = p.advance();
                    let Some(key) = field_key(&t.tok) else {
                        return Err(p.unexpected_token(&t, t!("a field name", "un nom de champ")));
                    };
                    if p.eat(&Tok::Colon) {
                        return Ok(Some((key, p.pattern()?)));
                    }
                    match t.tok {
                        Tok::Ident(s) => Ok(Some((key, Pattern::new(PatKind::Bind(s), t.span)))),
                        Tok::Reserved(s) => Err(p.reserved_error(s, t.span)),
                        _ => Err(p.unexpected(t!("`:` and a pattern", "`:` et un motif"))),
                    }
                })?;
                return Ok(Pattern::new(PatKind::Record(fields.into_iter().flatten().collect()), span.to(self.last)));
            }
            Tok::Reserved(s) => return Err(self.reserved_error(s, span)),
            _ => {
                let mut d = self.unexpected(t!("a pattern", "un motif"));
                d.helps.push(t!(
                    "patterns look like: `x`, `_`, `0`, `\"text\"`, `:ok`, `Some(x)`, `[first ..rest]`, `{{name}}`",
                    "les motifs ressemblent à : `x`, `_`, `0`, `\"texte\"`, `:ok`, `Some(x)`, `[premier ..reste]`, `{{nom}}`"
                ));
                return Err(d);
            }
        };
        Ok(Pattern::new(kind, span))
    }
}

/// The name of a field in a record or a record pattern: a name, a keyword
/// (`type`, `class`...), or a text (`"full name"`).
fn field_key(tok: &Tok) -> Option<Rc<str>> {
    match tok {
        Tok::Ident(s) | Tok::Ctor(s) | Tok::Reserved(s) => Some(s.name()),
        Tok::Str(parts) if parts.iter().all(|p| matches!(p, StrPart::Lit(_))) => {
            Some(Rc::from(parts.iter().map(|p| if let StrPart::Lit(s) = p { s.as_str() } else { "" }).collect::<String>()))
        }
        other => lexer::keyword_text(other).map(Rc::from),
    }
}

/// `-n` for a whole number written in the code: `-9223372036854775808` is
/// the smallest `Int`, and the opposite of a larger number may fit in one.
fn negated(kind: ExprKind) -> ExprKind {
    let n = match kind {
        ExprKind::Int(n) => match n.checked_neg() {
            Some(m) => return ExprKind::Int(m),
            None => BigInt::from_i64(n),
        },
        ExprKind::Big(n) => (*n).clone(),
        other => return other,
    };
    let n = n.neg();
    match n.to_i64() {
        Some(m) => ExprKind::Int(m),
        None => ExprKind::Big(Rc::new(n)),
    }
}

/// `call(args)` followed by a block: the block is its last argument.
/// `unless c then a else b`, removed in Rythme 3.0: `if not c then a else b`.
fn unless_removed(kw: Span, cond: &Expr) -> Diagnostic {
    // `not` takes the whole comparison after it (`not a == b`), but not `and` or `or`.
    let alone = !matches!(cond.kind, ExprKind::Binary(BinOp::And | BinOp::Or, ..) | ExprKind::If(..) | ExprKind::Match(..));
    let mut edits = vec![(kw, "if not".to_string())];
    if !alone {
        edits.push((Span::new(cond.span.file, cond.span.start as usize, cond.span.start as usize), "(".to_string()));
        edits.push((Span::new(cond.span.file, cond.span.end as usize, cond.span.end as usize), ")".to_string()));
    }
    crate::removed::error(
        kw,
        t!("`unless` was removed in Rythme 3.0", "`unless` a été retiré dans Rythme 3.0"),
        t!("write `if not`", "écrivez `if not`"),
        t!(
            "write the opposite with `not`: `if not ready then \"wait\" else \"go\"`",
            "écrivez le contraire avec `not` : `if not pret then \"attendre\" else \"partir\"`"
        ),
    )
    .fix(Fix { title: t!("Replace with `if not`", "Remplacer par `if not`"), edits, safe: true })
}

/// A call without parentheses (`print "hi"`, `print x y`), removed in
/// Rythme 3.0: `print("hi")`.
fn command_removed(callee: &Expr, first: Span, last: Span) -> Diagnostic {
    let name = match &callee.kind {
        ExprKind::Var(s) => s.name().to_string(),
        _ => "f".to_string(),
    };
    let file = callee.span.file;
    let edits = vec![
        (Span::new(file, callee.span.end as usize, first.start as usize), "(".to_string()),
        (Span::new(file, last.end as usize, last.end as usize), ")".to_string()),
    ];
    crate::removed::error(
        callee.span,
        t!("a call without parentheses was removed in Rythme 3.0", "un appel sans parenthèses a été retiré dans Rythme 3.0"),
        t!("write `{name}(...)`", "écrivez `{name}(...)`"),
        t!(
            "a call always puts its arguments between parentheses: `print(\"Hello\")`, `print(x y)`",
            "un appel met toujours ses arguments entre parenthèses : `print(\"Bonjour\")`, `print(x y)`"
        ),
    )
    .fix(Fix { title: t!("Write `{name}(...)`", "Écrire `{name}(...)`"), edits, safe: true })
}

/// A block given to a call (`xs.map do |x| x * 2 end`, `{ |x| ... }`),
/// removed in Rythme 3.0: the same function written `fn(x) = x * 2`, inside
/// the parentheses of the call. A call without parentheses gets them first
/// (its own fix), then this one.
fn block_removed(call: &Expr, block: &Expr, command: bool) -> Diagnostic {
    let brace = crate::source::get(block.span.file).is_some_and(|f| f.text[block.span.start as usize..].starts_with('{'));
    let opener = Span::new(block.span.file, block.span.start as usize, block.span.start as usize + if brace { 1 } else { 2 });
    let (what, label) = if brace {
        (
            t!("a block `{{ |x| ... }}` was removed in Rythme 3.0", "un bloc `{{ |x| ... }}` a été retiré dans Rythme 3.0"),
            t!("a block", "un bloc"),
        )
    } else {
        (
            t!("a block `do |x| ... end` was removed in Rythme 3.0", "un bloc `do |x| ... end` a été retiré dans Rythme 3.0"),
            t!("a block", "un bloc"),
        )
    };
    let d = crate::removed::error(
        opener,
        what,
        label,
        t!(
            "give the function inside the parentheses of the call: `xs.map(fn(x) = x * 2)`",
            "donnez la fonction entre les parenthèses de l'appel : `xs.map(fn(x) = x * 2)`"
        ),
    );
    if command {
        return d;
    }
    match block_fix(call, block, brace) {
        Some(edits) => d.fix(Fix { title: t!("Write the block as `fn(...)`", "Écrire le bloc avec `fn(...)`"), edits, safe: true }),
        None => d,
    }
}

fn block_fix(call: &Expr, block: &Expr, brace: bool) -> Option<Vec<(Span, String)>> {
    let file = crate::source::get(block.span.file)?;
    let text = file.text.get(block.span.start as usize..block.span.end as usize)?;
    let inner = text.strip_prefix(if brace { "{" } else { "do" })?.trim_start_matches([' ', '\t']);
    let (params, rest) = if let Some(r) = inner.strip_prefix("||") {
        ("", r)
    } else if let Some(r) = inner.strip_prefix('|') {
        let close = r.find('|')?;
        (r[..close].trim(), &r[close + 1..])
    } else {
        // `db.transaction do ... end`: a function without parameters.
        ("", inner)
    };
    let body = rest.strip_suffix(if brace { "}" } else { "end" })?;
    let ExprKind::Lambda(def) = &block.kind else { return None };
    let one = matches!(&def.clauses[0].body.kind, ExprKind::Block(stmts) if matches!(stmts.as_slice(), [Stmt::Expr(_)]));
    let written = crate::fix::spaced(params);
    let function =
        if one && !body.trim().is_empty() { format!("fn({written}) = {}", body.trim()) } else { format!("fn({written}){body}end") };
    // `xs.each do |x| ... end` is the loop `for x in xs do ... end`.
    let each = |e: &Expr| matches!(&e.kind, ExprKind::Var(s) if &*s.name() == "each");
    let looped = match &call.kind {
        ExprKind::Method(recv, name, args, _) if &*name.name() == "each" && args.is_empty() => Some(&**recv),
        ExprKind::Field(recv, name, _) if &**name == "each" => Some(&**recv),
        ExprKind::Call(f, args) if each(f) && args.len() == 1 => Some(&args[0]),
        _ => None,
    };
    let names = params.split(',').map(str::trim).collect::<Vec<_>>().join(" ");
    let list = looped.and_then(|l| file.text.get(l.span.start as usize..l.span.end as usize));
    // Only a plain list: a chain (`xs.enumerate`) is first written with `|>`.
    let plain =
        |list: &str| !(names.is_empty() || params.contains(['[', '{', '(']) && params.contains(',') || list.contains(['.', '\n', '{']));
    if let Some(list) = list.filter(|l| plain(l)) {
        let body = if brace { format!(" {} end", body.trim()) } else { format!("{body}end") };
        let span = Span::new(block.span.file, call.span.start as usize, block.span.end as usize);
        return Some(vec![(span, format!("for {names} in {list} do{body}"))]);
    }
    let (span_end, call_end) = (block.span.end as usize, call.span.end as usize);
    let call_text = file.text.get(call.span.start as usize..call_end)?;
    let has_args = matches!(&call.kind, ExprKind::Call(_, a) | ExprKind::Method(_, _, a, _) if !a.is_empty());
    if call_text.ends_with(')') && matches!(call.kind, ExprKind::Call(..) | ExprKind::Method(..)) {
        let sep = match (has_args, call_text.contains(',')) {
            (false, _) => "",
            (true, false) => " ",
            (true, true) => ", ",
        };
        Some(vec![(Span::new(block.span.file, call_end - 1, span_end), format!("{sep}{function})"))])
    } else {
        Some(vec![(Span::new(block.span.file, call_end, span_end), format!("({function})"))])
    }
}

fn with_block(e: Expr, block: Expr) -> Expr {
    let span = e.span.to(block.span);
    let kind = match e.kind {
        ExprKind::Call(f, mut args) => {
            args.push(block);
            ExprKind::Call(f, args)
        }
        ExprKind::Method(recv, name, mut args, at) => {
            args.push(block);
            ExprKind::Method(recv, name, args, at)
        }
        // `xs.each do |x| ... end` is `xs.each(fn(x) = ...)`.
        ExprKind::Field(recv, name, at) => ExprKind::Method(recv, Sym::new(&name), vec![block], at),
        kind => ExprKind::Call(Box::new(Expr::new(kind, e.span)), vec![block]),
    };
    Expr::new(kind, span)
}

/// A number written in the code, `5` or `-2.5` (the parser folds the sign), as the bound of a range.
fn expr_num(e: &Expr) -> Option<Num> {
    match &e.kind {
        ExprKind::Int(n) => Some(Num::Int(*n)),
        ExprKind::Float(f) => Some(Num::Float(*f)),
        _ => None,
    }
}

/// A bound of a range pattern: a number written in the code.
fn range_bound(p: &Pattern) -> Fallible<Num> {
    match p.kind {
        PatKind::Int(n) => Ok(Num::Int(n)),
        PatKind::Float(f) => Ok(Num::Float(f)),
        PatKind::Big(_) => Err(Diagnostic::error(
            "E001",
            t!(
                "the ends of a range in a pattern are whole numbers of 64 bits at most",
                "les bouts d'un intervalle dans un motif sont des nombres entiers de 64 bits au plus"
            ),
        )
        .at(p.span)
        .label(t!("too large for a range", "trop grand pour un intervalle"))
        .help(t!(
            "compare with a guard instead: `n if n >= low and n <= high -> ...`; a range still matches large numbers between its ends, and a decimal end like `1.0e30` works too",
            "comparez plutôt avec une condition : `n if n >= bas and n <= haut -> ...` ; un intervalle accepte quand même les grands nombres entre ses bouts, et un bout décimal comme `1.0e30` marche aussi"
        ))
        .boxed()),
        _ => Err(Diagnostic::error(
            "E001",
            t!("a range in a pattern goes from a number to a number", "un intervalle dans un motif va d'un nombre à un nombre"),
        )
        .at(p.span)
        .label(t!("not a number", "pas un nombre"))
        .help(range_help())
        .boxed()),
    }
}

fn commas_help() -> String {
    t!(
        "the arguments of a call without parentheses follow its name, on its line: `print a b` (or `print a, b`)",
        "les arguments d'un appel sans parenthèses suivent son nom, sur sa ligne : `print a b` (ou `print a, b`)"
    )
}

fn range_help() -> String {
    t!(
        "write the numbers themselves, like `1..9` or `0.0..0.5`; to compare with names, use a guard: `n if n >= low and n <= high -> ...`",
        "écrivez les nombres eux-mêmes, comme `1..9` ou `0.0..0.5` ; pour comparer avec des noms, utilisez une condition : `n if n >= bas and n <= haut -> ...`"
    )
}

fn prefix_help() -> String {
    t!(
        "a text that starts with a text is written `\"Mr \" + name`: `name` is the rest of the text",
        "un texte qui commence par un texte s'écrit `\"M. \" + nom` : `nom` est le reste du texte"
    )
}

/// Is there an `=` outside of brackets between `from` and the end of the line?
fn eq_on_line(toks: &[Token], from: usize) -> bool {
    let mut depth = 0i32;
    for t in toks.iter().skip(from) {
        match t.tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
            Tok::Eq if depth <= 0 => return true,
            Tok::Newline | Tok::Eof => return false,
            _ => {}
        }
    }
    false
}

/// `x: 10` is how REBOL (and YAML) give a name its value; in Rythme the `:`
/// after a name starts its type, and the value comes after `=`.
fn set_word_help(mut d: Box<Diagnostic>, name: Sym, colon: Span) -> Box<Diagnostic> {
    d.helps.clear();
    d.helps.push(t!(
        "to give `{name}` a value, write `{name} = ...`: `{name}: value` is how REBOL writes it, but in Rythme a `:` after a name starts its type, as in `total: Int = 10`",
        "pour donner une valeur à `{name}`, écrivez `{name} = ...` : `{name}: valeur` est la façon de REBOL, mais en Rythme un `:` après un nom commence son type, comme dans `total: Int = 10`"
    ));
    d.fixes.push(crate::diagnostic::Fix::replace(colon, " =", true));
    d
}

fn type_help() -> String {
    t!(
        "a type is written like `Int`, `Text`, `List(Int)`, `[Int]`, `{{name: Text}}`, `fn(Int) -> Int` or `Shape`; see `rythme help types`",
        "un type s'écrit comme `Int`, `Text`, `List(Int)`, `[Int]`, `{{nom: Text}}`, `fn(Int) -> Int` ou `Forme` ; voir `rythme help types`"
    )
}

fn type_params_help() -> String {
    t!(
        "the parameters of a type are type variables, one lowercase letter each: `type Box(a) = Box(value: a)`",
        "les paramètres d'un type sont des variables de type, d'une lettre minuscule chacune : `type Boite(a) = Boite(valeur: a)`"
    )
}

fn binary(op: BinOp, l: Expr, r: Expr, op_span: Span) -> Expr {
    let span = l.span.to(r.span);
    Expr::new(ExprKind::Binary(op, Box::new(l), Box::new(r), op_span), span)
}

pub fn missing_end(at: Span, opener: Span, what: &str) -> Box<Diagnostic> {
    Diagnostic::error("E020", t!("missing `end` to close this `{what}`", "il manque `end` pour fermer ce `{what}`"))
        .at(opener)
        .label(t!("this `{what}` is never closed", "ce `{what}` n'est jamais fermé"))
        .secondary(at, t!("the code ends here", "le code se termine ici"))
        .help(t!(
            "add `end` on its own line after the last line of the block",
            "ajoutez `end` sur sa propre ligne après la dernière ligne du bloc"
        ))
        .incomplete()
        .boxed()
}

/// The message for `"total: {x}"` written as a pattern.
pub fn template_in_pattern() -> String {
    t!("a pattern cannot contain `{{...}}`", "un motif ne peut pas contenir `{{...}}`")
}

/// What `+=` and the others change.
fn change_help() -> String {
    t!(
        "`+=` changes a name or a part of one: `total += 1`, `scores[0] += 1`, `person.age += 1`",
        "`+=` change un nom ou une partie d'un nom : `total += 1`, `notes[0] += 1`, `personne.age += 1`"
    )
}

/// `f(x).size = 3`: the value first gets a name, whose part can change.
fn name_first_help(value: &Expr, part: &str, op: &str) -> String {
    let code = written(value.span).unwrap_or_else(|| "...".into());
    t!(
        "a call or a value written in the code is not changed: give it a name first, then change this name:\n  x = {code}\n  x{part} {op}= ...",
        "un appel ou une valeur écrite dans le code ne se change pas : donnez-lui d'abord un nom, puis changez ce nom :\n  x = {code}\n  x{part} {op}= ..."
    )
}

/// `geometry.unit = 5`: the name of a file that this one uses.
fn other_file_help(name: &str, new: &str) -> String {
    t!(
        "`{name}` is a name of another file, which only that file changes: give the new value to a name of this file:\n  {name} = {new}",
        "`{name}` est un nom d'un autre fichier, que seul ce fichier change : donnez la nouvelle valeur à un nom de ce fichier-ci :\n  {name} = {new}"
    )
}

/// What is written after `-=`, to use after the sign alone: `x - 1 + 2` would
/// not subtract what `x -= 1 + 2` does.
fn in_parentheses(new: String, sign: &str) -> String {
    if sign == "+" || !new.contains(' ') {
        new
    } else {
        format!("({new})")
    }
}

/// The text of a short piece of the program, on one line.
fn written(span: Span) -> Option<String> {
    let file = crate::source::get(span.file)?;
    let text = file.text.get(span.start as usize..span.end as usize)?.trim();
    (!text.is_empty() && text.len() <= 30 && !text.contains('\n')).then(|| text.to_string())
}

/// What is written after the `=` at `eq`, to the end of its line.
fn written_after(eq: Span) -> Option<String> {
    let file = crate::source::get(eq.file)?;
    let rest = file.text.get(eq.end as usize..)?.lines().next()?;
    let rest = rest.split(" #").next().unwrap_or(rest).trim();
    (!rest.is_empty() && rest.len() <= 30).then(|| rest.to_string())
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
