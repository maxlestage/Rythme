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
                    let line = &toks[line_start(toks, i)..i];
                    let body = line.iter().rposition(|t| t.tok == Tok::Fn).is_some_and(|f| !line[f..].iter().any(|t| t.tok == Tok::Eq));
                    blocks += usize::from(body);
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

// ----- words of other languages -----------------------------------------------

/// The keyword of Rythme that this word translates: `si` is `if`.
fn keyword_for(word: &str) -> Option<&'static str> {
    Some(match word {
        "si" | "wenn" | "falls" => "if",
        "alors" | "entonces" | "dann" | "então" | "entao" | "allora" => "then",
        "sinon" | "sino" | "sonst" | "senão" | "senao" | "altrimenti" => "else",
        "fin" | "ende" | "fim" => "end",
        "pour" | "para" | "für" | "fuer" => "for",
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
    let new = keyword_for(word)?;
    if matches!(new, "and" | "or" | "in") {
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
        let s = name_of(&toks[i].tok)?;
        let single = (i == 0 || toks[i - 1].tok == Tok::Newline) && matches!(toks[i + 1].tok, Tok::Newline | Tok::Eof);
        let new = keyword_for(&s.name()).filter(|k| matches!(*k, "end" | "else"))?;
        (single && !values(s) && !defines_fn(toks, s)).then_some((toks[i].span, new))
    };
    match (index_of(toks, at)..toks.len()).find_map(alone) {
        Some((span, new)) => foreign_keyword(span, new),
        None => d,
    }
}

/// A line `fin` or `sinon`, read as an unknown name, at `span`: its help and its fix.
pub fn end_word(line: &str, span: Span) -> Option<(String, Fix)> {
    let new = keyword_for(line.trim()).filter(|k| matches!(*k, "end" | "else"))?;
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
    name_of(&words[0].tok)?;
    let words: Option<Vec<String>> = (start..eq).map(|i| code(toks, i, i + 1)).collect();
    Some((one_word(&words?.join("_"), sign, &value), None))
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
    let (left, right) = (between_commas(toks, start, eq)?, between_commas(toks, eq + 1, end)?);
    // `xs[0], xs[1] = xs[1], xs[0]`: two elements of one list.
    if let ([a, b], [v, w]) = (left.as_slice(), right.as_slice()) {
        let place = |part: &str| part.strip_suffix(']').and_then(|p| p.split_once('[')).map(|(xs, i)| (xs.to_string(), i.to_string()));
        if let (Some((xs, at_a)), Some((ys, at_b))) = (place(a), place(b)) {
            if xs != ys || xs.is_empty() || at_a.contains('[') || at_b.contains('[') {
                return None;
            }
            let set = if at_a.starts_with('"') { "put" } else { "set_at" };
            return Some(t!(
                "to change two elements, give the name a new list: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`",
                "pour changer deux éléments, donnez au nom une nouvelle liste : `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`"
            ));
        }
    }
    let names = left.len() == 1 || left.iter().all(|p| p.chars().all(|c| c.is_alphanumeric() || c == '_'));
    names.then(|| in_list(format!("{} = {}", list(&left), list(&right))))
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
    Some(t!(
        "a function cannot change `{total}`, it gives the new value back: `fn {name}({all}) = {total} {op} {added}`, then `{total} = {name}({all})`",
        "une fonction ne peut pas changer `{total}`, elle donne la nouvelle valeur : `fn {name}({all}) = {total} {op} {added}`, puis `{total} = {name}({all})`"
    ))
}

// ----- expressions ------------------------------------------------------------

/// No value where one is needed, at `i`, after an operator that wants one:
/// `x +` then `end` on the next line, `45 * 15%`.
pub fn missing_value(toks: &[Token], i: usize) -> Option<Diagnostic> {
    let before = toks[..i].iter().rposition(|t| t.tok != Tok::Newline)?;
    let last = matches!(toks[i].tok, Tok::End | Tok::Eof);
    let op = &toks[before];
    if op.tok == Tok::Percent && (last || closes(&toks[i].tok)) {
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
    let name = name_of(&toks.get(i.checked_sub(1)?)?.tok);
    match toks[i].tok {
        // `for i = 0; i < 10; i += 1`
        Tok::Eq => {
            let i = name?;
            Some((
                t!(
                    "to count, write `for {i} in 1..10 do` (10 is included), or `for {i} in 0..10 |> step_by(2) do` to count by 2; for another condition, use `while`",
                    "pour compter, écrivez `for {i} in 1..10 do` (10 est compris), ou `for {i} in 0..10 |> step_by(2) do` pour compter de 2 en 2 ; pour une autre condition, utilisez `while`"
                ),
                None,
            ))
        }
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

// ----- written types ----------------------------------------------------------

/// `List<Text>` or `Int?`, whose `<` or `?` is at `i`, right after the name of
/// the type at `start`.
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
    if toks[i].tok != Tok::Lt {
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
            Tok::Lt => depth += 1,
            Tok::Gt => depth -= 1,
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
            let new = written.replace('<', "(").replace('>', ")").replace(',', "");
            d.help(t!("write `{new}`", "écrivez `{new}`")).fix(Fix::replace(toks[start].span.to(toks[k].span), new, true)).boxed()
        }
        None => d.help(t!("write `List(Text)`", "écrivez `List(Text)`")).boxed(),
    })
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
