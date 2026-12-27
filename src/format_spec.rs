//! The specifications of `format` (`".2f"`, `">8"`, `"08,.2f"`, `"#x"`, `".1%"`), as
//! in Python: how to read one. What writes the numbers is in `builtins/spec.rs`.

use crate::diagnostic::{Diagnostic, Fallible};
use crate::source::Span;

/// A format specification: `[[fill]align][sign][#][0][width][,|_][.precision][type]`.
#[derive(Debug, Default)]
pub(crate) struct Spec {
    pub(crate) fill: Option<char>,
    pub(crate) align: Option<char>,
    pub(crate) sign: Option<char>,
    pub(crate) alternate: bool,
    pub(crate) zero: bool,
    pub(crate) width: usize,
    pub(crate) grouping: Option<char>,
    pub(crate) precision: Option<usize>,
    pub(crate) kind: Option<char>,
}

/// The widest result `format` makes (a width beyond is surely a mistake).
pub(crate) const MAX_WIDTH: usize = 10_000;

/// The most decimals `format` writes, like `text(x decimals)`.
pub(crate) const MAX_PRECISION: usize = 100;

pub(crate) fn spec_error(spec: &str, why: String, span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E023", t!("`format` cannot use \"{spec}\": {why}", "`format` ne peut pas utiliser \"{spec}\" : {why}"))
        .at(span)
        .help(t!(
            "a spec is written [[fill]align][sign][#][0][width][,][.precision][type]: \">8\" (8 wide, on the right), \"^8\" (centered), \"08.2f\" (2 decimals, zeros before), \",d\" (thousands), \".1%\" (a percentage), \"x\" (hexadecimal), \"b\" (binary), \"e\" (exponent)",
            "une spécification s'écrit [[remplissage]alignement][signe][#][0][largeur][,][.précision][type] : \">8\" (largeur 8, à droite), \"^8\" (centré), \"08.2f\" (2 décimales, des zéros devant), \",d\" (milliers), \".1%\" (un pourcentage), \"x\" (hexadécimal), \"b\" (binaire), \"e\" (exposant)"
        ))
        .boxed()
}

/// Is it a format spec that `format` reads: `>5`, `05d`, `,.2f`?
pub(crate) fn is_format_spec(s: &str) -> bool {
    parse_spec(s, Span::default()).is_ok()
}

pub(crate) fn parse_spec(s: &str, span: Span) -> Fallible<Spec> {
    let chars: Vec<char> = s.chars().collect();
    let mut spec = Spec::default();
    let mut i = 0;
    let is_align = |c: char| matches!(c, '<' | '>' | '^' | '=');
    if chars.len() >= 2 && is_align(chars[1]) {
        spec.fill = Some(chars[0]);
        spec.align = Some(chars[1]);
        i = 2;
    } else if chars.first().copied().is_some_and(is_align) {
        spec.align = Some(chars[0]);
        i = 1;
    }
    if let Some(&c) = chars.get(i).filter(|c| matches!(c, '+' | '-' | ' ')) {
        spec.sign = Some(c);
        i += 1;
    }
    if chars.get(i) == Some(&'#') {
        spec.alternate = true;
        i += 1;
    }
    if chars.get(i) == Some(&'0') {
        spec.zero = true;
        i += 1;
    }
    let number = |i: &mut usize| -> Option<usize> {
        let start = *i;
        while chars.get(*i).is_some_and(char::is_ascii_digit) {
            *i += 1;
        }
        let digits: String = chars[start..*i].iter().collect();
        if digits.is_empty() {
            None
        } else {
            Some(digits.parse().unwrap_or(usize::MAX))
        }
    };
    if let Some(w) = number(&mut i) {
        if w > MAX_WIDTH {
            return Err(spec_error(s, t!("the width is at most {MAX_WIDTH}", "la largeur est au plus {MAX_WIDTH}"), span));
        }
        spec.width = w;
    }
    if let Some(&c) = chars.get(i).filter(|c| matches!(c, ',' | '_')) {
        spec.grouping = Some(c);
        i += 1;
    }
    if chars.get(i) == Some(&'.') {
        i += 1;
        match number(&mut i) {
            Some(p) if p <= MAX_PRECISION => spec.precision = Some(p),
            Some(_) => {
                return Err(spec_error(s, t!("the precision is at most {MAX_PRECISION}", "la précision est au plus {MAX_PRECISION}"), span))
            }
            None => return Err(spec_error(s, t!("a number must follow the `.`", "un nombre doit suivre le `.`"), span)),
        }
    }
    if let Some(&c) = chars.get(i) {
        if !"bcdoxXeEfFgGns%".contains(c) {
            return Err(spec_error(s, t!("`{c}` is not a type of format", "`{c}` n'est pas un type de format"), span));
        }
        spec.kind = Some(c);
        i += 1;
    }
    if i < chars.len() {
        return Err(spec_error(s, t!("this is not a format spec", "ce n'est pas une spécification de format"), span));
    }
    Ok(spec)
}
