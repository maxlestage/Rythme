//! Hints for what other languages write another way, made from the text
//! around a mistake: a `//` comment, a default value, `print(x end="")`,
//! `{x:>5}` in a text... Each one gives the only help worth reading, with the
//! names of the program, instead of those of the parser, which knows only
//! the token where it stopped.

use crate::ast::{BinOp, Expr, ExprKind};
use crate::diagnostic::{Diagnostic, Fix};
use crate::fix;
use crate::lexer::{self, StrPart, Tok, Token};
use crate::source::{self, Span};

/// The error for an unknown name, for the `name` of `value.name(...)`.
pub fn no_method(d: &mut Diagnostic, name: crate::symbol::Sym) {
    d.message = t!("no function named `{}`", "aucune fonction nommée `{}`", name);
    d.notes.push(t!("`value.{0}(...)` calls `{0}(value ...)`", "`valeur.{0}(...)` appelle `{0}(valeur ...)`", name));
    if &*name.name() == "exec" {
        d.helps = crate::suggest::method_hint("exec").into_iter().collect();
    }
    rewrite(d);
}

/// Rewrites the helps of `d` when the text around it says what was meant.
/// `true`: `d` has all its helps and fixes.
pub fn rewrite(d: &mut Diagnostic) -> bool {
    if !matches!(d.code, "E001" | "E002" | "E003" | "E018" | "W005") {
        return false;
    }
    let Some(span) = d.span else { return false };
    let Some(file) = source::get(span.file) else { return false };
    let c = Code { text: &file.text, file: span.file, s: span.start as usize, e: span.end as usize };
    if c.text.get(c.s..c.e).is_none() || c_loop(d, &c) || comment(d, &c) || multiplied_by_x(d, &c) {
        return c.text.get(c.s..c.e).is_some();
    }
    match d.code {
        "E001" => repeated(d, &c) || regex(d, &c) || format_spec(d, &c) || c.tokens().is_some_and(|(toks, i)| syntax(d, &c, &toks, i)),
        "E002" => regex(d, &c),
        "E018" => regex(d, &c) || format_spec(d, &c) || power(d, &c),
        _ if c.text[..c.s].ends_with('.') => taken_out(d, &c) || reduce(d, &c) || random(d, &c),
        "E003" => power(d, &c) || c.tokens().is_some_and(|(toks, i)| inner_quotes(d, &c, &toks, i) || word(d, &c, &toks, i)),
        _ => false,
    }
}

/// The program, and the place of the mistake in it.
struct Code<'a> {
    text: &'a str,
    file: u32,
    s: usize,
    e: usize,
}

impl Code<'_> {
    fn span(&self, start: usize, end: usize) -> Span {
        Span::new(self.file, start, end)
    }

    fn word(&self) -> &str {
        &self.text[self.s..self.e]
    }

    /// The text from the start of the line to `at`, and from there to its end.
    fn line(&self, at: usize) -> (&str, &str) {
        let start = self.text[..at].rfind('\n').map_or(0, |i| i + 1);
        let end = self.text[at..].find('\n').map_or(self.text.len(), |i| at + i);
        (&self.text[start..at], self.text[at..end].trim_end())
    }

    /// The tokens around the mistake (those of the `{...}` when it is in one),
    /// and the place of its own.
    fn tokens(&self) -> Option<(Vec<Token>, usize)> {
        around(lexer::lex(self.text, u32::MAX).ok()?.tokens, self.s)
    }

    /// The code from one token to another, both included.
    fn code(&self, toks: &[Token], from: usize, to: usize) -> &str {
        if from > to {
            return "";
        }
        self.text.get(toks[from].span.start as usize..toks[to].span.end as usize).unwrap_or("")
    }

    /// The same, when it is short enough to be shown in a help.
    fn short(&self, toks: &[Token], from: usize, to: usize) -> Option<&str> {
        let code = self.code(toks, from, to);
        (!code.is_empty() && code.len() <= 40 && !code.contains('\n')).then_some(code)
    }
}

fn around(toks: Vec<Token>, at: usize) -> Option<(Vec<Token>, usize)> {
    if let Some(i) = toks.iter().position(|t| t.span.start as usize == at && t.tok != Tok::Newline) {
        return Some((toks, i));
    }
    let inside = toks.into_iter().find(|t| (t.span.start as usize) < at && at < t.span.end as usize)?;
    let Tok::Str(parts) = inside.tok else { return None };
    parts.into_iter().find_map(|p| match p {
        StrPart::Code(toks) => around(toks, at),
        StrPart::Lit(_) => None,
    })
}

fn only(d: &mut Diagnostic, help: String) -> bool {
    d.helps = vec![help];
    d.fixes.clear();
    true
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where `what` starts in the line, out of the texts.
fn outside_texts(line: &str, what: &str) -> Option<usize> {
    let (mut in_text, mut escaped) = (false, false);
    for (i, c) in line.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_text => escaped = true,
            '"' => in_text = !in_text,
            '#' if !in_text => return None,
            _ if !in_text && line[i..].starts_with(what) => return Some(i),
            _ => {}
        }
    }
    None
}

/// `for (let i = 0; i < 10; i++) {`, `for (const x of xs) {`, `for (String s : names) {`:
/// a loop of JavaScript, C or Java, written as the loop of Rythme.
fn c_loop(d: &mut Diagnostic, c: &Code) -> bool {
    if !matches!(d.code, "E001" | "E018") {
        return false;
    }
    let (before, after) = c.line(c.s);
    let line = format!("{before}{after}");
    let Some(inside) = line.trim_start().strip_prefix("for").and_then(|rest| rest.trim_start().strip_prefix('(')) else { return false };
    let open = line.len() - inside.len();
    let mut depth = 0;
    let Some(close) = inside.find(|ch| {
        depth += i32::from(ch == '(') - i32::from(ch == ')');
        depth < 0
    }) else {
        return false;
    };
    // (An error further on is another one.)
    if before.len() + 1 < open || before.len() > open + close + 2 {
        return false;
    }
    let word = |s: &str| s[..s.find(|ch| !is_name_char(ch)).unwrap_or(s.len())].to_string();
    let mut rest = inside[..close].trim();
    loop {
        let first = word(rest);
        let next = rest[first.len()..].trim_start();
        let named = next.starts_with(|ch: char| ch.is_alphabetic() || matches!(ch, '_' | '['));
        if first.is_empty() || !named || matches!(word(next).as_str(), "of" | "in") {
            break;
        }
        rest = next;
    }
    // `[key, value]`, or a name.
    let name = rest.find(']').filter(|_| rest.starts_with('[')).map_or_else(|| word(rest), |end| rest[..=end].to_string());
    if !name.starts_with(|ch: char| ch.is_alphabetic() || matches!(ch, '_' | '[')) {
        return false;
    }
    let tail = rest[name.len()..].trim();
    // (In JavaScript, `let i in xs` gives the places, not the elements.)
    if let Some(list) =
        tail.strip_prefix("of ").or(tail.strip_prefix(':')).map(str::trim).filter(|list| !list.is_empty() && list.len() <= 40)
    {
        let new = format!("for {name} in {list} do ... end");
        return only(d, t!("write `{new}`", "écrivez `{new}`"));
    }
    let Some(tail) = tail.strip_prefix('=') else { return false };
    let parts: Vec<&str> = tail.split(';').map(str::trim).collect();
    let [from, test, step] = parts.as_slice() else { return false };
    let count = || {
        let simple = |s: &str| !s.is_empty() && s.chars().all(is_name_char);
        let test = test.strip_prefix(name.as_str())?.trim_start().strip_prefix('<')?;
        let last = test.strip_prefix('=').unwrap_or(test).trim();
        let step: String = step.chars().filter(|ch| !ch.is_whitespace()).collect();
        let by = match step.strip_prefix(&format!("{name}+=")) {
            _ if step == format!("{name}++") || step == format!("++{name}") || step == format!("{name}={name}+1") => 1,
            by => by?.parse::<u32>().ok().filter(|&by| by > 0)?,
        };
        if !simple(from) || !simple(last) {
            return None;
        }
        let last = match last.parse::<u32>() {
            _ if test.starts_with('=') => last.to_string(),
            Ok(n) => n.checked_sub(1).filter(|&n| from.parse::<u32>().is_ok_and(|from| from <= n))?.to_string(),
            Err(_) => format!("{last} - 1"),
        };
        let by = if by == 1 { String::new() } else { format!(" |> step_by({by})") };
        Some(format!("for {name} in {from}..{last}{by} do ... end"))
    };
    match count() {
        Some(new) => only(d, t!("write `{new}`", "écrivez `{new}`")),
        None => only(d, crate::mistakes::count_help(&name)),
    }
}

// ----- characters ------------------------------------------------------------

/// `x = 7 // seven`, `// print the list`, `/* hello */`: a comment starts with `#`.
fn comment(d: &mut Diagnostic, c: &Code) -> bool {
    if d.code == "W005" || !d.secondary.is_empty() {
        return false;
    }
    let (before, after) = c.line(c.s);
    let line = format!("{before}{after}");
    let start = c.s - before.len();
    let note = |at: usize| {
        let words = line[at + 2..].trim_start_matches(['/', '*']).trim_end_matches(['/', '*']).trim();
        if words.is_empty() || words.chars().count() > 40 {
            "...".to_string()
        } else {
            words.to_string()
        }
    };
    if let Some(at) = outside_texts(&line, "/*").filter(|&at| at <= before.len()) {
        let words = note(at);
        return only(d, t!("a comment starts with `#`: `# {words}`", "un commentaire commence par `#` : `# {words}`"));
    }
    let Some(at) = outside_texts(&line, "//").filter(|&at| at <= before.len()) else { return false };
    let words = note(at);
    let slashes = line[at..].chars().take_while(|&ch| ch == '/').count();
    let fix = Fix::replace(c.span(start + at, start + at + slashes), "#", line[..at].trim().is_empty());
    if line[..at].trim().is_empty() {
        // (The line before may go on with `// 2`: then a number follows it.)
        if d.code == "E003" && words.starts_with(|ch: char| ch.is_ascii_digit()) {
            return false;
        }
        only(d, t!("a comment starts with `#`: `# {words}`", "un commentaire commence par `#` : `# {words}`"));
        d.fixes.push(fix);
        return true;
    }
    // After some code, `//` divides: only when what follows reads as words.
    let help = t!(
        "`//` is the whole division; a comment starts with `#`: `# {words}`",
        "`//` est la division entière ; un commentaire commence par `#` : `# {words}`"
    );
    let between = before.get(at + slashes..).unwrap_or("").trim();
    match d.code {
        "E003" if between.is_empty() => {
            // `total // cuont`: the name of the program that was meant is better.
            let close = d.fixes.first().and_then(|f| f.edits.first()).map(|(_, new)| new.clone());
            let own = |new: &str| crate::builtins::lookup(new).is_none() || c.text.split(|ch| !is_name_char(ch)).any(|w| w == new);
            if close.is_some_and(|new| own(&new)) || unclosed(&line[..at]) {
                return false;
            }
            // `total // n`: maybe a division by a name that is not defined yet.
            let left = line[..at].trim_end().rsplit(|ch: char| !is_name_char(ch)).next().unwrap_or("");
            if d.fixes.is_empty() && left.starts_with(|ch: char| ch.is_alphabetic()) {
                d.helps.push(help);
                return false;
            }
            only(d, help);
        }
        "E001" | "E018" if !between.is_empty() => {
            let words = between.chars().all(|ch| ch.is_alphabetic() || ch == ' ');
            let goes_on = after.starts_with(|ch: char| ch.is_alphanumeric() || matches!(ch, '\'' | '’' | '!'));
            if !words || !goes_on || unclosed(&line[..at]) {
                return false;
            }
            only(d, help);
        }
        _ => return false,
    }
    d.fixes.push(fix);
    true
}

/// Does the line open a bracket that it does not close?
fn unclosed(line: &str) -> bool {
    let (mut depth, mut in_text) = (0i32, false);
    for ch in line.chars() {
        match ch {
            '"' => in_text = !in_text,
            '(' | '[' | '{' if !in_text => depth += 1,
            ')' | ']' | '}' if !in_text => depth -= 1,
            _ => {}
        }
    }
    depth > 0
}

/// `12 x 12`: `x` is not the sign of a multiplication.
fn multiplied_by_x(d: &mut Diagnostic, c: &Code) -> bool {
    if !matches!(c.word(), "x" | "X") || !matches!(d.code, "E001" | "E003") {
        return false;
    }
    let (before, after) = (c.line(c.s).0, c.line(c.e).1);
    let left = before.trim_end().rsplit(|ch: char| !is_name_char(ch) && ch != '.').next().unwrap_or("");
    let right = after.trim_start().split(|ch: char| !is_name_char(ch) && ch != '.').next().unwrap_or("");
    let number = |w: &str| w.starts_with(|ch: char| ch.is_ascii_digit());
    // In a list or a call, `(a x b)` may be three values.
    if !before.ends_with(' ') || !after.starts_with(' ') || !number(left) || !number(right) {
        return false;
    }
    d.secondary.clear();
    only(d, times_help(&[left, right]));
    d.fixes.push(Fix::replace(c.span(c.s, c.e), "*", false));
    true
}

/// `12x12`: what to write to multiply.
pub fn times_help(numbers: &[&str]) -> String {
    let product = numbers.join(" * ");
    t!("the sign that multiplies is `*`: `{product}`", "le signe qui multiplie est `*` : `{product}`")
}

/// `/o/g` where a value starts: a regex of JavaScript, Ruby or Perl.
fn regex(d: &mut Diagnostic, c: &Code) -> bool {
    let (before, after) = c.line(c.s);
    let line = format!("{before}{after}");
    let mut open = None;
    for (i, _) in line.match_indices('/').take_while(|(i, _)| *i <= before.len()) {
        let lead = line[..i].trim_end();
        let starts = lead.is_empty() || lead.ends_with(['(', '[', '{', ',', '=', ':']) || lead.ends_with(" in") || lead.ends_with("if");
        if starts && !line[i + 1..].starts_with(['/', '*', ' ', '=']) && !in_text(&line, i) {
            open = Some(i);
            break;
        }
    }
    let Some(open) = open else { return false };
    let (mut close, mut class, mut escaped) = (None, false, false);
    for (i, ch) in line[open + 1..].char_indices() {
        match ch {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '[' => class = true,
            ']' => class = false,
            '/' if !class => {
                close = Some(open + 1 + i);
                break;
            }
            _ => {}
        }
    }
    let Some(close) = close.filter(|&close| close > before.len() || open == before.len()) else { return false };
    let flags: String = line[close + 1..].chars().take_while(|&ch| is_name_char(ch)).collect();
    // `/home/ada/file.txt` is not a regex.
    if flags.len() > 3 || !flags.chars().all(|ch| "gimsuy".contains(ch)) {
        return false;
    }
    let body = line[open + 1..close].replace("\\/", "/").replace('\\', "\\\\").replace('"', "\\\"");
    let body = body.replace('{', "\\{").replace('}', "\\}");
    let text = format!("\"{}{body}\"", if flags.contains('i') { "(?i)" } else { "" });
    d.incomplete = false;
    only(
        d,
        t!(
            "a regex is a text: write `{text}`, and give it to `matches`, `find_all` or `replace_all` (see `rythme help regex`)",
            "une regex est un texte : écrivez `{text}`, et donnez-la à `matches`, `find_all` ou `replace_all` (voir `rythme help regex`)"
        ),
    )
}

/// `"\\d{2,5}"`, stopped at the comma: the braces of a regex, read as those of a value.
fn repeated(d: &mut Diagnostic, c: &Code) -> bool {
    let (before, after) = c.line(c.s);
    let line = format!("{before}{after}");
    let start = c.s - before.len();
    let digits = |s: &str| s.chars().all(|ch| ch.is_ascii_digit());
    // The start and the end of `{2,5}`, at the `{`, after something that can be repeated.
    let braces = |open: usize| {
        let inside = line[open..].strip_prefix('{')?;
        let inside = &inside[..inside.find('}')?];
        let (min, max) = inside.split_once(',').unwrap_or((inside, ""));
        let after = line[..open].ends_with(|ch: char| ch.is_alphanumeric() || matches!(ch, ']' | ')' | '.'));
        (after && !min.is_empty() && digits(min) && digits(max)).then_some(open + inside.len() + 1)
    };
    let Some(open) = before.rfind('{').filter(|&i| c.word() == "," && in_text(&line, i)) else { return false };
    if braces(open).is_none() {
        return false;
    }
    let quote = |i: &usize| line[*i..].starts_with('"');
    let Some(first) = (0..open).rev().filter(|&i| line.is_char_boundary(i)).find(|i| quote(i) && !in_text(&line, *i)) else { return false };
    let Some(last) = (open..line.len()).filter(|&i| line.is_char_boundary(i)).find(|i| quote(i) && !in_text(&line, i + 1)) else {
        return false;
    };
    let (mut new, mut edits, mut from) = (String::new(), Vec::new(), first);
    for (at, _) in line[..last].match_indices('{').filter(|(at, _)| *at > first) {
        let Some(close) = braces(at) else { continue };
        new.push_str(&format!("{}\\{{{}\\}}", &line[from..at], &line[at + 1..close]));
        from = close + 1;
        edits.push((c.span(start + at, start + at + 1), "\\{".to_string()));
        edits.push((c.span(start + close, start + close + 1), "\\}".to_string()));
    }
    new.push_str(&line[from..=last]);
    let shown = format!("\\{{{}\\}}", &line[open + 1..braces(open).unwrap_or(open + 1)]);
    let title = t!("Replace with `{new}`", "Remplacer par `{new}`");
    only(
        d,
        t!(
            "in a text, the braces of a regex are written `{shown}`: `{new}`",
            "dans un texte, les accolades d'une regex s'écrivent `{shown}` : `{new}`"
        ),
    );
    d.fixes.push(Fix { title, edits, safe: true });
    true
}

/// Is the byte `at` of the line in a text?
fn in_text(line: &str, at: usize) -> bool {
    let (mut inside, mut escaped) = (false, false);
    for ch in line[..at].chars() {
        match ch {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => inside = !inside,
            _ => {}
        }
    }
    inside
}

/// `"{n:>5}"`, a value and its format in Python: `"{format(n ">5")}"`.
fn format_spec(d: &mut Diagnostic, c: &Code) -> bool {
    let (before, after) = c.line(c.s);
    let line = format!("{before}{after}");
    let start = c.s - before.len();
    let Some(open) = before.rfind('{').filter(|&i| in_text(&line, i)) else { return false };
    let Some(close) = line[open..].find('}').map(|i| open + i) else { return false };
    let Some((value, spec)) = line[open + 1..close].split_once(':') else { return false };
    let value = value.trim();
    if before.len() < open + 1 + value.len()
        || value.starts_with('"')
        || value.contains('{')
        || !crate::builtins::is_format_spec(spec)
        || spec.is_empty()
        || spec.starts_with(' ')
    {
        return false;
    }
    // `{x:.2f}`: the function `text` is enough.
    let digits = spec.strip_prefix('.').and_then(|s| s.strip_suffix('f'));
    let call = |value: &str| match digits {
        Some(n) => format!("{{text({value} {n})}}"),
        None => format!("{{format({value} \"{spec}\")}}"),
    };
    let new = call(if value.is_empty() { "x" } else { value });
    // `{a:1}`, `{a:b}`: maybe braces meant literally.
    let maybe_braces = !value.is_empty() && (spec.chars().all(|ch| ch.is_ascii_digit()) || spec.chars().all(char::is_alphabetic));
    let braces = d.helps.iter().find(|h| maybe_braces && h.contains("\\{")).cloned();
    only(
        d,
        t!(
            "to choose how a value is written in a text, use a function: `{new}`",
            "pour choisir comment une valeur s'écrit dans un texte, utilisez une fonction : `{new}`"
        ),
    );
    d.helps.extend(braces);
    if !value.is_empty() {
        d.fixes.push(Fix::replace(c.span(start + open, start + close + 1), call(value), !maybe_braces));
    }
    true
}

// ----- tokens ----------------------------------------------------------------

/// The errors of the parser, at the token `i`.
fn syntax(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    line_end(d, c, toks, i)
        || named_values(d, c, toks, i)
        || change_in_fn(d, c, toks, i)
        || open_range(d, toks, i)
        || repeated_value(d, c, toks, i)
        || shovel(d, c, toks, i)
        || arrow(d, c, toks, i)
        || inner_quotes(d, c, toks, i)
        || dot_text(d, c, toks, i)
}

fn tok(toks: &[Token], i: Option<usize>) -> Option<&Tok> {
    toks.get(i?).map(|t| &t.tok)
}

fn name(toks: &[Token], i: Option<usize>) -> Option<String> {
    match tok(toks, i)? {
        Tok::Ident(s) | Tok::Ctor(s) => Some(s.name().to_string()),
        _ => None,
    }
}

fn opens(t: &Tok) -> bool {
    matches!(t, Tok::LParen | Tok::LBracket | Tok::LBrace)
}

fn closes(t: &Tok) -> bool {
    matches!(t, Tok::RParen | Tok::RBracket | Tok::RBrace)
}

/// The bracket still open before the token `i`, on its line.
fn opener(toks: &[Token], i: usize) -> Option<usize> {
    let mut depth = 0;
    for j in (0..i).rev() {
        match &toks[j].tok {
            Tok::Newline => return None,
            t if closes(t) => depth += 1,
            t if opens(t) && depth == 0 => return Some(j),
            t if opens(t) => depth -= 1,
            _ => {}
        }
    }
    None
}

/// The bracket that closes the one at `open`, on its line.
fn closer(toks: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0;
    for (j, t) in toks.iter().enumerate().skip(open + 1) {
        match &t.tok {
            Tok::Newline | Tok::Eof => return None,
            t if closes(t) && depth == 0 => return Some(j),
            t if closes(t) => depth -= 1,
            t if opens(t) => depth += 1,
            _ => {}
        }
    }
    None
}

/// Does the token `j` touch the one before it, as in `f(`, `xs[`?
fn touches(toks: &[Token], j: usize) -> bool {
    j > 0 && toks[j - 1].span.end == toks[j].span.start
}

/// Where the value that starts at `from` ends: before a comma, a closing
/// bracket, the end of the line, or a new value after a space.
fn value_end(toks: &[Token], from: usize) -> usize {
    let mut depth = 0;
    let mut j = from;
    while let Some(t) = toks.get(j) {
        match &t.tok {
            Tok::Newline | Tok::Eof => break,
            Tok::Comma if depth == 0 => break,
            t if closes(t) && depth == 0 => break,
            t if closes(t) => depth -= 1,
            t if opens(t) => depth += 1,
            _ => {}
        }
        j += 1;
    }
    j.saturating_sub(1).max(from)
}

/// `print(x end="")` and `print(a b sep=",")` of Python.
fn line_end(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    let at = if toks[i].tok == Tok::Eq { i.saturating_sub(1) } else { i };
    if tok(toks, Some(at + 1)) != Some(&Tok::Eq) {
        return false;
    }
    let ends = toks[at].tok == Tok::End;
    let Some(open) = opener(toks, at) else { return false };
    if name(toks, open.checked_sub(1)).as_deref() != Some("print") {
        // `f(x end=3)`: this `end` closes nothing, and was not meant to.
        return ends && toks[open].tok == Tok::LParen && only(d, fix::named_arguments_help());
    }
    let given = toks.get(at + 2).filter(|t| matches!(&t.tok, Tok::Str(p) if matches!(&p[..], [StrPart::Lit(_)])));
    let given = given.map_or("", |t| c.text.get(t.span.start as usize + 1..t.span.end as usize - 1).unwrap_or(""));
    let mut last = at.saturating_sub(1);
    if toks[last].tok == Tok::Comma {
        last -= 1;
    }
    if name(toks, Some(at)).as_deref() == Some("sep") {
        let values = c.short(toks, open + 1, last).unwrap_or("a b");
        let sep = if given.is_empty() { "" } else { given };
        return only(
            d,
            t!(
                "`print` puts a space between the values; to put something else, join them first: `print(join([{values}] \"{sep}\"))`",
                "`print` met une espace entre les valeurs ; pour mettre autre chose, joignez-les d'abord : `print(join([{values}] \"{sep}\"))`"
            ),
        );
    }
    if !ends {
        return false;
    }
    if given == "\\n" {
        let values = c.short(toks, open + 1, last).unwrap_or("...");
        return only(
            d,
            t!(
                "`print` already goes to the next line: write `print({values})`",
                "`print` passe déjà à la ligne : écrivez `print({values})`"
            ),
        );
    }
    // What is written each time: `"*"`, or `"{i} "`.
    let piece = match (&toks[last].tok, last == open + 1) {
        (Tok::Str(_), true) => {
            let text = c.code(toks, last, last);
            text.strip_suffix('"').map(|t| format!("{t}{given}\""))
        }
        (Tok::Ident(s), true) if given.is_empty() => Some(s.name().to_string()),
        // `print("n:", n, end=" ")`: `"n: {n} "`.
        _ => {
            let values = toks[open + 1..=last].iter().enumerate().filter(|(_, t)| t.tok != Tok::Comma);
            let written = values.map(|(k, t)| {
                let code = c.code(toks, open + 1 + k, open + 1 + k);
                match t.tok {
                    Tok::Str(_) => code.strip_prefix('"')?.strip_suffix('"').map(str::to_string),
                    Tok::Ident(_) | Tok::Int(_) | Tok::Float(_) => Some(format!("{{{code}}}")),
                    _ => None,
                }
            });
            written.collect::<Option<Vec<_>>>().map(|w| format!("\"{}{given}\"", w.join(" ")))
        }
    };
    let piece = piece.filter(|p| p != "\"\"" && p.len() <= 40 && !p.contains('\n')).unwrap_or_else(|| "\"*\"".into());
    only(
        d,
        t!(
            "`print` always goes to the next line: build the whole line first, then print it:\n  line = \"\"\n  for i in 1..3 do line += {piece}\n  print(line)",
            "`print` passe toujours à la ligne : construisez d'abord toute la ligne, puis affichez-la :\n  ligne = \"\"\n  for i in 1..3 do ligne += {piece}\n  print(ligne)"
        ),
    )
}

/// `Item(name: "a" qty: 1)`: the arguments have no names.
fn named_values(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    if toks[i].tok != Tok::Colon || !matches!(tok(toks, i.checked_sub(1)), Some(Tok::Ident(_))) {
        return false;
    }
    let Some(open) = opener(toks, i).filter(|&o| toks[o].tok == Tok::LParen && touches(toks, o)) else { return false };
    let (Some(f), Some(close)) = (name(toks, open.checked_sub(1)), closer(toks, open)) else { return false };
    // `area(w: Int) = w * w`: a function without its `fn`, not a call.
    let definition = matches!(tok(toks, Some(close + 1)), Some(Tok::Eq | Tok::Arrow | Tok::LBrace | Tok::Colon));
    if definition || matches!(tok(toks, open.checked_sub(2)), Some(Tok::Fn)) {
        return false;
    }
    let mut args: Vec<(Option<String>, &str)> = Vec::new();
    let mut j = open + 1;
    while j < close {
        let named = matches!(toks[j].tok, Tok::Ident(_)) && toks[j + 1].tok == Tok::Colon;
        let label = named.then(|| name(toks, Some(j))).flatten();
        let from = if named { j + 2 } else { j };
        // Up to a comma, or the next `name:`.
        let mut to = value_end(toks, from).min(close - 1);
        let mut depth = 0;
        for k in from..to {
            match &toks[k].tok {
                t if opens(t) => depth += 1,
                t if closes(t) => depth -= 1,
                Tok::Ident(_) if k > from && depth == 0 && toks[k + 1].tok == Tok::Colon => {
                    to = k - 1;
                    break;
                }
                _ => {}
            }
        }
        args.push((label, if from < close { c.code(toks, from, to) } else { "" }));
        j = to + 1;
        if toks[j].tok == Tok::Comma {
            j += 1;
        }
    }
    // In the order of the definition, when the program has it.
    if let Some(order) = parameters(toks, &f) {
        if args.iter().all(|(n, _)| n.as_ref().is_some_and(|n| order.contains(n))) {
            args.sort_by_key(|(n, _)| order.iter().position(|o| Some(o) == n.as_ref()));
        }
    }
    let call = format!("{f}({})", args.iter().map(|(_, v)| *v).collect::<Vec<_>>().join(" "));
    if call.len() > 60 || call.contains('\n') {
        return only(d, fix::named_arguments_help());
    }
    only(
        d,
        t!(
            "Rythme has no named arguments (`name: value`): give only the values, in order: `{call}`",
            "Rythme n'a pas d'arguments nommés (`nom: valeur`) : donnez seulement les valeurs, dans l'ordre : `{call}`"
        ),
    )
}

/// The names of the fields of the constructor `f`, or of the parameters of
/// the function `f`, where the program defines it.
fn parameters(toks: &[Token], f: &str) -> Option<Vec<String>> {
    let defined = |j: usize| match &toks[j].tok {
        Tok::Ident(s) => &*s.name() == f && tok(toks, j.checked_sub(1)) == Some(&Tok::Fn),
        // `type Item = Item(`, `| Other(`.
        Tok::Ctor(s) => &*s.name() == f && matches!(tok(toks, j.checked_sub(1)), Some(Tok::Eq | Tok::Bar | Tok::Newline)),
        _ => false,
    };
    let open = (0..toks.len()).find(|&j| defined(j) && tok(toks, Some(j + 1)) == Some(&Tok::LParen))? + 1;
    let (mut names, mut depth) = (Vec::new(), 0);
    for j in open + 1..closer(toks, open)? {
        match &toks[j].tok {
            t if opens(t) => depth += 1,
            t if closes(t) => depth -= 1,
            Tok::Ident(s) if depth == 0 && toks[j - 1].tok != Tok::Colon => names.push(s.name().to_string()),
            _ => {}
        }
    }
    Some(names)
}

/// `each(xs fn(x) = total += x)`, `each(0..2 fn(i) = xs[i] = 0)`: a loop changes `total`, a function does not.
fn change_in_fn(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    let sign = match toks[i].tok {
        Tok::Eq => "=",
        Tok::PlusEq => "+=",
        Tok::MinusEq => "-=",
        Tok::StarEq => "*=",
        Tok::SlashEq => "/=",
        _ => return false,
    };
    // Where `total`, `p.score` or `xs[i]` starts.
    let mut at = i;
    loop {
        at = match tok(toks, at.checked_sub(1)) {
            Some(Tok::RBracket) => match opener(toks, at - 1) {
                Some(open) => open,
                None => return false,
            },
            Some(Tok::Ident(_)) if at >= 2 && toks[at - 2].tok == Tok::Dot => at - 2,
            Some(Tok::Ident(_)) => break,
            _ => return false,
        };
    }
    if at < 5 || toks[at - 2].tok != Tok::Eq || toks[at - 3].tok != Tok::RParen {
        return false;
    }
    let part = i - at > 1;
    let (sign_at, i) = (i, at);
    let Some(open) = opener(toks, i - 3).filter(|&o| tok(toks, o.checked_sub(1)) == Some(&Tok::Fn)) else { return false };
    let Some(call) = opener(toks, i).filter(|&o| toks[o].tok == Tok::LParen) else { return false };
    let target = name(toks, Some(i - 1)).unwrap_or_default();
    let f = name(toks, call.checked_sub(1));
    let params: Vec<String> = (open + 1..i - 3).filter_map(|j| name(toks, Some(j))).collect();
    // `filter(xs fn(x) = x = 2)`: a comparison.
    let its_own = params.contains(&target);
    if sign == "=" && (its_own && !part || f.as_deref() != Some("each")) {
        return only(d, t!("to compare two values, use `==`", "pour comparer deux valeurs, utilisez `==`"));
    }
    // The list: `each(xs fn...)`, `xs.each(fn...)`.
    let list = if open - 2 > call {
        let last = if toks[open - 2].tok == Tok::Comma { open - 3 } else { open - 2 };
        c.short(toks, call + 1, last)
    } else if call >= 3 && toks[call - 2].tok == Tok::Dot {
        // The value before the `.`, when it is one name, one list or one range between brackets.
        let end = call - 3;
        let start = if closes(&toks[end].tok) { opener(toks, end) } else { Some(end) };
        let alone = |s: usize| {
            !touches(toks, s)
                || !matches!(toks[s - 1].tok, Tok::Ident(_) | Tok::Ctor(_) | Tok::RParen | Tok::RBracket | Tok::Dot | Tok::Question)
        };
        start.filter(|&s| alone(s)).and_then(|s| c.short(toks, s, end))
    } else {
        None
    };
    // `each(enemies fn(e) = e.hp -= 1)`: the same loop would only change `e`.
    if its_own {
        let value = c.short(toks, sign_at + 1, value_end(toks, sign_at + 1)).unwrap_or("...");
        let part = if part { c.short(toks, i, sign_at - 1).unwrap_or(".x") } else { "" };
        let named = |l: &&str| !l.is_empty() && l.chars().all(|c| c.is_alphanumeric() || c == '_');
        let first = list.filter(|l| !named(l)).map(|l| format!("xs = {l}\n  ")).unwrap_or_default();
        let xs = list.filter(named).unwrap_or("xs");
        let code = first + &crate::check::by_index(xs, &target, &format!("{part} {sign} {value}"));
        return only(
            d,
            t!(
                "a function cannot change `{target}`, a name of its own: change the list, in a loop:\n  {code}",
                "une fonction ne peut pas changer `{target}`, un nom à elle : changez la liste, dans une boucle :\n  {code}"
            ),
        );
    }
    let list = list.unwrap_or("xs");
    let x = params.first().filter(|_| params.len() == 1).cloned().unwrap_or_else(|| "x".into());
    let value = c.short(toks, sign_at + 1, value_end(toks, sign_at + 1)).unwrap_or("...");
    let target = c.short(toks, i - 1, sign_at - 1).unwrap_or(&target);
    only(
        d,
        t!(
            "a function cannot change `{target}`: use a loop:\n  for {x} in {list} do {target} {sign} {value}",
            "une fonction ne peut pas changer `{target}` : utilisez une boucle :\n  for {x} in {list} do {target} {sign} {value}"
        ),
    )
}

/// `queue[1..]` and `queue[..2]`: a part of a list, as in Rust.
fn open_range(d: &mut Diagnostic, toks: &[Token], i: usize) -> bool {
    let open = match toks[i].tok {
        Tok::RBracket if i > 1 && toks[i - 1].tok == Tok::DotDot => opener(toks, i),
        Tok::DotDot => i.checked_sub(1).filter(|&j| toks[j].tok == Tok::LBracket),
        _ => None,
    };
    // An index, not a list: its `[` touches the value before it.
    let index = |o: usize| touches(toks, o) && matches!(toks[o - 1].tok, Tok::Ident(_) | Tok::RParen | Tok::RBracket | Tok::Str(_));
    open.is_some_and(index) && only(d, fix::slice_help())
}

/// `xs << 4`, as in Ruby: `xs = push(xs 4)`.
fn shovel(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    if i < 2 || toks[i].tok != Tok::Lt || toks[i - 1].tok != Tok::Lt || !touches(toks, i) {
        return false;
    }
    let (Some(list), Some(value)) = (name(toks, Some(i - 2)), c.short(toks, i + 1, value_end(toks, i + 1))) else { return false };
    let new = format!("push({list} {value})");
    let starts = i == 2 || matches!(toks[i - 3].tok, Tok::Newline | Tok::Do | Tok::Then | Tok::Else | Tok::Arrow);
    if !starts || list == "cout" {
        return list != "cout"
            && matches!(toks[i - 3].tok, Tok::Eq | Tok::LParen)
            && only(d, t!("to add an element to a list, write `{new}`", "pour ajouter un élément à une liste, écrivez `{new}`"));
    }
    let new = format!("{list} = {new}");
    only(d, t!("to add an element to a list, write `{new}`", "pour ajouter un élément à une liste, écrivez `{new}`"));
    d.fixes.push(Fix::replace(toks[i - 2].span.to(toks[value_end(toks, i + 1)].span), new, false));
    true
}

/// `note >= 10 and < 15`: the value is written on both sides.
fn repeated_value(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    let comparison = |t: &Tok| matches!(t, Tok::Lt | Tok::Le | Tok::Gt | Tok::Ge | Tok::EqEq | Tok::NotEq);
    if !comparison(&toks[i].tok) || i < 4 {
        return false;
    }
    let word = match toks[i - 1].tok {
        Tok::And => "and",
        Tok::Or => "or",
        _ => return false,
    };
    // Back to the comparison before the word, then to the start of its left side.
    let (mut sign, mut start, mut depth) = (None, i - 1, 0);
    while start > 0 {
        match &toks[start - 1].tok {
            t if closes(t) => depth += 1,
            t if opens(t) && depth == 0 => break,
            t if opens(t) => depth -= 1,
            t if depth == 0 && comparison(t) => sign = Some(start - 1),
            Tok::Newline | Tok::If | Tok::While | Tok::Return | Tok::Eq | Tok::Then | Tok::Else | Tok::Comma | Tok::Arrow => break,
            Tok::And | Tok::Or | Tok::Not if depth == 0 => break,
            _ => {}
        }
        start -= 1;
    }
    let mut end = i;
    while toks.get(end + 1).is_some_and(|t| {
        !matches!(t.tok, Tok::Newline | Tok::Eof | Tok::Then | Tok::Do | Tok::And | Tok::Or | Tok::Comma) && !closes(&t.tok)
    }) {
        end += 1;
    }
    let shown = sign.filter(|&s| s > start).and_then(|s| {
        Some((c.short(toks, start, i - 2)?.to_string(), c.short(toks, start, s - 1)?.to_string(), c.short(toks, i, end)?.to_string()))
    });
    let (left, value, right) = shown.unwrap_or_else(|| ("x > 0".into(), "x".into(), "< 10".into()));
    only(
        d,
        t!(
            "write the value again after `{word}`: `{left} {word} {value} {right}`",
            "répétez la valeur après `{word}` : `{left} {word} {value} {right}`"
        ),
    )
}

/// `(a, b) => a + b` and `u => u > 1`: `fn(a, b) = a + b`.
fn arrow(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    let at = match toks[i].tok {
        Tok::FatArrow | Tok::Arrow => i,
        // The comma of the parameters.
        Tok::Comma => match opener(toks, i).filter(|&o| toks[o].tok == Tok::LParen && (o == 0 || !matches!(toks[o - 1].tok, Tok::Fn))) {
            Some(open) => match closer(toks, open) {
                Some(close) if matches!(tok(toks, Some(close + 1)), Some(Tok::FatArrow | Tok::Arrow)) => close + 1,
                _ => return false,
            },
            None => return false,
        },
        _ => return false,
    };
    let sign = lexer::symbol_text(&toks[at].tok);
    let (s, e) = (toks[at].span.start as usize, toks[at].span.end as usize);
    if tok(toks, Some(at + 1)) == Some(&Tok::LBrace) {
        return arrow_block(d, c, toks, at);
    }
    let Some(fix) = fix::arrow_fix(c.text, s, e, |a, b| c.span(a, b)) else { return false };
    let Some((written, params)) = fix.edits.first().map(|(sp, new)| (sp.start, new.clone())) else { return false };
    let Some(start) = toks.iter().position(|t| t.span.start == written) else { return false };
    // Not a case of a `match`: given to a function, or to a name.
    if !matches!(tok(toks, start.checked_sub(1)), Some(Tok::LParen | Tok::Comma | Tok::Eq)) || !toks[start..at].iter().all(parameter) {
        return false;
    }
    let end = value_end(toks, at + 1);
    let body = if end > at { c.short(toks, at + 1, end) } else { None }.unwrap_or("...");
    d.message = t!("a function is not written with `{sign}`", "une fonction ne s'écrit pas avec `{sign}`");
    d.label.clear();
    only(d, t!("write `{}`", "écrivez `{}`", format!("{params} {body}")));
    d.fixes.push(fix);
    true
}

/// A token of the parameters of `(a, b) =>`.
fn parameter(t: &Token) -> bool {
    matches!(t.tok, Tok::Ident(_) | Tok::Comma | Tok::LParen | Tok::RParen)
}

/// `x => { return x + 1 }`: `fn(x) = x + 1`.
fn arrow_block(d: &mut Diagnostic, c: &Code, toks: &[Token], at: usize) -> bool {
    let (start, params) = match tok(toks, at.checked_sub(1)) {
        Some(Tok::RParen) => {
            let Some(open) = opener(toks, at - 1) else { return false };
            (open, if open + 1 < at - 1 { c.code(toks, open + 1, at - 2) } else { "" })
        }
        Some(Tok::Ident(_)) => (at - 1, c.code(toks, at - 1, at - 1)),
        _ => return false,
    };
    // Not a case of a `match`.
    let given = matches!(tok(toks, start.checked_sub(1)), Some(Tok::LParen | Tok::Comma | Tok::Eq));
    if !given || !toks[start..at].iter().all(parameter) {
        return false;
    }
    let params = fix::spaced(params);
    let sign = lexer::symbol_text(&toks[at].tok);
    d.message = t!("a function is not written with `{sign}`", "une fonction ne s'écrit pas avec `{sign}`");
    d.label.clear();
    let from = if tok(toks, Some(at + 2)) == Some(&Tok::Return) { at + 3 } else { at + 2 };
    match closer(toks, at + 1).filter(|&close| close > from).and_then(|close| c.short(toks, from, close - 1)) {
        Some(body) => only(d, t!("write `{}`", "écrivez `{}`", format!("fn({params}) = {body}"))),
        // Its body on the lines below.
        None => only(
            d,
            t!(
                "write the function on several lines, up to `end`:\n  fn({params})\n    ...\n  end",
                "écrivez la fonction sur plusieurs lignes, jusqu'à `end` :\n  fn({params})\n    ...\n  end"
            ),
        ),
    }
}

/// `"He said "hi" to all"`: the words at `i`, glued to the texts around them.
fn inner_quotes(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    let text = |t: &Token| matches!(t.tok, Tok::Str(_));
    let word = |t: &Token| matches!(t.tok, Tok::Ident(_) | Tok::Ctor(_) | Tok::Int(_));
    if !word(&toks[i]) {
        return false;
    }
    let Some(left) = toks[..i].iter().rposition(|t| !word(t)).filter(|&j| text(&toks[j])) else { return false };
    let Some(right) = toks[i..].iter().position(|t| !word(t)).map(|j| i + j).filter(|&j| text(&toks[j])) else { return false };
    if !touches(toks, left + 1) || !touches(toks, right) {
        return false;
    }
    let (open, close) = (toks[left].span.end as usize - 1, toks[right].span.start as usize);
    let (start, end) = (toks[left].span.start as usize, toks[right].span.end as usize);
    let (Some(before), Some(inside), Some(after)) = (c.text.get(start..open), c.text.get(open + 1..close), c.text.get(close + 1..end))
    else {
        return false;
    };
    let mut new = format!("{before}\\\"{inside}\\\"{after}");
    if new.chars().count() > 70 || new.contains('\n') {
        new = format!("\\\"{inside}\\\"");
    }
    only(d, t!("inside a text, a quote is written `\\\"`: `{new}`", "dans un texte, un guillemet s'écrit `\\\"` : `{new}`"));
    let escaped = |at: usize| (c.span(at, at + 1), "\\\"".to_string());
    let title = Fix::replace(c.span(open, open + 1), "\\\"", false).title;
    d.fixes.push(Fix { title, edits: vec![escaped(open), escaped(close)], safe: false });
    true
}

/// `name . " !"`: PHP puts texts together with a dot.
fn dot_text(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    if i < 2 || !matches!(toks[i].tok, Tok::Str(_)) || toks[i - 1].tok != Tok::Dot {
        return false;
    }
    if !matches!(toks[i - 2].tok, Tok::Str(_) | Tok::Ident(_) | Tok::RParen) {
        return false;
    }
    only(d, join_texts_help(c.short(toks, i - 2, i - 2).filter(|l| *l != ")"), c.short(toks, i, i)));
    d.fixes.push(Fix::replace(toks[i - 1].span, "+", false));
    true
}

/// How two texts are put together, for `left . right`.
pub fn join_texts_help(left: Option<&str>, right: Option<&str>) -> String {
    let new = match (left, right) {
        (Some(left), Some(right)) => format!("{left} + {right}"),
        _ => "a + b".to_string(),
    };
    t!("to put two texts together, write `+`: `{new}`", "pour assembler deux textes, écrivez `+` : `{new}`")
}

/// `"Hello " . name`: the help for the name at `at`, when its dot stands
/// between two spaces, or when `value` says that it is a value.
pub fn joined_by_dot(at: Span, value: bool) -> Option<(String, Fix)> {
    let file = source::get(at.file)?;
    let before = file.text.get(..at.start as usize)?;
    let left = before.trim_end_matches(' ').strip_suffix('.')?;
    let spaced = before.ends_with(' ') && left.ends_with(' ');
    // (A dot at the start of a line goes on with the line before.)
    if !(spaced || value) || left.trim_end_matches(' ').ends_with('\n') || left.trim().is_empty() {
        return None;
    }
    let line = left.trim_end().rsplit('\n').next().unwrap_or("");
    let left_code = if let Some(inside) = line.strip_suffix('"') {
        inside.rfind('"').map(|q| &line[q..])
    } else {
        Some(&line[line.trim_end_matches(|ch| is_name_char(ch) || ch == '.').len()..]).filter(|n| n.starts_with(is_name_char))
    };
    let right = file.text.get(at.start as usize..at.end as usize);
    let dot = Span::new(at.file, left.len(), left.len() + 1);
    let plus = if left.ends_with(' ') { "+" } else { " +" };
    let plus = if before.ends_with(' ') { plus.to_string() } else { format!("{plus} ") };
    Some((join_texts_help(left_code, right), Fix::replace(dot, plus, false)))
}

// ----- values ----------------------------------------------------------------

/// `get(p "age") ?? 0` out of a function: the parser noted what to write
/// (W012), and each `?` is an error (E016). One error says it all.
pub fn default_values(diags: &mut Vec<Diagnostic>) {
    let marks = |d: &Diagnostic| {
        let span = d.span.filter(|_| d.code == "W012")?;
        let file = source::get(span.file)?;
        (file.text.get(span.start as usize..span.end as usize) == Some("??")).then_some(span)
    };
    for (at, help) in diags.iter().filter_map(|d| Some((marks(d)?, d.helps.clone()))).collect::<Vec<_>>() {
        let mut said = false;
        diags.retain_mut(|d| {
            let ends = d.span.is_some_and(|s| s.file == at.file && s.end > at.start && s.end <= at.end);
            if d.code != "E016" || !ends {
                return true;
            }
            d.helps.clone_from(&help);
            !std::mem::replace(&mut said, true)
        });
        if said {
            diags.retain(|d| marks(d) != Some(at));
        }
    }
}

/// `counts[w] + 1` or `counts[w] += 1` where `counts` has no key `w` yet (`at` is the index).
pub fn counting(at: Span) -> Option<String> {
    let file = source::get(at.file)?;
    let text: &str = &file.text;
    let key = text.get(at.start as usize..at.end as usize)?;
    let after = text.get(at.end as usize..)?.strip_prefix(']')?.trim_start_matches(' ').strip_prefix('+')?;
    let after = after.strip_prefix('=').unwrap_or(after);
    let before = text.get(..at.start as usize)?.strip_suffix('[')?;
    let dict = before.rsplit(|c: char| !is_name_char(c)).next().filter(|d| !d.is_empty() && !before.ends_with('.'))?;
    let one = after.trim_start().starts_with('1') && !after.trim_start()[1..].starts_with(|c: char| c.is_ascii_digit() || c == '.');
    if !one || key.len() > 30 || key.contains('\n') {
        return None;
    }
    Some(t!(
        "to count, `update` also takes the value of a new key, here 1: `{dict} = update({dict} {key} 1 fn(n) = n + 1)`",
        "pour compter, `update` prend aussi la valeur d'une nouvelle clé, ici 1 : `{dict} = update({dict} {key} 1 fn(n) = n + 1)`"
    ))
}

/// `squares = for x in 1..3 do x * x`: the loop whose body is at `at` is
/// used as a value, and its `last` line computes the value of each turn (at
/// `given`): `map`, or a list. `names`, for a `for`: how many it has, and
/// whether it goes through a dict.
pub fn loop_as_value(at: Span, last: &Expr, given: Span, names: Option<(usize, bool)>) -> Option<String> {
    let file = source::get(at.file)?;
    let c = Code { text: &file.text, file: at.file, s: at.start as usize, e: at.end as usize };
    let before = c.line(c.s).0.trim_start();
    let lead = before.trim_end();
    if !lead.ends_with(['=', '(', '[', ',']) && lead != "return" && !lead.ends_with(" return") {
        return None;
    }
    let (toks, first) = c.tokens()?;
    let start = (first..toks.len()).find(|&i| toks[i].tok == Tok::Do)?;
    let alone = toks[start + 1..].iter().find(|t| t.tok != Tok::Newline)?.span.start == last.span.start;
    let list = || {
        let name = lead.strip_suffix('=').map(str::trim).filter(|x| !x.is_empty() && x.chars().all(is_name_char));
        let new = into_list(&c, given, name.unwrap_or(&t!("result", "resultat")))?;
        Some(t!(
            "a loop gives no value: to keep the value of each turn, add it to a list:\n  {new}",
            "une boucle ne donne pas de valeur : pour garder celle de chaque tour, ajoutez-la à une liste :\n  {new}"
        ))
    };
    let Some((count, dict)) = names else {
        // (`while x < 3 do x + 1` was meant to change `x`.)
        let counts = matches!(&last.kind, ExprKind::Binary(BinOp::Add | BinOp::Sub, l, ..) if matches!(l.kind, ExprKind::Var(_)));
        return if alone && counts { None } else { list() };
    };
    if last.span != given {
        return list();
    }
    let of = (first..start).find(|&i| name(&toks, Some(i)).as_deref() == Some("in"))?;
    let (names, over) = (c.short(&toks, first + 1, of - 1)?, c.short(&toks, of + 1, start - 1)?);
    // `for key value in ages`: `map` gives one element at a time, here a pair.
    let (names, over) = match (count, dict) {
        (1, false) => (names.to_string(), over.to_string()),
        (1, true) => return None,
        (_, false) => (format!("[{names}]"), over.to_string()),
        (_, true) => (format!("[{names}]"), format!("entries({over})")),
    };
    let written = file.text.get(last.span.start as usize..last.span.end as usize);
    let function = match written.filter(|v| alone && v.len() <= 40 && !v.contains('\n')) {
        Some(value) => format!("fn({names}) = {value}"),
        None => format!("fn({names})\n    ...\n  end"),
    };
    let after = c.line(c.e).1;
    let after = if after.len() <= 20 { after.split(" #").next().unwrap_or("") } else { "" };
    let new = format!("{before}map({over} {function}){after}");
    Some(t!(
        "a `for` gives no list; `map` gives the list of the results:\n  {new}",
        "un `for` ne donne pas de liste ; `map` donne la liste des résultats :\n  {new}"
    ))
}

/// The loop `c`, where the value at `given` is added to the list `name`.
fn into_list(c: &Code, given: Span, name: &str) -> Option<String> {
    let (from, to) = (given.start as usize, given.end as usize);
    let code = format!("{}{name} = push({name} {}){}", c.text.get(c.s..from)?, c.text.get(from..to)?, c.text.get(to..c.e)?);
    let line = c.line(c.s).0;
    let margin = &line[..line.len() - line.trim_start().len()];
    let lines: Vec<&str> = code.lines().map(|l| l.strip_prefix(margin).unwrap_or(l)).collect();
    if lines.len() > 8 || lines.iter().any(|l| l.chars().count() > 80) {
        return None;
    }
    Some(format!("{name} = []\n  {}", lines.join("\n  ")))
}

/// `"a "b c" d"` has two unknown names, and one mistake: it is said once.
pub fn said_once(diags: &mut Vec<Diagnostic>) {
    // `if x == 2 then next`: what follows from `next` is not said.
    let goes_on = |f: &Fix| f.edits.first().filter(|(_, new)| new == "continue").map(|(at, _)| *at);
    let nexts: Vec<Span> = diags.iter().filter(|d| d.code == "E003").filter_map(|d| goes_on(d.fixes.first()?)).collect();
    diags.retain(|d| {
        !(matches!(d.code, "E019" | "E024")
            && d.span.is_some_and(|s| nexts.iter().any(|n| s.file == n.file && s.start <= n.start && n.end <= s.end)))
    });
    let mut said: Vec<Vec<(Span, String)>> = Vec::new();
    diags.retain(|d| match d.fixes.first() {
        Some(fix) if d.code == "E003" && fix.edits.len() == 2 && !fix.safe => {
            let new = !said.contains(&fix.edits);
            if new {
                said.push(fix.edits.clone());
            }
            new
        }
        _ => true,
    });
}

// ----- names -----------------------------------------------------------------

/// The names that other languages give to "take an element out of a list".
pub fn takes_out(name: &str) -> bool {
    matches!(name, "pop" | "shift" | "popleft" | "pop_front" | "pop_back" | "popFront" | "popBack" | "poll" | "dequeue")
}

/// `x²`, `5²`: a power.
fn power(d: &mut Diagnostic, c: &Code) -> bool {
    let w = c.word();
    let Some(sign) = w.chars().last().filter(|ch| matches!(ch, '²' | '³')) else { return false };
    let n = if sign == '²' { 2 } else { 3 };
    let base = &w[..w.len() - sign.len_utf8()];
    if !base.is_empty() {
        only(d, t!("a power is written with `**`: `{base} ** {n}`", "une puissance s'écrit avec `**` : `{base} ** {n}`"));
        d.fixes.push(Fix::replace(c.span(c.s, c.e), format!("{base} ** {n}"), false));
        return true;
    }
    let before = c.line(c.s).0;
    let number = &before[before.trim_end_matches(|ch: char| ch.is_ascii_digit() || ch == '.').len()..];
    let base = if number.is_empty() { "x" } else { number };
    only(d, t!("a power is written with `**`: `{base} ** {n}`", "une puissance s'écrit avec `**` : `{base} ** {n}`"))
}

/// A word of another language used as a name: `true et false`, `pass`.
fn word(d: &mut Diagnostic, c: &Code, toks: &[Token], i: usize) -> bool {
    if let Some((help, fix)) = crate::mistakes::logic_word(toks, i) {
        // `print(oui et non)`: maybe a text.
        d.helps.retain(|h| h.contains(&format!("`\"{}\"`", c.word())));
        d.helps.insert(0, help);
        d.fixes = vec![fix];
        return true;
    }
    // `pass` where a line, or a body, does nothing.
    let starts = i == 0 || matches!(toks[i - 1].tok, Tok::Newline | Tok::Then | Tok::Else | Tok::Do | Tok::Eq | Tok::Arrow);
    let ends = matches!(tok(toks, Some(i + 1)), None | Some(Tok::Newline | Tok::Eof | Tok::Else | Tok::End));
    if c.word() != "pass" || !starts || !ends {
        return false;
    }
    only(d, crate::suggest::foreign_keyword_hint("pass").unwrap_or_default())
}

/// `random.randint(1, 6)`, `random.choice(xs)` of Python: `random(...)`.
fn random(d: &mut Diagnostic, c: &Code) -> bool {
    if !matches!(c.word(), "randint" | "choice") {
        return false;
    }
    let before = c.text[..c.s].strip_suffix("random.").filter(|b| !b.ends_with(|ch: char| is_name_char(ch) || ch == '.'));
    let (Some(before), Some((_, len))) = (before, fix::call_args(&c.text[c.e..])) else { return false };
    let new = format!("random{}", &c.text[c.e..c.e + len]);
    if new.len() > 60 || new.contains('\n') || fix::defines(c.text, "random") {
        return false;
    }
    only(d, t!("in Rythme, write `{new}`", "en Rythme, écrivez `{new}`"));
    d.fixes.push(Fix::replace(c.span(before.len(), c.e), "random", false));
    true
}

/// The first element, or the last one, and the list without it.
pub fn take_out_help(x: &str, list: &str, last: bool) -> String {
    if last {
        return t!(
            "no function changes a list: take the last element, then keep the rest:\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)",
            "aucune fonction ne change une liste : prenez le dernier élément, puis gardez le reste :\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)"
        );
    }
    t!(
        "no function changes a list: take the first element, then keep the rest:\n  {x} = {list}[0]\n  {list} = drop({list} 1)",
        "aucune fonction ne change une liste : prenez le premier élément, puis gardez le reste :\n  {x} = {list}[0]\n  {list} = drop({list} 1)"
    )
}

/// `x = queue.pop(0)`, with the names of the program.
fn taken_out(d: &mut Diagnostic, c: &Code) -> bool {
    let w = c.word();
    if !takes_out(w) || !d.helps.iter().any(|h| Some(h) == crate::suggest::alias_hint(w).as_ref()) {
        return false;
    }
    let (before, after) = (c.line(c.s).0, c.line(c.e).1);
    let Some(head) = before.strip_suffix('.') else { return false };
    let list = head.rsplit(|ch: char| !is_name_char(ch)).next().unwrap_or("");
    let lead = head[..head.len() - list.len()].trim();
    if list.is_empty() || head.ends_with(['.', ')', ']']) || lead.ends_with('.') {
        return false;
    }
    let x = lead.strip_suffix('=').map(str::trim).filter(|x| !x.is_empty() && x.chars().all(is_name_char)).unwrap_or("x");
    let last = match w {
        "pop" => {
            let arg = after.strip_prefix('(').and_then(|a| a.split_once(')')).map_or("", |(a, _)| a.trim());
            if !matches!(arg, "" | "0" | "-1") {
                return false;
            }
            arg != "0"
        }
        "pop_back" | "popBack" => true,
        _ => false,
    };
    only(d, take_out_help(x, list, last))
}

/// `xs.reduce(f, 0)`: `fold` takes the start before the function.
fn reduce(d: &mut Diagnostic, c: &Code) -> bool {
    if !matches!(c.word(), "reduce" | "inject") || !c.text[..c.s].ends_with('.') {
        return false;
    }
    let Some((args, len)) = fix::call_args(&c.text[c.e..]) else { return false };
    let function = |a: &str| a.starts_with("fn(") || a.starts_with("fn (");
    match &args[..] {
        [f, start] if function(f) => {
            let new = format!("fold({start} {f})");
            only(
                d,
                t!("`fold` takes the start before the function: `.{new}`", "`fold` prend la valeur de départ avant la fonction : `.{new}`"),
            );
            d.fixes.push(Fix::replace(c.span(c.s, c.e + len), new, true));
            true
        }
        [f] if function(f) => only(
            d,
            t!(
                "write `.fold(0 {f})`: the value to start from (here `0`) comes before the function",
                "écrivez `.fold(0 {f})` : la valeur de départ (ici `0`) vient avant la fonction"
            ),
        ),
        _ => false,
    }
}
