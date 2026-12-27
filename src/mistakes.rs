//! What the author meant, in code that does not parse: a bracket never closed,
//! a keyword written in French, a line written as in Python or C. The parser
//! asks here only once it has an error, so nothing changes for code that is
//! right; each answer is a better error, or its help, with the names of the code.

use crate::diagnostic::{Diagnostic, Fix};
use crate::lexer::{self, Place, StrPart, Tok, Token};
use crate::source::{self, Span};
use crate::symbol::Sym;

/// The longest piece of code that a help repeats.
const MAX_CODE: usize = 40;

// ----- pieces of code ---------------------------------------------------------

/// The code of the tokens from `a` to before `b`, when it is short and on one line.
fn code(toks: &[Token], a: usize, b: usize) -> Option<String> {
    if a >= b {
        return None;
    }
    let (first, last) = (toks[a].span, toks[b - 1].span);
    let text = source::get(first.file)?.text.get(first.start as usize..last.end as usize)?.to_string();
    (!text.contains('\n') && text.chars().count() <= MAX_CODE).then_some(text)
}

fn opens(t: &Tok) -> bool {
    matches!(t, Tok::LParen | Tok::LBracket | Tok::LBrace)
}

fn closes(t: &Tok) -> bool {
    matches!(t, Tok::RParen | Tok::RBracket | Tok::RBrace)
}

/// Do these two tokens touch?
fn touch(a: &Token, b: &Token) -> bool {
    a.span.end == b.span.start
}

fn name_of(t: &Tok) -> Option<Sym> {
    if let Tok::Ident(s) = t {
        Some(*s)
    } else {
        None
    }
}

fn is_name(t: Option<&Token>, word: &str) -> bool {
    t.and_then(|t| name_of(&t.tok)).is_some_and(|s| &*s.name() == word)
}

/// Can a value end with this token?
fn ends_value(t: &Tok) -> bool {
    closes(t)
        || matches!(
            t,
            Tok::Int(_)
                | Tok::Big(_)
                | Tok::Float(_)
                | Tok::Str(_)
                | Tok::Ident(_)
                | Tok::Ctor(_)
                | Tok::Symbol(_)
                | Tok::True
                | Tok::False
        )
}

/// The place of the first token that starts at `span`.
fn index_of(toks: &[Token], span: Span) -> usize {
    toks.partition_point(|t| t.span.start < span.start).min(toks.len() - 1)
}

/// The first token of the line of `i`.
fn line_start(toks: &[Token], i: usize) -> usize {
    toks[..i].iter().rposition(|t| t.tok == Tok::Newline).map_or(0, |n| n + 1)
}

/// The end of the line of `i`: its new line, or the end of the code.
fn line_end(toks: &[Token], i: usize) -> usize {
    toks[i..].iter().position(|t| matches!(t.tok, Tok::Newline | Tok::Eof)).map_or(toks.len(), |n| i + n)
}

/// The first token of `a..b` outside of brackets that `wanted` accepts.
fn find(toks: &[Token], a: usize, b: usize, wanted: impl Fn(&Tok) -> bool) -> Option<usize> {
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate().take(b).skip(a) {
        if depth == 0 && wanted(&t.tok) {
            return Some(i);
        }
        depth += i32::from(opens(&t.tok)) - i32::from(closes(&t.tok));
    }
    None
}

/// `a..b` cut at its commas (outside of brackets): the code of each part.
fn between_commas(toks: &[Token], mut a: usize, b: usize) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    loop {
        let comma = find(toks, a, b, |t| *t == Tok::Comma);
        parts.push(code(toks, a, comma.unwrap_or(b))?);
        match comma {
            Some(c) => a = c + 1,
            None => return Some(parts),
        }
    }
}

/// Does the code define a function of this name?
fn defines_fn(toks: &[Token], name: Sym) -> bool {
    toks.windows(2).any(|w| w[0].tok == Tok::Fn && name_of(&w[1].tok) == Some(name))
}

/// Does the code define a constructor of this name (`type T = Name(x) | Name`)?
fn defines_ctor(toks: &[Token], name: Sym) -> bool {
    let own = |t: &Token| matches!(t.tok, Tok::Ctor(s) if s == name);
    toks.iter().enumerate().any(|(i, t)| {
        i > 0 && own(t) && matches!(toks[..i].iter().rev().find(|t| t.tok != Tok::Newline).map(|t| &t.tok), Some(Tok::Eq | Tok::Bar)) && {
            let start = toks[..i].iter().rposition(|t| t.tok == Tok::Type);
            start.is_some_and(|s| !toks[s + 1..i].iter().any(|t| t.tok == Tok::Fn))
        }
    })
}

// ----- brackets never closed --------------------------------------------------

/// A bracket that nothing closes, up to the end of the code: every line after
/// it is read as part of it, and the error comes much later, about something
/// else. When it does, this gives an error on the bracket itself, which says
/// where to close it. `d` is the error found, kept when it is not a
/// consequence of that bracket.
pub fn unclosed(toks: &[Token], places: &[Place], d: Box<Diagnostic>) -> Box<Diagnostic> {
    let Some(at) = d.span else { return d };
    let mut open: Vec<usize> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if opens(&t.tok) {
            open.push(i);
        } else if closes(&t.tok) {
            open.pop();
        }
    }
    open.retain(|&i| toks[i].span.end <= at.start);
    let Some(&last) = open.last() else { return d };
    // (An error about the end of the code is never on the line of the bracket.)
    let found = index_of(toks, at);
    let at_end = toks[found].tok == Tok::Eof;
    let start = line_start(toks, last);
    // The brackets of the line, closed together: `print(len("a"`.
    open.retain(|&i| i >= start);
    let first = open[0];
    // `fn add(a, b = a + b`: the parameters stop before the `=`.
    let params = first == last && (toks[..last].last().is_some_and(|t| t.tok == Tok::Fn) || last > 1 && toks[last - 2].tok == Tok::Fn);
    let end = if params && matches!(toks[found].tok, Tok::Eq | Tok::Arrow) && found < line_end(toks, last) {
        Some(found - 1)
    } else if let Some(eq) = own_sign(toks, places, last).filter(|_| params) {
        Some(eq - 1)
    } else if !at_end && found < line_end(toks, last) {
        // `if len(name > 3 then`: where to close it is not known.
        let mut d = d;
        if at.end == toks[found].span.end && matches!(toks[found].tok, Tok::Then | Tok::Do) && d.secondary.is_empty() {
            d.secondary.push((toks[last].span, t!("opened here", "ouvert ici")));
        }
        return d;
    } else {
        closing_place(toks, places, last, params)
    };
    // An error inside the lines of the bracket is one of its own.
    if end.is_some_and(|end| at.start < toks[end].span.end) {
        return d;
    }
    let close: String = open
        .iter()
        .rev()
        .map(|&i| match toks[i].tok {
            Tok::LParen => ')',
            Tok::LBracket => ']',
            _ => '}',
        })
        .collect();
    let bracket = lexer::symbol_text(&toks[last].tok);
    let mut new = Diagnostic::error("E001", t!("missing `{close}`", "il manque `{close}`"))
        .at(toks[last].span)
        .label(t!("this `{bracket}` is never closed", "ce `{bracket}` n'est jamais fermé"));
    new = match end {
        Some(end) => {
            let after = toks[end].span;
            let line = source::get(after.file).map_or(0, |f| f.line_col(after.start as usize).0);
            let same_line = end + 1 < line_end(toks, end);
            new.help(if same_line {
                let next = lexer::symbol_text(&toks[end + 1].tok);
                t!("add `{close}` before `{next}`", "ajoutez `{close}` avant `{next}`")
            } else {
                t!("add `{close}` at the end of line {line}", "ajoutez `{close}` à la fin de la ligne {line}")
            })
            .fix(Fix {
                title: t!("Add `{close}`", "Ajouter `{close}`"),
                edits: vec![(Span { start: after.end, ..after }, close)],
                safe: false,
            })
        }
        None => new.help(t!("add `{close}` after its last element", "ajoutez `{close}` après son dernier élément")),
    };
    new.incomplete = d.incomplete;
    new.boxed()
}

/// `fn add(a, b = a + b`, read as a default value: the `=` of the function,
/// unless its body is below.
fn own_sign(toks: &[Token], places: &[Place], open: usize) -> Option<usize> {
    let end = line_end(toks, open);
    let below = toks.get(end + 1).filter(|t| t.tok != Tok::Eof).and_then(|_| places.get(end + 1));
    if below.is_some_and(|p| p.column > places[open].indent) {
        return None;
    }
    let mut depth = 0i32;
    (open + 1..end).rev().find(|&i| {
        depth += i32::from(closes(&toks[i].tok)) - i32::from(opens(&toks[i].tok));
        depth == 0 && toks[i].tok == Tok::Eq
    })
}

/// The last token of what the bracket at `open` holds, from the indentation:
/// its own line, and the lines below that are further right or close a block
/// that it opened. Nothing when it is not clear.
fn closing_place(toks: &[Token], places: &[Place], open: usize, params: bool) -> Option<usize> {
    let own = line_end(toks, open);
    let base = places.get(open)?.indent;
    // `if len(name > 3`, `fn add(a, b`: the lines below are a body.
    let header = params || matches!(toks[line_start(toks, open)].tok, Tok::If | Tok::For | Tok::While | Tok::Fn | Tok::Match | Tok::Else);
    let mut end = own;
    if !header || own == open + 1 {
        let mut blocks = 0usize;
        let mut i = open + 1;
        while i < toks.len() && toks[i].tok != Tok::Eof {
            if places.get(i)?.first && i >= own {
                let column = places[i].column;
                let inside = match toks[i].tok {
                    _ if column > base => true,
                    _ if column < base => false,
                    Tok::End | Tok::Else => blocks > 0,
                    Tok::RParen | Tok::RBracket | Tok::RBrace => true,
                    _ => false,
                };
                if !inside {
                    break;
                }
            }
            match toks[i].tok {
                Tok::Do | Tok::Match => blocks += 1,
                Tok::Then if toks[i + 1].tok == Tok::Newline => blocks += 1,
                // `fn(x)` at the end of a line: its body is below.
                Tok::RParen if toks[i + 1].tok == Tok::Newline => {
                    let line: Vec<&Tok> = toks[line_start(toks, i)..=i].iter().map(|t| &t.tok).collect();
                    blocks += usize::from(crate::parser::body_below(&line));
                }
                Tok::End => blocks = blocks.saturating_sub(1),
                _ => {}
            }
            if toks[i].tok != Tok::Newline {
                end = i + 1;
            }
            i += 1;
        }
    }
    let last = end.checked_sub(1)?;
    (last > open && (ends_value(&toks[last].tok) || toks[last].tok == Tok::End)).then_some(last)
}

// ----- blocks never closed ----------------------------------------------------

/// A block whose `end` is missing, says the indentation: a line further left
/// than its own lines, or at its own column, comes before any `end` there.
/// Without this, the first block of the code takes the blame, and an `end`
/// added at the end gives another program.
pub fn open_block(toks: &[Token], places: &[Place], d: Box<Diagnostic>) -> Box<Diagnostic> {
    let Some(at) = d.span.filter(|_| d.code == "E020") else { return d };
    let Some((what, start, last)) = left_open(toks, places, at) else { return d };
    let after = toks[last].span;
    let line = source::get(after.file).map_or(0, |f| f.line_col(after.start as usize).0);
    let mut new = crate::parser::missing_end(toks[start].span, toks[start].span, what);
    new.secondary.clear();
    new.helps = vec![t!("add `end` on its own line, after line {line}", "ajoutez `end` sur sa propre ligne, après la ligne {line}")];
    new.incomplete = d.incomplete;
    new
}

/// The first block that the indentation closes without an `end`: its keyword,
/// where it starts, and its last token. Nothing as soon as the layout is not clear.
/// `at`: the block that the parser found open.
fn left_open(toks: &[Token], places: &[Place], at: Span) -> Option<(&'static str, usize, usize)> {
    struct Block {
        what: &'static str,
        start: usize,
        column: u32,
        /// How many brackets are open around it.
        depth: usize,
        /// Is one of its lines further right?
        indented: bool,
    }
    let mut open: Vec<Block> = Vec::new();
    let (mut depth, mut last, mut i) = (0usize, 0usize, 0usize);
    while toks.get(i)?.tok != Tok::Eof {
        let end = line_end(toks, i);
        let Place { first, column, indent } = *places.get(i)?;
        let word = &toks[i].tok;
        if first && open.last().map_or(0, |b| b.depth) == depth {
            while let Some(b) = open.last().filter(|b| b.column >= column) {
                let same = b.column == column;
                if same && (*word == Tok::End || b.what == "if" && *word == Tok::Else || crate::parser::is_continuation(word)) {
                    break;
                }
                // (Another `if` may do without its `end`.)
                if b.what != "if" || toks[b.start].span == at {
                    return b.indented.then_some((b.what, b.start, last));
                }
                open.pop();
            }
            if let Some(b) = open.last_mut() {
                b.indented |= column > b.column;
            }
        }
        // The `do`s and the `then`s followed by something on their line.
        let mut inline = 0usize;
        for k in i..end {
            let ends_line = k + 1 == end;
            let mut push = |what, start| open.push(Block { what, start, column: indent, depth, indented: false });
            match toks[k].tok {
                Tok::Do if ends_line => {
                    let head = (i..k).rev().take_while(|&j| toks[j].tok != Tok::Do).find(|&j| matches!(toks[j].tok, Tok::For | Tok::While));
                    match head {
                        Some(j) => push(if toks[j].tok == Tok::For { "for" } else { "while" }, j),
                        None => push("do", k),
                    }
                }
                Tok::Then if ends_line && *word != Tok::Else => push("if", (i..k).rev().find(|&j| toks[j].tok == Tok::If)?),
                Tok::Then if ends_line => {}
                Tok::Do | Tok::Then => inline += 1,
                Tok::Match => push("match", k),
                Tok::Test if k == i && !toks[i..end].iter().any(|t| t.tok == Tok::Eq) => push("test", k),
                Tok::Fn if *word != Tok::Type && has_lines(&toks[k..end]) => push("fn", k),
                Tok::End if k == i && first => {
                    open.pop().filter(|b| b.column == column)?;
                }
                Tok::End => inline = inline.checked_sub(1)?,
                ref t if opens(t) => depth += 1,
                ref t if closes(t) => {
                    depth = depth.checked_sub(1)?;
                    if open.last().is_some_and(|b| b.depth > depth) {
                        return None;
                    }
                }
                _ => {}
            }
        }
        if end > i {
            last = end - 1;
        }
        i = end + usize::from(toks.get(end)?.tok == Tok::Newline);
    }
    None
}

/// Does the function that starts this end of a line have its body below:
/// `fn f(x)`, `fn f(x: Int) -> Int`, and not `fn(x) = x`, nor the type `fn(Int) -> Int`?
fn has_lines(line: &[Token]) -> bool {
    let mut depth = 0i32;
    for t in line {
        depth += i32::from(opens(&t.tok)) - i32::from(closes(&t.tok));
        if depth < 0 || depth == 0 && t.tok == Tok::Eq {
            return false;
        }
    }
    depth == 0
}

/// `fn greet(n) =`, then several lines, then `end`: the `=` of the header is
/// the mistake. The error found, at the token `i`, is about another line.
fn one_expression(toks: &[Token], places: &[Place], i: usize) -> Option<Box<Diagnostic>> {
    let header = |start: usize, column: u32| {
        let eq = line_end(toks, start).checked_sub(1)?;
        let named = toks[start].tok == Tok::Fn && matches!(toks[start + 1].tok, Tok::Ident(_)) && toks[eq].tok == Tok::Eq;
        (named && places[start].first && places[start].column == column).then_some((start, eq))
    };
    let line = line_start(toks, i);
    let column = places.get(line)?.column;
    let (start, eq) = if toks[i].tok == Tok::End && i == line {
        // The line above that is not inside: `fn greet(n) =`.
        header((0..i).rev().find(|&j| places[j].first && places[j].column <= column)?, column)?
    } else if matches!(toks[i].tok, Tok::Eq | Tok::PlusEq | Tok::MinusEq | Tok::StarEq | Tok::SlashEq) {
        // `name = value` on the first line, and more lines.
        let start = line_start(toks, line.checked_sub(1)?);
        let (start, eq) = header(start, places[start].column)?;
        let next = places.get(line_end(toks, i) + 1)?;
        let more = next.column > places[start].column || toks[line_end(toks, i) + 1].tok == Tok::End;
        (column > places[start].column && more).then_some((start, eq))?
    } else {
        return None;
    };
    let new = code(toks, start, eq).unwrap_or_else(|| "fn name(x)".into());
    let sign = Span { start: toks[eq - 1].span.end, ..toks[eq].span };
    Some(
        Diagnostic::error(
            "E001",
            t!("after `=`, a function has only one expression", "après `=`, une fonction n'a qu'une seule expression"),
        )
        .at(toks[eq].span)
        .label(t!("remove this `=` to write several lines", "supprimez ce `=` pour écrire plusieurs lignes"))
        .help(fn_lines(&new))
        .fix(Fix::replace(sign, "", true))
        .boxed(),
    )
}

// ----- words of other languages -----------------------------------------------

/// The keyword of Rythme that this word translates: `si` is `if`.
fn keyword_for(word: &str) -> Option<&'static str> {
    Some(match word {
        "si" | "se" | "wenn" | "falls" => "if",
        "alors" | "entonces" | "dann" | "então" | "entao" | "allora" => "then",
        "sinon" | "sino" | "sonst" | "senão" | "senao" | "altrimenti" => "else",
        "fin" | "ende" | "fim" | "fine" => "end",
        "pour" | "para" | "per" | "für" | "fuer" => "for",
        "tant" | "tantque" | "tant_que" | "mientras" | "solange" | "enquanto" | "mentre" => "while",
        "faire" | "hacer" | "fazer" => "do",
        "dans" => "in",
        "et" | "und" => "and",
        "ou" | "oder" => "or",
        "retourner" | "retourne" | "renvoyer" | "renvoie" => "return",
        "selon" => "match",
        _ => return None,
    })
}

fn written_as(word: &str, new: &str) -> String {
    t!("`{word}` is written `{new}`", "`{word}` s'écrit `{new}`")
}

/// The word of a token, in lowercase: phones write `Si` at the start of a line.
fn lower(t: &Tok) -> Option<String> {
    let (Tok::Ident(s) | Tok::Ctor(s)) = t else { return None };
    Some(s.name().to_lowercase())
}

/// The words that start a function in other languages.
fn is_fn_word(word: &str) -> bool {
    matches!(word, "func" | "fun" | "void" | "proc" | "procedure" | "fonction" | "función" | "funcion" | "funktion" | "função" | "funzione")
}

/// The types written before a name, as in C and Java: `int x = 3`.
fn is_type_word(t: &Tok) -> bool {
    let (Tok::Ident(s) | Tok::Ctor(s)) = t else { return false };
    matches!(
        &*s.name(),
        "int"
            | "float"
            | "double"
            | "long"
            | "short"
            | "char"
            | "bool"
            | "boolean"
            | "string"
            | "str"
            | "auto"
            | "val"
            | "local"
            | "Int"
            | "Float"
            | "Bool"
            | "Text"
            | "String"
            | "Integer"
            | "Double"
            | "Boolean"
    )
}

/// The statement that starts at `start` begins with a word that starts a
/// statement in another language, and that this code does not define itself:
/// `si x > 2 alors`, `func add(a, b)`, `elseif x > 1 then`, `struct Point`.
/// Only asked for code that is an error already. `is_value`: the code gives
/// this name a value.
pub fn foreign_statement(toks: &[Token], start: usize, is_value: impl Fn(Sym) -> bool) -> Option<Box<Diagnostic>> {
    let tok = &toks[start];
    if let Some(d) = typed_function(toks, start) {
        return Some(d);
    }
    let (Tok::Ident(s) | Tok::Ctor(s)) = tok.tok else { return None };
    if defines_fn(toks, s) {
        return None;
    }
    let word = &*s.name();
    // (`fonction f(x) = x` counts `fonction` among the names given a value.)
    let header = matches!(toks[start + 1].tok, Tok::Ident(_)) && toks.get(start + 2).is_some_and(|t| t.tok == Tok::LParen);
    if is_value(s) && !header {
        return None;
    }
    if is_fn_word(word) && matches!(toks[start + 1].tok, Tok::Ident(_)) {
        let new = fn_header(toks, start + 1);
        let mut d = Diagnostic::error("E001", starts_with_fn(word)).at(tok.span);
        d = match new {
            Some((new, false)) => d.help(fn_lines(&new)),
            Some((new, true)) => d.help(t!("write `{new}`", "écrivez `{new}`")),
            None => d.help(lexer::reserved_help("function")),
        };
        return Some(d.fix(Fix::replace(tok.span, "fn", true)).boxed());
    }
    if matches!(word, "elseif" | "elseIf" | "ElseIf") {
        return Some(not_used(word, tok.span, "elif").fix(Fix::replace(tok.span, "else if", true)).boxed());
    }
    if matches!(word, "struct" | "record" | "enum") {
        return Some(not_used(word, tok.span, "struct").boxed());
    }
    // `del x`, `global x`: no call without its parentheses.
    if matches!(word, "del" | "global" | "nonlocal") && matches!(toks[start + 1].tok, Tok::Ident(_)) {
        let mut d = not_used(word, tok.span, "null");
        d.helps = crate::suggest::foreign_keyword_hint(word).into_iter().collect();
        return Some(d.boxed());
    }
    let word = lower(&tok.tok)?;
    let new = keyword_for(&word)?;
    if matches!(new, "and" | "or" | "in") || defines_ctor(toks, s) {
        return None;
    }
    // `tant que` and `sinon si` are two words.
    let mut span = tok.span;
    let mut new = new.to_string();
    if word == "tant" {
        if !is_name(toks.get(start + 1), "que") {
            return None;
        }
        span = span.to(toks[start + 1].span);
    } else if new == "else" && toks.get(start + 1).and_then(|t| name_of(&t.tok)).is_some_and(|s| keyword_for(&s.name()) == Some("if")) {
        span = span.to(toks[start + 1].span);
        new = "else if".into();
    }
    Some(foreign_keyword(span, &new))
}

/// A keyword written in another language, at `span`.
fn foreign_keyword(span: Span, new: &str) -> Box<Diagnostic> {
    let word =
        source::get(span.file).and_then(|f| f.text.get(span.start as usize..span.end as usize).map(str::to_string)).unwrap_or_default();
    let d = Diagnostic::error("E001", t!("the keywords of Rythme are in English", "les mots-clés de Rythme sont en anglais"))
        .at(span)
        .label(written_as(&word, new));
    let d = match new {
        "if" | "then" | "else" | "else if" => {
            d.help(t!("write `if condition then ... else ... end`", "écrivez `if condition then ... else ... end`"))
        }
        "for" => d.help(t!("write `for x in list do ... end`", "écrivez `for x in liste do ... end`")),
        "while" => d.help(t!("write `while condition do ... end`", "écrivez `while condition do ... end`")),
        _ => d,
    };
    d.fix(Fix::replace(span, new, true)).boxed()
}

fn not_used(word: &str, span: Span, like: &str) -> Diagnostic {
    Diagnostic::error("E001", t!("`{word}` is not used in Rythme", "`{word}` n'est pas utilisé en Rythme"))
        .at(span)
        .label(t!("comes from another language", "vient d'un autre langage"))
        .help(lexer::reserved_help(like))
}

fn starts_with_fn(word: &str) -> String {
    t!("a function starts with `fn`, not with `{word}`", "une fonction commence par `fn`, pas par `{word}`")
}

fn fn_lines(new: &str) -> String {
    t!("write `{new}`, then its lines, then `end`", "écrivez `{new}`, puis ses lignes, puis `end`")
}

/// `add(int a, int b)` at `name`: `fn add(a b)`, and whether `= value` follows.
fn fn_header(toks: &[Token], name: usize) -> Option<(String, bool)> {
    let f = name_of(&toks[name].tok)?;
    if toks.get(name + 1)?.tok != Tok::LParen {
        return None;
    }
    let end = line_end(toks, name);
    let close = find(toks, name + 2, end, |t| *t == Tok::RParen)?;
    let mut params = Vec::new();
    for part in toks[name + 2..close].split(|t| t.tok == Tok::Comma) {
        if !part.iter().all(|t| matches!(t.tok, Tok::Ident(_) | Tok::Ctor(_))) {
            return None;
        }
        // `int a` and `a int`: a name and its type; `a b`: two names.
        let typed = |t: &&Token| !(part.len() == 2 && is_type_word(&t.tok));
        params.extend(part.iter().filter(typed).filter_map(|t| name_of(&t.tok)).map(|s| s.name().to_string()));
    }
    let head = format!("fn {f}({})", params.join(" "));
    if toks[close + 1].tok != Tok::Eq {
        return Some((head, false));
    }
    let value = code(toks, close + 2, end)?;
    Some((format!("{head} = {value}"), true))
}

/// `int add(int a, int b)`: a function as in C, its type before its name.
fn typed_function(toks: &[Token], start: usize) -> Option<Box<Diagnostic>> {
    let word = &toks[start];
    if !is_type_word(&word.tok) || !matches!(toks.get(start + 1)?.tok, Tok::Ident(_)) || toks.get(start + 2)?.tok != Tok::LParen {
        return None;
    }
    // (`int parse(x)` was a call without parentheses.)
    let typed = is_type_word(&toks[start + 3].tok) && matches!(toks.get(start + 4)?.tok, Tok::Ident(_));
    if !typed && toks[line_end(toks, start) - 1].tok != Tok::LBrace {
        return None;
    }
    let (new, _) = fn_header(toks, start + 1)?;
    let shown = code(toks, start, start + 1)?;
    Some(Diagnostic::error("E001", starts_with_fn(&shown)).at(word.span).help(fn_lines(&new)).boxed())
}

/// An `if` or a loop never closed, when the code has a line `fin`: that is its `end`.
pub fn foreign_end(toks: &[Token], values: impl Fn(Sym) -> bool, d: Box<Diagnostic>) -> Box<Diagnostic> {
    let Some(at) = d.span.filter(|_| d.code == "E020") else { return d };
    let alone = |i: usize| {
        let (Tok::Ident(s) | Tok::Ctor(s)) = toks[i].tok else { return None };
        let single = (i == 0 || toks[i - 1].tok == Tok::Newline) && matches!(toks[i + 1].tok, Tok::Newline | Tok::Eof);
        let new = keyword_for(&lower(&toks[i].tok)?).filter(|k| matches!(*k, "end" | "else"))?;
        (single && !values(s) && !defines_fn(toks, s) && !defines_ctor(toks, s)).then_some((toks[i].span, new))
    };
    match (index_of(toks, at)..toks.len()).find_map(alone) {
        Some((span, new)) => foreign_keyword(span, new),
        None => d,
    }
}

/// A line `fin` or `sinon`, read as an unknown name, at `span`: its help and its fix.
pub fn end_word(line: &str, span: Span) -> Option<(String, Fix)> {
    let new = keyword_for(&line.trim().to_lowercase()).filter(|k| matches!(*k, "end" | "else"))?;
    Some((written_as(line.trim(), new), Fix::replace(span, new, true)))
}

/// An `end` too many, while an `if` on several lines above has none: that one
/// is missing, says the indentation (each `end` is at the column of what it closes).
pub fn stray_end(toks: &[Token], places: &[Place], d: Box<Diagnostic>) -> Box<Diagnostic> {
    let Some(at) = d.span.filter(|_| d.code == "E001") else { return d };
    let found = index_of(toks, at);
    if toks[found].tok != Tok::End || toks[found].span != at {
        return d;
    }
    let (mut open, mut left): (Vec<(u32, usize)>, Option<usize>) = (Vec::new(), None);
    for (i, p) in places.iter().enumerate().filter(|(i, p)| p.first || toks[*i].tok == Tok::Eof) {
        let column = if toks[i].tok == Tok::Eof { 0 } else { p.column };
        while let Some(&(own, start)) = open.last() {
            if own < column || own == column && (toks[i].tok == Tok::Else || crate::parser::is_continuation(&toks[i].tok)) {
                break;
            }
            open.pop();
            if own == column && toks[i].tok == Tok::End {
                break;
            }
            if start < found {
                left = left.max(Some(start));
            }
        }
        let end = line_end(toks, i);
        if toks[i].tok != Tok::Else && end > i && toks[end - 1].tok == Tok::Then {
            if let Some(start) = toks[i..end].iter().position(|t| t.tok == Tok::If) {
                open.push((column, i + start));
            }
        }
    }
    match left {
        Some(i) => {
            let mut d = crate::parser::missing_end(toks[i].span, toks[i].span, "if");
            d.secondary.clear();
            d.incomplete = false;
            d
        }
        None => d,
    }
}

// ----- tests written another way ----------------------------------------------

/// The code just before the token `i`, up to what starts a condition or an element.
fn left_of(toks: &[Token], i: usize) -> Option<String> {
    let mut depth = 0i32;
    let mut a = i;
    while a > 0 {
        match toks[a - 1].tok {
            ref t if closes(t) => depth += 1,
            ref t if opens(t) && depth == 0 => break,
            ref t if opens(t) => depth -= 1,
            Tok::Newline => break,
            Tok::Comma | Tok::Eq | Tok::And | Tok::Or | Tok::Not | Tok::If | Tok::While | Tok::Then | Tok::Do | Tok::Else | Tok::Return
                if depth == 0 =>
            {
                break;
            }
            _ => {}
        }
        a -= 1;
    }
    code(toks, a, i)
}

/// The code from the token `i`, up to what ends a condition or an element.
fn right_of(toks: &[Token], i: usize) -> Option<String> {
    let end = line_end(toks, i);
    let mut depth = 0i32;
    let mut b = i;
    while b < end {
        match toks[b].tok {
            ref t if opens(t) => depth += 1,
            ref t if closes(t) && depth == 0 => break,
            ref t if closes(t) => depth -= 1,
            Tok::Comma | Tok::And | Tok::Or | Tok::Then | Tok::Do | Tok::Else | Tok::Colon | Tok::If | Tok::For if depth == 0 => break,
            Tok::Ident(s) if depth == 0 && b > i && keyword_for(&s.name()).is_some() => break,
            _ => {}
        }
        b += 1;
    }
    code(toks, i, b)
}

fn contains_help(new: &str) -> String {
    t!(
        "to know if a list, a text or a dict contains a value, write `{new}`",
        "pour savoir si une liste, un texte ou un dictionnaire contient une valeur, écrivez `{new}`"
    )
}

/// `true et false`, `non fini`: the word at `i` is `and`, `or` or `not` in
/// another language, with values around it.
pub fn logic_word(toks: &[Token], i: usize) -> Option<(String, Fix)> {
    let word = name_of(&toks.get(i)?.tok)?.name();
    let next = toks.get(i + 1).filter(|n| !touch(&toks[i], n))?;
    if !opens(&next.tok) && (!ends_value(&next.tok) || closes(&next.tok)) {
        return None;
    }
    let new = match &*word {
        "non" | "nicht" | "não" | "nao" => "not",
        w => keyword_for(w).filter(|k| matches!(*k, "and" | "or") && i > 0 && ends_value(&toks[i - 1].tok))?,
    };
    Some((written_as(&word, new), Fix::replace(toks[i].span, new, false)))
}

/// The help for `in` and `is` where no name has this name (`print(1 in xs)`).
pub fn word_hint(word: &str) -> Option<String> {
    match word {
        "in" => Some(contains_help("contains(xs x)")),
        "is" => Some(compare_help("x == y")),
        _ => None,
    }
}

fn compare_help(new: &str) -> String {
    t!("to compare two values, write `{new}`", "pour comparer deux valeurs, écrivez `{new}`")
}

/// `x in xs`, `x not in xs`, `x is None`, `x is not None`, with the word at `i`.
pub fn test_help(toks: &[Token], i: usize) -> Option<String> {
    let next_is = |word: &str| is_name(toks.get(i + 1), word);
    let left = |or: &str| left_of(toks, i).unwrap_or_else(|| or.into());
    let right = |from: usize, or: &str| right_of(toks, from).unwrap_or_else(|| or.into());
    match &toks[i].tok {
        Tok::Not if next_is("in") => Some(contains_help(&format!("not contains({} {})", right(i + 2, "xs"), left("x")))),
        Tok::Ident(s) => match &*s.name() {
            "in" | "dans" => Some(contains_help(&format!("contains({} {})", right(i + 1, "xs"), left("x")))),
            "is" if toks[i + 1].tok == Tok::Not => Some(compare_help(&format!("{} != {}", left("x"), right(i + 2, "y")))),
            "is" => Some(compare_help(&format!("{} == {}", left("x"), right(i + 1, "y")))),
            _ => None,
        },
        _ => None,
    }
}

/// The word found at `i` instead of `opens` (`then` or `do`) after a
/// condition: another way to write a test, or a keyword in French. Changes
/// the helps of `d`.
pub fn after_condition(toks: &[Token], i: usize, opens: &str, d: &mut Diagnostic) {
    let start = line_start(toks, i);
    if let (Tok::Else, Some(at)) = (&toks[i].tok, toks[start..i].iter().rposition(|t| t.tok == Tok::If)) {
        if let Some(help) = if_inside(toks, start + at) {
            d.helps = vec![help];
        }
        return;
    }
    if let Some(help) = test_help(toks, i) {
        d.helps = vec![help];
        return;
    }
    // `if non fini then`: the word before this one.
    if let Some((help, fix)) = i.checked_sub(1).filter(|&j| j > start).and_then(|j| logic_word(toks, j)) {
        d.helps = vec![help];
        d.fixes = vec![fix];
        return;
    }
    let Some(s) = name_of(&toks[i].tok) else { return };
    let word = s.name();
    if let Some(new) = keyword_for(&word).filter(|new| matches!(*new, "and" | "or") || *new == opens) {
        d.helps = vec![written_as(&word, new)];
        d.fixes = vec![Fix::replace(toks[i].span, new, true)];
    }
}

// ----- ends of statements -----------------------------------------------------

/// `mon score = 3`, `note 1 = 12`: a name in several words, from `start` to
/// the `=` at `eq`. Or `int x = 3`: a type before the name.
pub fn spaced_name(toks: &[Token], start: usize, eq: usize) -> Option<(String, Option<Fix>)> {
    let words = &toks[start..eq];
    if words.len() < 2 || !words.iter().skip(1).all(|t| matches!(t.tok, Tok::Ident(_) | Tok::Int(_))) {
        return None;
    }
    let value = code(toks, eq + 1, line_end(toks, eq)).unwrap_or_else(|| "...".into());
    let sign = lexer::symbol_text(&toks[eq].tok);
    if words.len() == 2 && is_type_word(&words[0].tok) {
        let (ty, name) = (code(toks, start, start + 1)?, name_of(&words[1].tok)?);
        let del = Span { end: words[1].span.start, ..words[0].span };
        return Some((
            t!("write `{name} {sign} {value}`, without `{ty}`", "écrivez `{name} {sign} {value}`, sans `{ty}`"),
            Some(Fix::replace(del, "", true)),
        ));
    }
    let first = lower(&words[0].tok)?;
    let joined = |a: usize| (a..eq).map(|i| code(toks, i, i + 1)).collect::<Option<Vec<String>>>().map(|words| words.join("_"));
    // `print x = 3`: two statements.
    if first == "print" {
        name_of(&words[1].tok)?;
        let name = joined(start + 1)?;
        return Some((two_lines(&format!("{name} {sign} {value}"), &format!("print({name})")), None));
    }
    // `soit x = 5`: a word that no other language needs here.
    if is_let_word(&first) && name_of(&words[1].tok).is_some() {
        let name = joined(start + 1)?;
        if words.len() > 2 {
            return Some((one_word(&name, sign, &value), None));
        }
        let ty = code(toks, start, start + 1)?;
        let del = Span { end: words[1].span.start, ..words[0].span };
        return Some((
            t!("write `{name} {sign} {value}`, without `{ty}`", "écrivez `{name} {sign} {value}`, sans `{ty}`"),
            Some(Fix::replace(del, "", true)),
        ));
    }
    name_of(&words[0].tok)?;
    Some((one_word(&joined(start)?, sign, &value), None))
}

/// The words that give a value to a name, in other languages or in words.
fn is_let_word(word: &str) -> bool {
    matches!(word, "soit" | "mettre" | "set" | "define" | "let" | "var" | "dim" | "sea" | "seja" | "sei" | "sia")
}

fn two_lines(first: &str, second: &str) -> String {
    t!("write `{first}`, then `{second}`", "écrivez `{first}`, puis `{second}`")
}

/// `a = b = 3`, from `start` to the second `=` at `i`: `b = 3`, then `a = b`;
/// or a comparison, when the code gives `b` a value before. Adds its helps to `d`.
pub fn given_twice(toks: &[Token], start: usize, i: usize, d: &mut Diagnostic) -> Option<String> {
    let mut names = vec![name_of(&toks[start].tok)?];
    let (mut at, end) = (start + 1, line_end(toks, i));
    while toks[at].tok == Tok::Eq && toks.get(at + 2).is_some_and(|t| t.tok == Tok::Eq) {
        names.push(name_of(&toks[at + 1].tok)?);
        at += 2;
    }
    if at < i {
        return None;
    }
    let (last, value) = (*names.last()?, code(toks, at + 1, end)?);
    let mut lines = vec![format!("{last} = {value}")];
    lines.extend(names.windows(2).rev().map(|w| format!("{} = {}", w[0], w[1])));
    let known = toks[..start].windows(2).any(|w| name_of(&w[0].tok) == Some(last) && w[1].tok == Tok::Eq);
    Some(match lines.as_slice() {
        [first, second] if known => {
            d.helps.push(two_lines(first, second));
            t!("to compare two values, use `==`", "pour comparer deux valeurs, utilisez `==`")
        }
        [first, second] => two_lines(first, second),
        _ => {
            let new = lines.join("; ");
            t!("write `{new}`", "écrivez `{new}`")
        }
    })
}

fn one_word(name: &str, sign: &str, value: &str) -> String {
    t!("a name is written in one word: `{name} {sign} {value}`", "un nom s'écrit en un seul mot : `{name} {sign} {value}`")
}

/// `ma-note = 12`: a name written with `-`, from the token at `span` to the `=` at `eq`.
pub fn hyphen_name(toks: &[Token], span: Span, eq: Span) -> Option<String> {
    let (start, eq) = (index_of(toks, span), index_of(toks, eq));
    let words = &toks[start..eq];
    let glued = words.windows(2).all(|w| touch(&w[0], &w[1]));
    let shape = words.iter().enumerate().all(|(i, t)| match t.tok {
        Tok::Minus => i % 2 == 1,
        Tok::Ident(_) => i % 2 == 0,
        Tok::Int(_) => i % 2 == 0 && i > 0,
        _ => false,
    });
    if !glued || !shape || words.len() < 3 {
        return None;
    }
    let value = code(toks, eq + 1, line_end(toks, eq)).unwrap_or_else(|| "...".into());
    Some(one_word(&code(toks, start, eq)?.replace('-', "_"), "=", &value))
}

/// The `,` at `i`, after the statement that starts at `start`: `45,50`,
/// `a, b = 1, 2`, `return a, b`, `x = 1, 2`.
pub fn comma_help(toks: &[Token], start: usize, i: usize) -> Option<String> {
    let end = line_end(toks, i);
    // `45,50`: a decimal comma, or thousands.
    if let (Tok::Int(_), Some(Tok::Int(_))) = (&toks[i - 1].tok, toks.get(i + 1).map(|t| &t.tok)) {
        if touch(&toks[i - 1], &toks[i]) && touch(&toks[i], &toks[i + 1]) {
            let (whole, digits) = (code(toks, i - 1, i)?, code(toks, i + 1, i + 2)?);
            if toks[i + 2].tok == Tok::Comma || digits.len() == 3 && whole != "0" && whole.len() <= 3 {
                let mut b = i + 2;
                while toks[b].tok == Tok::Comma && matches!(toks[b + 1].tok, Tok::Int(_)) {
                    b += 2;
                }
                let new = code(toks, i - 1, b)?.replace(',', "");
                return Some(if b > i + 2 {
                    t!("a number is written without commas: `{new}`", "un nombre s'écrit sans virgules : `{new}`")
                } else {
                    t!(
                        "a decimal number is written with a point: `{whole}.{digits}`; thousands are written without a comma: `{new}`",
                        "un nombre décimal s'écrit avec un point : `{whole}.{digits}` ; les milliers s'écrivent sans virgule : `{new}`"
                    )
                });
            }
            return Some(t!(
                "a decimal number is written with a point: `{whole}.{digits}`",
                "un nombre décimal s'écrit avec un point : `{whole}.{digits}`"
            ));
        }
    }
    let in_list = |new: String| {
        t!("several values go in a list, between `[` and `]`: `{new}`", "plusieurs valeurs vont dans une liste, entre `[` et `]` : `{new}`")
    };
    let list = |parts: &[String]| if let [one] = parts { one.clone() } else { format!("[{}]", parts.join(" ")) };
    if toks[start].tok == Tok::Return {
        return Some(in_list(format!("return {}", list(&between_commas(toks, start + 1, end)?))));
    }
    let eq = find(toks, start, end, |t| *t == Tok::Eq)?;
    // `x = 5, y = 3`: two statements.
    if find(toks, eq + 1, end, |t| *t == Tok::Eq).is_some() {
        return None;
    }
    let (left, right) = (between_commas(toks, start, eq)?, between_commas(toks, eq + 1, end)?);
    // `xs[0], xs[1] = xs[1], xs[0]`: two elements of one list.
    if left.len() == 2 && left.iter().all(|p| place(p).is_some()) {
        return two_parts(&left, &right);
    }
    let names = left.len() == 1 || left.iter().all(|p| p.chars().all(|c| c.is_alphanumeric() || c == '_'));
    names.then(|| in_list(format!("{} = {}", list(&left), list(&right))))
}

/// `xs[0]` as `xs` and `0`.
fn place(part: &str) -> Option<(&str, &str)> {
    part.strip_suffix(']')?.split_once('[')
}

/// The help for two parts of one value changed at once.
fn two_parts(left: &[String], right: &[String]) -> Option<String> {
    let ([a, b], [v, w]) = (left, right) else { return None };
    let ((xs, at_a), (ys, at_b)) = (place(a)?, place(b)?);
    if xs != ys || xs.is_empty() || at_a.contains('[') || at_b.contains('[') {
        return None;
    }
    let set = if at_a.starts_with('"') { "put" } else { "set_at" };
    Some(t!(
        "to change two elements, give the name a new list: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`",
        "pour changer deux éléments, donnez au nom une nouvelle liste : `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`"
    ))
}

/// `[xs[0] xs[1]] = [xs[1] xs[0]]`: the pattern (at `at`) makes new names, it
/// does not change parts.
pub fn parts_in_pattern(at: Span) -> Option<String> {
    let file = crate::source::get(at.file)?;
    let (pattern, rest) = (file.text.get(at.start as usize..at.end as usize)?, file.text.get(at.end as usize..)?);
    let value = rest.lines().next()?.trim().strip_prefix('=')?.trim();
    let left = elements(pattern)?;
    if !left.iter().any(|p| place(p).is_some_and(|(xs, _)| xs.ends_with(|c: char| c.is_alphanumeric() || c == '_'))) {
        return None;
    }
    let both = elements(value).and_then(|right| two_parts(&left, &right));
    Some(both.unwrap_or_else(|| {
        t!(
            "a pattern gives new names, it changes no part of a value: change each part on its own line, like `xs[0] = 9`",
            "un motif donne de nouveaux noms, il ne change pas une partie d'une valeur : changez chaque partie sur sa propre ligne, comme `xs[0] = 9`"
        )
    }))
}

/// The elements of `[a b[0] f(x y)]`, as they are written; `None` with a text
/// or a comment in it.
fn elements(list: &str) -> Option<Vec<String>> {
    let inside = list.strip_prefix('[')?.strip_suffix(']')?;
    let (mut parts, mut depth) = (vec![String::new()], 0i32);
    for c in inside.chars() {
        match c {
            '"' | '#' | '\n' => return None,
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth -= 1,
            _ => {}
        }
        if c == ' ' && depth == 0 {
            parts.push(String::new());
        } else {
            parts.last_mut()?.push(c);
        }
    }
    parts.retain(|p| !p.is_empty());
    Some(parts)
}

/// The statement that starts at `start` should end before the token at `i`,
/// and nothing better was found: the help that this token gives, if any.
pub fn end_help(toks: &[Token], start: usize, i: usize, is_value: impl Fn(Sym) -> bool, d: &mut Diagnostic) {
    let (sign, end) = (lexer::symbol_text(&toks[i].tok), line_end(toks, i));
    let free = |s: Sym| !is_value(s) && !defines_fn(toks, s) && !defines_ctor(toks, s);
    // `If x > 2 then`, written by a phone.
    if let (Tok::Ctor(s), Some(word)) = (&toks[start].tok, lower(&toks[start].tok)) {
        if start + 1 == i && lexer::keyword(&word).is_some() && free(*s) {
            d.helps.push(written_as(&s.name(), &word));
            d.fixes.push(Fix::replace(toks[start].span, word, true));
            return;
        }
    }
    match toks[i].tok {
        // `print("a"))`.
        ref t if closes(t) => {
            let mut depth = 0i32;
            // (`each(xs fn(x)`, a line, then `)`: it closes the one of `each`.)
            if toks[..i].iter().rev().any(|t| {
                depth += i32::from(closes(&t.tok)) - i32::from(opens(&t.tok));
                depth < 0
            }) {
                return;
            }
            let opening = match t {
                Tok::RParen => "(",
                Tok::RBracket => "[",
                _ => "{",
            };
            d.helps.push(if i + 1 == end && toks[start..i].iter().any(|t| lexer::symbol_text(&t.tok) == opening) {
                t!("remove this `{sign}`", "supprimez ce `{sign}`")
            } else {
                t!(
                    "nothing opens this `{sign}`: remove it, or write the missing `{opening}` before it",
                    "rien n'ouvre ce `{sign}` : supprimez-le, ou écrivez avant lui le `{opening}` qui manque"
                )
            });
            return;
        }
        // `print("a"),`.
        Tok::Comma if i + 1 == end => {
            d.helps.push(t!("remove this `{sign}`", "supprimez ce `{sign}`"));
            d.fixes.push(Fix::replace(toks[i].span, "", true));
            return;
        }
        // `if x > 1 then print(1) sinon print(2)`.
        Tok::Ident(s) | Tok::Ctor(s) => {
            let new = lower(&toks[i].tok).and_then(|word| keyword_for(&word));
            if let Some(new) = new.filter(|new| matches!(*new, "then" | "else" | "end" | "and" | "or" | "do") && free(s)) {
                d.helps.push(written_as(&s.name(), new));
                d.fixes.push(Fix::replace(toks[i].span, new, true));
                return;
            }
        }
        _ => {}
    }
    // `name = input "Name?"`.
    let simple = |t: &Tok| ends_value(t) && !closes(t);
    let callee =
        name_of(&toks[i - 1].tok).filter(|&s| !is_value(s) && (defines_fn(toks, s) || crate::builtins::lookup(&s.name()).is_some()));
    if let Some(name) = callee.filter(|_| simple(&toks[i].tok) && (i < 2 || toks[i - 2].tok != Tok::Dot)) {
        let whole = toks[i..end].iter().all(|t| simple(&t.tok));
        let args = code(toks, i, end).filter(|_| whole).unwrap_or_else(|| "...".into());
        d.helps.push(call_help(&format!("{name}({args})")));
        return;
    }
    let next = if toks[i].tok == Tok::Comma { i + 1 } else { i };
    let starts = match toks[next].tok {
        Tok::If | Tok::For | Tok::While | Tok::Return | Tok::Fn | Tok::Match | Tok::Type | Tok::Test | Tok::Use => true,
        Tok::Ident(_) => {
            let t = &toks[next + 1];
            matches!(t.tok, Tok::Eq | Tok::PlusEq | Tok::MinusEq | Tok::StarEq | Tok::SlashEq)
                || matches!(t.tok, Tok::LParen | Tok::Dot) && touch(&toks[next], t)
        }
        _ => false,
    };
    if starts {
        d.helps.push(t!("put each statement on its own line", "mettez chaque instruction sur sa propre ligne"));
    }
}

/// `input "Name?"`: a call needs its parentheses.
pub fn call_help(call: &str) -> String {
    t!("to call a function, use parentheses: `{call}`", "pour appeler une fonction, utilisez des parenthèses : `{call}`")
}

/// `grade = "A" if note > 10 else "B"`, `print(x) if ready`: the `if` at `i`
/// comes after the value, which starts at `value`, or after the statement,
/// which starts at `start`. (`value` is not known in `x += 1 if ready else 2`.)
/// `alone`: a statement that may follow `then`.
pub fn if_after(toks: &[Token], start: usize, value: Option<usize>, i: usize, alone: bool) -> String {
    let end = line_end(toks, i);
    let new = (|| {
        if toks[start..i].iter().chain(&toks[i + 1..end]).any(|t| matches!(t.tok, Tok::Newline | Tok::If | Tok::Then)) {
            return None;
        }
        let Some(no) = find(toks, i + 1, end, |t| *t == Tok::Else) else {
            return alone.then_some(format!("if {} then {}", code(toks, i + 1, end)?, code(toks, start, i)?));
        };
        let value = value?;
        let file = source::get(toks[start].span.file)?;
        let before = file.text.get(toks[start].span.start as usize..toks[value].span.start as usize)?;
        let (yes, cond, no) = (code(toks, value, i)?, code(toks, i + 1, no)?, code(toks, no + 1, end)?);
        Some(format!("{before}if {cond} then {yes} else {no}"))
    })()
    .unwrap_or_else(|| t!("if condition then value else other_value", "if condition then valeur else autre_valeur"));
    t!("the condition comes first: `{new}`", "la condition vient en premier : `{new}`")
}

/// `print("A" if note > 10 else "B")`: the `if` at `i` comes after its value,
/// and an `else` was found where `then` was expected.
pub fn if_inside(toks: &[Token], i: usize) -> Option<String> {
    if i == 0 || !ends_value(&toks[i - 1].tok) {
        return None;
    }
    let end = i + 1 + toks[i + 1..].iter().position(|t| matches!(t.tok, Tok::Else))?;
    let new = (|| {
        let (yes, cond, no) = (left_of(toks, i)?, code(toks, i + 1, end)?, right_of(toks, end + 1)?);
        // (`[a b if c else d]`: a space separates the elements.)
        let one = !yes.contains(' ') || i > 1 && matches!(toks[i - 1].tok, Tok::Str(_)) && opens(&toks[i - 2].tok);
        one.then(|| format!("if {cond} then {yes} else {no}"))
    })()
    .unwrap_or_else(|| t!("if condition then value else other_value", "if condition then valeur else autre_valeur"));
    Some(t!("the condition comes first: `{new}`", "la condition vient en premier : `{new}`"))
}

/// `"""text"""`: the text at `i`, after the empty text that starts it.
pub fn triple_quotes(toks: &[Token], start: usize, i: usize) -> Option<String> {
    let empty = |t: &Tok| matches!(t, Tok::Str(parts) if parts.iter().all(|p| matches!(p, StrPart::Lit(s) if s.is_empty())));
    if i == 0 || !matches!(toks[i].tok, Tok::Str(_)) || !empty(&toks[i - 1].tok) || !touch(&toks[i - 1], &toks[i]) {
        return None;
    }
    Some(if start + 1 == i {
        t!(
            "comments start with `#`, and the documentation of a function with `##`, on the line above its `fn`",
            "les commentaires commencent par `#`, et la documentation d'une fonction par `##`, sur la ligne au-dessus de son `fn`"
        )
    } else {
        t!(
            "a text starts and ends with one `\"`, even on several lines",
            "un texte commence et finit par un seul `\"`, même sur plusieurs lignes"
        )
    })
}

/// `fn add(n) = total += n`: a function gives the new value back.
pub fn change_help(name: &str, params: &[Sym], total: &str, op: &str, toks: &[Token], i: usize) -> Option<String> {
    let added = code(toks, i + 1, line_end(toks, i))?;
    let given: Vec<String> = params.iter().map(|p| p.name().to_string()).collect();
    // `fn next(x) = x += 1`: it has the value already.
    if given.iter().any(|p| p == total) {
        let given = given.join(" ");
        return Some(t!(
            "a function gives the new value back: `fn {name}({given}) = {total} {op} {added}`",
            "une fonction donne la nouvelle valeur : `fn {name}({given}) = {total} {op} {added}`"
        ));
    }
    let all = [&[total.to_string()], given.as_slice()].concat().join(" ");
    // The arguments of a call of the program: `add(3)`.
    let called = |i: &usize| {
        is_name(toks.get(*i), name) && toks[*i + 1].tok == Tok::LParen && touch(&toks[*i], &toks[*i + 1]) && toks[i - 1].tok != Tok::Fn
    };
    let args = (1..toks.len() - 1).find(called).and_then(|i| code(toks, i + 2, find(toks, i + 2, toks.len(), closes)?));
    let call = match args {
        _ if given.is_empty() => format!("{name}({total})"),
        Some(args) => format!("{name}({total} {args})"),
        None => format!("{name}({total} ...)"),
    };
    Some(t!(
        "a function cannot change `{total}`, it gives the new value back: `fn {name}({all}) = {total} {op} {added}`, then `{total} = {call}`",
        "une fonction ne peut pas changer `{total}`, elle donne la nouvelle valeur : `fn {name}({all}) = {total} {op} {added}`, puis `{total} = {call}`"
    ))
}

// ----- expressions ------------------------------------------------------------

/// No value where one is needed, at `i`, after an operator that wants one:
/// `x +` then `end` on the next line, `45 * 15%`.
pub fn missing_value(toks: &[Token], i: usize) -> Option<Diagnostic> {
    let before = toks[..i].iter().rposition(|t| t.tok != Tok::Newline)?;
    let last = matches!(toks[i].tok, Tok::End | Tok::Eof);
    let op = &toks[before];
    // (`20% - 3` is the remainder of a division by -3.)
    let goes_on = |t: &Tok| crate::parser::is_continuation(t) || matches!(t, Tok::Comma | Tok::Then | Tok::Do | Tok::Else);
    if op.tok == Tok::Percent && (last || closes(&toks[i].tok) || goes_on(&toks[i].tok)) {
        if let Some(n) = before.checked_sub(1).filter(|&n| matches!(toks[n].tok, Tok::Int(_) | Tok::Float(_))) {
            let n = code(toks, n, before)?;
            return Some(after(op).help(t!(
                "`{n}%` is written `{n} / 100`: `%` gives the remainder of a division",
                "`{n} %` s'écrit `{n} / 100` : `%` donne le reste d'une division"
            )));
        }
    }
    let wants = matches!(
        op.tok,
        Tok::Plus
            | Tok::Minus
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
            | Tok::Not
            | Tok::DotDot
            | Tok::PipeGt
            | Tok::Eq
            | Tok::PlusEq
            | Tok::MinusEq
            | Tok::StarEq
            | Tok::SlashEq
    );
    (last && wants).then(|| after(op))
}

/// `x =`, then `print(x)` below: the name `s`, read at `at`, has no value
/// because the line before is not finished. (Not when the line of `at` starts
/// further to the right: it is then the rest of that line.)
pub fn unfinished_line(s: Sym, at: Span) -> Option<Diagnostic> {
    let file = source::get(at.file)?;
    let mut toks = lexer::lex(&file.text, u32::MAX).ok()?.tokens;
    toks.iter_mut().for_each(|t| t.span.file = at.file);
    let i = toks.iter().position(|t| t.tok != Tok::Newline && t.span.end > at.start)?;
    let line = |t: &Token| file.text[..t.span.start as usize].rfind('\n').map_or(0, |n| n + 1);
    // (The tokens of one expression: its line breaks may have been taken away.)
    let starts = toks[..=i].iter().rposition(|t| t.tok != Tok::Newline && line(t) < line(&toks[i])).map(|b| b + 1)?;
    let before = starts - 1;
    let first = toks[..starts].iter().position(|t| t.tok != Tok::Newline && line(t) == line(&toks[before]))?;
    let here = toks[starts..].iter().find(|t| t.tok != Tok::Newline)?;
    let column = |t: &Token| t.span.start as usize - line(t);
    if name_of(&toks[first].tok) != Some(s)
        || !matches!(toks.get(first + 1)?.tok, Tok::Eq | Tok::PlusEq | Tok::MinusEq | Tok::StarEq | Tok::SlashEq)
        || column(here) > column(&toks[first])
    {
        return None;
    }
    let mut cut: Vec<Token> = toks[..starts].iter().filter(|t| t.tok != Tok::Newline).cloned().collect();
    let end = cut.len();
    cut.push(Token { tok: Tok::Eof, ..toks[before].clone() });
    missing_value(&cut, end)
}

/// The error of a value missing after `op`.
fn after(op: &Token) -> Diagnostic {
    let sign = lexer::keyword_text(&op.tok).unwrap_or_else(|| lexer::symbol_text(&op.tok));
    Diagnostic::error("E001", t!("a value is missing after `{sign}`", "il manque une valeur après `{sign}`"))
        .at(op.span)
        .label(t!("write the rest here", "écrivez la suite ici"))
}

/// `[x * 2 for x in xs]`: the `for` at `at` comes after a value, inside brackets.
pub fn comprehension(toks: &[Token], at: Span) -> Option<Box<Diagnostic>> {
    let i = index_of(toks, at);
    if i == 0 || !ends_value(&toks[i - 1].tok) {
        return None;
    }
    let mut depth = 0i32;
    let open = toks[..i].iter().rposition(|t| {
        depth += i32::from(closes(&t.tok)) - i32::from(opens(&t.tok));
        depth < 0
    })?;
    let close = find(toks, i, toks.len(), closes)?;
    let new = (|| {
        let (x, keyword) = (name_of(&toks[i + 1].tok)?, i + 2);
        if !is_name(toks.get(keyword), "in") || find(toks, i + 1, close, |t| *t == Tok::For).is_some() {
            return None;
        }
        let test = find(toks, keyword + 1, close, |t| *t == Tok::If);
        let list = code(toks, keyword + 1, test.unwrap_or(close))?;
        let each = if toks[open].tok == Tok::LBrace {
            let colon = find(toks, open + 1, i, |t| *t == Tok::Colon)?;
            format!("[{} {}]", code(toks, open + 1, colon)?, code(toks, colon + 1, i)?)
        } else if find(toks, open + 1, i, |t| *t == Tok::Comma).is_some() {
            return None;
        } else {
            code(toks, open + 1, i)?
        };
        let kept = match test {
            Some(t) => Some(format!("filter({list} fn({x}) = {})", code(toks, t + 1, close)?)),
            None => None,
        };
        let new = match kept {
            Some(kept) if x.name().as_ref() == each => kept,
            Some(kept) => format!("{kept} |> map(fn({x}) = {each})"),
            None => format!("map({list} fn({x}) = {each})"),
        };
        Some(if toks[open].tok == Tok::LBrace { format!("dict({new})") } else { new })
    })();
    let d = Diagnostic::error(
        "E001",
        t!("a `for` cannot build a list or a dict", "un `for` ne peut pas construire une liste ou un dictionnaire"),
    )
    .at(at)
    .label(t!("comes from another language", "vient d'un autre langage"));
    Some(
        d.help(match new {
            Some(new) => t!("write `{new}`", "écrivez `{new}`"),
            None => t!(
                "use `map` and `filter`: `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`",
                "utilisez `map` et `filter` : `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`"
            ),
        })
        .boxed(),
    )
}

// ----- the start of a loop ----------------------------------------------------

/// What follows the names of a `for` whose first name is at `first`, when it
/// is not `in`: the token at `i`.
pub fn for_help(toks: &[Token], first: usize, i: usize) -> Option<(String, Option<Fix>)> {
    // `for i dans 1..3 do`
    if let Some(t) = toks[first..i].iter().find(|t| name_of(&t.tok).is_some_and(|s| keyword_for(&s.name()) == Some("in"))) {
        return Some((written_as(&name_of(&t.tok)?.name(), "in"), Some(Fix::replace(t.span, "in", true))));
    }
    // `for n of xs do`, as in JavaScript.
    if let Some(t) = toks[first..i].iter().skip(1).find(|t| is_name(Some(t), "of")) {
        return Some((written_as("of", "in"), Some(Fix::replace(t.span, "in", true))));
    }
    let name = name_of(&toks.get(i.checked_sub(1)?)?.tok);
    match toks[i].tok {
        // `for i = 0; i < 10; i += 1`
        Tok::Eq => Some((count_help(&name?.name()), None)),
        // `for i, x in enumerate(xs)`
        Tok::Comma => {
            let (a, b) = match (name, name_of(&toks[i + 1].tok)) {
                (Some(a), Some(b)) => (a.name().to_string(), b.name().to_string()),
                _ => ("i".into(), "x".into()),
            };
            Some((
                t!(
                    "write the names without commas: `for [{a} {b}] in` for a list of pairs, like `enumerate(xs)`, or `for {a} {b} in` for a dict (its key and its value)",
                    "écrivez les noms sans virgules : `for [{a} {b}] in` pour une liste de paires, comme `enumerate(xs)`, ou `for {a} {b} in` pour un dictionnaire (sa clé et sa valeur)"
                ),
                None,
            ))
        }
        _ => None,
    }
}

/// `for i = 0; i < 10; i += 1`.
pub fn count_help(i: &str) -> String {
    t!(
        "to count, write `for {i} in 1..10 do` (10 is included), or `for {i} in 0..10 |> step_by(2) do` to count by 2; for another condition, use `while`",
        "pour compter, écrivez `for {i} in 1..10 do` (10 est compris), ou `for {i} in 0..10 |> step_by(2) do` pour compter de 2 en 2 ; pour une autre condition, utilisez `while`"
    )
}

// ----- written types ----------------------------------------------------------

/// `List<Text>`, `List[Text]` or `Int?`, whose `<`, `[` or `?` is at `i`,
/// right after the name of the type at `start`.
pub fn type_error(toks: &[Token], start: usize, i: usize) -> Option<Box<Diagnostic>> {
    if !touch(&toks[i - 1], &toks[i]) {
        return None;
    }
    let ty = code(toks, start, i)?;
    if toks[i].tok == Tok::Question {
        return Some(
            Diagnostic::error("E001", t!("a type does not end with `?`", "un type ne finit pas par `?`"))
                .at(toks[i].span)
                .help(t!(
                    "a value that may be missing is an `Option`: write `Option({ty})`",
                    "une valeur qui peut manquer est une `Option` : écrivez `Option({ty})`"
                ))
                .fix(Fix::replace(toks[start].span.to(toks[i].span), format!("Option({ty})"), true))
                .boxed(),
        );
    }
    // `fn f(a: List[b])`: a parameter, then a pattern. Not with the name of a
    // type of the language, which no pattern can hold.
    let ty_name = |t: &Tok| matches!(t, Tok::Ctor(s) if is_type_name(&s.name()) && !defines_ctor(toks, *s));
    if toks[i].tok != Tok::Lt && !(toks[i].tok == Tok::LBracket && toks.get(i + 1).is_some_and(|t| ty_name(&t.tok))) {
        return None;
    }
    let d =
        Diagnostic::error("E001", t!("the types inside a type go between parentheses", "les types dans un type vont entre parenthèses"))
            .at(toks[i].span);
    // Up to the `>` that closes it.
    let mut depth = 0i32;
    let mut close = None;
    for (k, t) in toks.iter().enumerate().take(line_end(toks, i)).skip(i) {
        match t.tok {
            Tok::Lt | Tok::LBracket => depth += 1,
            Tok::Gt | Tok::RBracket => depth -= 1,
            Tok::Ident(_) | Tok::Ctor(_) | Tok::Comma | Tok::Dot => {}
            _ => break,
        }
        if depth == 0 {
            close = Some(k);
            break;
        }
    }
    Some(match close.and_then(|k| Some((k, code(toks, start, k + 1)?))) {
        Some((k, written)) => {
            let new = written.replace(['<', '['], "(").replace(['>', ']'], ")").replace(',', "");
            d.help(t!("write `{new}`", "écrivez `{new}`")).fix(Fix::replace(toks[start].span.to(toks[k].span), new, true)).boxed()
        }
        None => d.help(t!("write `List(Text)`", "écrivez `List(Text)`")).boxed(),
    })
}

fn is_type_name(name: &str) -> bool {
    matches!(name, "Int" | "Float" | "Text" | "Bool" | "List" | "Dict" | "Option" | "Result")
}

/// The help for a parameter given twice because its type is written after it,
/// or before it: `fn add(a int, b int)`.
pub fn repeated_type(name: Sym) -> Option<String> {
    let word = name.name();
    let ty = match &*word {
        "int" | "long" | "short" => "Int",
        "float" | "double" => "Float",
        "bool" | "boolean" => "Bool",
        "string" | "str" | "char" => "Text",
        _ => return None,
    };
    Some(t!(
        "the type of a parameter comes after a colon, and may be left out: `a: {ty}`, or just `a`",
        "le type d'un paramètre vient après deux-points, et n'est pas obligatoire : `a: {ty}`, ou seulement `a`"
    ))
}

// ----- signs ------------------------------------------------------------------

/// The error `d` of the parser, with all its helps: when the signs around it
/// say what was meant (`x =< 2`, `name := 3`, `10 : 2`, `type = 3`), its help
/// is that alone, instead of those of the sign where the parser stopped.
pub fn meant(toks: &[Token], places: &[Place], mut d: Box<Diagnostic>) -> Box<Diagnostic> {
    let Some(at) = d.span.filter(|_| d.code == "E001") else { return d };
    let i = index_of(toks, at);
    if toks[i].span.start != at.start {
        return d;
    }
    if let Some(new) = reserved_name(toks, i).or_else(|| one_expression(toks, places, i)) {
        return new;
    }
    let (start, end) = (line_start(toks, i), line_end(toks, i));
    let before = i.checked_sub(1).filter(|&b| b >= start);
    let found = match toks[i].tok {
        // `x =< 2`.
        Tok::Eq if i + 1 < end && toks[i + 1].tok == Tok::Lt && touch(&toks[i], &toks[i + 1]) => {
            Some((written_as("=<", "<="), Some(Fix::replace(toks[i].span.to(toks[i + 1].span), "<=", true))))
        }
        // `if x => 2 then`.
        Tok::FatArrow => {
            let test = toks[start..i].iter().rposition(|t| matches!(t.tok, Tok::If | Tok::While)).map(|k| start + k);
            let direct = test.is_some_and(|k| find(toks, k + 1, i + 1, |t| *t == Tok::FatArrow) == Some(i));
            let opened = find(toks, i, end, |t| matches!(t, Tok::Then | Tok::Do)).is_some();
            (direct && opened).then(|| (written_as("=>", ">="), Some(Fix::replace(toks[i].span, ">=", true))))
        }
        // `name := "Ada"`.
        Tok::Eq if before.is_some_and(|b| b == start + 1 && toks[b].tok == Tok::Colon && touch(&toks[b], &toks[i])) => {
            name_of(&toks[start].tok).map(|name| {
                let new = format!("{name} = {}", code(toks, i + 1, end).unwrap_or_else(|| "...".into()));
                (
                    t!("write `{new}`", "écrivez `{new}`"),
                    Some(Fix::replace(toks[i - 1].span.to(toks[i].span), if touch(&toks[start], &toks[i - 1]) { " =" } else { "=" }, true)),
                )
            })
        }
        Tok::Ident(_) | Tok::Colon | Tok::SlashSlash => address(toks, start, i),
        // `print(Hello world!)`, and not `if !ready`.
        Tok::Bang => {
            let after_value =
                before.is_some_and(|b| ends_value(&toks[b].tok) && (touch(&toks[b], &toks[i]) || i + 1 == end || closes(&toks[i + 1].tok)));
            if !after_value {
                return d;
            }
            d.helps.clear();
            d.fixes.clear();
            exclamation(toks, start, i).map(|help| (help, None))
        }
        _ => None,
    };
    if let Some((help, fix)) = found {
        d.helps = vec![help];
        d.fixes = fix.into_iter().collect();
    } else if toks[i].tok == Tok::Colon {
        not_a_block(toks, start, i, &mut d);
    }
    d
}

/// `type = "a"`, `end = 5`: a word of the language is not a name.
fn reserved_name(toks: &[Token], i: usize) -> Option<Box<Diagnostic>> {
    let at = if toks[i].tok == Tok::Eq { i.checked_sub(1)? } else { i };
    let word = lexer::keyword_text(&toks[at].tok)?;
    // (`print(`, then a line `end="")`: a named argument.)
    let inside = toks[..at].iter().map(|t| i32::from(opens(&t.tok)) - i32::from(closes(&t.tok))).sum::<i32>() > 0;
    if line_start(toks, at) != at || toks.get(at + 1)?.tok != Tok::Eq || inside {
        return None;
    }
    Some(
        Diagnostic::error("E001", t!("`{word}` is a word of the language, not a name", "`{word}` est un mot du langage, pas un nom"))
            .at(toks[at].span)
            .help(t!("choose another name, like `{word}_`", "choisissez un autre nom, comme `{word}_`"))
            .boxed(),
    )
}

/// `url = https://www.example.com`, whose token at `i` is one of `https`, `:` and `//`.
fn address(toks: &[Token], start: usize, i: usize) -> Option<(String, Option<Fix>)> {
    let is_one = |&k: &usize| {
        let Some([name, colon, slashes]) = toks.get(k..k + 3) else { return false };
        matches!(name.tok, Tok::Ident(_))
            && colon.tok == Tok::Colon
            && slashes.tok == Tok::SlashSlash
            && touch(name, colon)
            && touch(colon, slashes)
    };
    let first = (start.max(i.saturating_sub(2))..=i).find(is_one)?;
    let from = toks[first].span;
    let text = source::get(from.file)?.text.get(from.start as usize..)?.to_string();
    let text = text.split(|c: char| c.is_whitespace() || matches!(c, '"' | ')' | ']' | ',')).next()?;
    let whole = Span { end: from.start + text.len() as u32, ..from };
    Some((crate::check::quotes_help(text), Some(Fix::replace(whole, format!("\"{text}\""), true))))
}

/// `print(Hello world!)`, with the `!` at `i`: the text without its quotes.
fn exclamation(toks: &[Token], start: usize, i: usize) -> Option<String> {
    if !matches!(toks[i - 1].tok, Tok::Ident(_) | Tok::Ctor(_)) {
        return None;
    }
    let mut depth = 0i32;
    let open = (start..i).rev().find(|&k| {
        depth += i32::from(closes(&toks[k].tok)) - i32::from(opens(&toks[k].tok));
        depth < 0 || depth == 0 && toks[k].tok == Tok::Eq
    })?;
    let end = line_end(toks, i);
    let close = if toks[open].tok == Tok::Eq { end } else { find(toks, open + 1, end, closes)? };
    let text = code(toks, open + 1, close).filter(|text| !text.contains(['"', '{', '}', '\\']))?;
    Some(crate::check::quotes_help(&text))
}

/// The `:` at `i` was not meant to start a block when it is in the middle of a
/// line that is not the start of one: `print(10 : 2)`.
fn not_a_block(toks: &[Token], start: usize, i: usize, d: &mut Diagnostic) {
    let block = matches!(toks[start].tok, Tok::If | Tok::For | Tok::While | Tok::Fn | Tok::Match | Tok::Else | Tok::Test);
    let Some(k) = d.helps.iter().position(|h| *h == block_help()).filter(|_| i + 1 < line_end(toks, i) && !block) else { return };
    d.helps.remove(k);
    let number = |t: &Token| matches!(t.tok, Tok::Int(_) | Tok::Float(_));
    // (`12:30` is rather a time.)
    if i > start && number(&toks[i - 1]) && number(&toks[i + 1]) && !(touch(&toks[i - 1], &toks[i]) && touch(&toks[i], &toks[i + 1])) {
        if let (Some(a), Some(b)) = (code(toks, i - 1, i), code(toks, i + 1, i + 2)) {
            d.helps.push(t!("the sign that divides is `/`: `{a} / {b}`", "le signe qui divise est `/` : `{a} / {b}`"));
            d.fixes = vec![Fix::replace(toks[i].span, "/", false)];
        }
    }
}

/// `if x > 2:`, as in Python.
pub fn block_help() -> String {
    t!(
        "Rythme does not use `:` to start a block; see `rythme help syntax`",
        "Rythme n'utilise pas `:` pour commencer un bloc ; voir `rythme help syntax`"
    )
}
