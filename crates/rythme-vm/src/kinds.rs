//! Helps for the errors about the kind of a value, shared by the checker
//! (`check`) and the run time (`interp`, `builtins`): what to write instead,
//! with the names of the code when they are simple.

use crate::ast::{BinOp, Expr, ExprKind};
use crate::diagnostic::Diagnostic;
use crate::source::Span;
use crate::symbol::Sym;
use crate::types::{self, Kinds, Ty, BOOL, FUNC, INT, LIST, NUMBER, OPTION, RESULT, TEXT};
use crate::value::Value;

/// The code of `span`, when it is short and on one line.
pub fn written(span: Span) -> Option<String> {
    let file = crate::source::get(span.file)?;
    let span = with_parentheses(&file.text, span)?;
    let text = file.text.get(span.start as usize..span.end as usize)?.trim();
    (!text.is_empty() && text.chars().count() <= 40 && !text.contains(['\n', '#'])).then(|| text.to_string())
}

/// `(a + b) / 2` for the place of this division, which starts at `a`: the
/// place of an expression does not count its parentheses.
fn with_parentheses(text: &str, mut span: Span) -> Option<Span> {
    loop {
        // How many `)` lack their `(` before, and how many `(` their `)` after.
        let (mut before, mut after) = (0, 0);
        let (mut quoted, mut escaped) = (false, false);
        for c in text.get(span.start as usize..span.end as usize)?.chars() {
            quoted ^= c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            match c {
                _ if quoted => {}
                '(' => after += 1,
                ')' if after > 0 => after -= 1,
                ')' => before += 1,
                _ => {}
            }
        }
        if before > 0 {
            span.start = text[..span.start as usize].trim_end_matches(' ').strip_suffix('(')?.len() as u32;
        } else if after > 0 {
            let rest = &text[span.end as usize..];
            let spaces = rest.len() - rest.trim_start_matches(' ').len();
            rest[spaces..].strip_prefix(')')?;
            span.end += spaces as u32 + 1;
        } else {
            return Some(span);
        }
    }
}

/// `x`, `p.age`, `first(xs)`, `xs[0]`: the code of an expression that can be
/// an argument, or the left side of an operator, as it is.
pub fn simple(e: &Expr) -> Option<String> {
    match e.kind {
        ExprKind::Var(_) | ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::Field(..) | ExprKind::Index(..) => {
            written(e.span).filter(|t| !t.contains("|>"))
        }
        ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Text(_) | ExprKind::Template(_) | ExprKind::Symbol(_) => written(e.span),
        _ => None,
    }
}

/// The name (`x`, `p.age`) written right before the operator at `op`, or
/// right after it: at run time, the tree of the program is gone.
fn beside(op: Span, before: bool) -> Option<String> {
    let file = crate::source::get(op.file)?;
    let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.');
    let name = if before {
        let line = file.text.get(..op.start as usize)?.trim_end_matches(' ');
        &line[line.trim_end_matches(part).len()..]
    } else {
        let rest = file.text.get(op.end as usize..)?.trim_start_matches(' ');
        let end = rest.find(|c| !part(c)).unwrap_or(rest.len());
        // `f(x)`, `xs[0]`, `x?`: more than a name.
        if rest[end..].starts_with(['(', '[', '?', '|']) {
            return None;
        }
        &rest[..end]
    };
    // Not `None`.
    (name.starts_with(|c: char| c.is_alphabetic() && !c.is_uppercase() || c == '_') && !name.ends_with('.') && name.len() <= 40)
        .then(|| name.to_string())
}

/// The names on both sides of the operator at `op`, when they are simple.
pub fn operands(op: Span) -> (Option<String>, Option<String>) {
    (beside(op, true), beside(op, false))
}

/// Whether the operator at `op` follows a text written there (`"*" * 3`).
pub fn after_text(op: Span) -> bool {
    crate::source::get(op.file).and_then(|f| f.text.get(..op.start as usize).map(|t| t.trim_end().ends_with('"'))).unwrap_or(false)
}

/// Whether the operator at `op` is written `+=`, `-=`...
pub fn changes_name(op: Span) -> bool {
    written(op).is_some_and(|t| t.ends_with('='))
}

/// What follows `+=` at `op`, to the end of the line, when nothing else is there.
pub fn added(op: Span) -> Option<String> {
    let file = crate::source::get(op.file)?;
    let rest = file.text.get(op.end as usize..)?.lines().next()?.trim();
    let alone = !rest.contains([';', '#']) && !rest.split(' ').any(|w| matches!(w, "end" | "else"));
    (alone && !rest.is_empty() && rest.chars().count() <= 40).then(|| rest.to_string())
}

/// A value that is surely an Option or a Result.
pub struct Held {
    /// A Result, or an Option.
    result: bool,
    /// How the code names it.
    x: Option<String>,
    /// The kinds of the value inside, 0 when nothing says it.
    inside: Kinds,
}

impl Held {
    pub fn of_type(t: &Ty, e: Option<&Expr>) -> Option<Held> {
        let result = match t.kinds() {
            OPTION => false,
            RESULT => true,
            _ => return None,
        };
        let mut inside = 0;
        if let Ty::Data(d) = t {
            let good = Sym::new(if result { "Ok" } else { "Some" });
            for (_, fields) in d.ctors.iter().flatten().filter(|(c, _)| *c == good) {
                inside = fields.first().filter(|t| t.is_known()).map_or(0, Ty::kinds);
            }
        }
        Some(Held { result, x: e.and_then(simple), inside })
    }

    pub fn of_value(v: &Value, x: Option<String>) -> Option<Held> {
        let result = match types::kind_of(v) {
            OPTION => false,
            RESULT => true,
            _ => return None,
        };
        let inside = match v {
            Value::Variant(var) if matches!(&*var.ctor.name.name(), "Some" | "Ok") => var.fields.iter().next().map_or(0, types::kind_of),
            _ => 0,
        };
        Some(Held { result, x, inside })
    }

    /// How to take the value out. `wanted`: the kinds that fit there, for
    /// the value to use when there is none.
    pub fn help(&self, wanted: Kinds) -> String {
        let word = t!("default", "defaut");
        let of = |k: Kinds| match k {
            0 => None,
            k if k & !NUMBER == 0 => Some("0"),
            k if k == TEXT => Some("\"\""),
            k if k == LIST => Some("[]"),
            k if k == BOOL => Some("false"),
            _ => None,
        };
        let or = of(self.inside).or_else(|| if self.inside == 0 { of(wanted) } else { None }).unwrap_or(&word);
        let x = self.x.as_deref().unwrap_or("x");
        if self.result {
            t!(
                "a Result is `Ok(value)` or `Err(why)`: `unwrap_or({x} {or})` takes the value, or `{or}` after a failure (`match` handles both cases)",
                "un Result est `Ok(valeur)` ou `Err(raison)` : `unwrap_or({x} {or})` prend la valeur, ou `{or}` après un échec (`match` traite les deux cas)"
            )
        } else {
            t!(
                "an Option is `Some(value)` or `None`: `unwrap_or({x} {or})` takes the value, or `{or}` if there is none (`match` handles both cases)",
                "une Option est `Some(valeur)` ou `None` : `unwrap_or({x} {or})` prend la valeur, ou `{or}` s'il n'y en a pas (`match` traite les deux cas)"
            )
        }
    }

    /// The help of an argument of `f`, which accepts the kinds `expected`.
    pub fn argument(&self, d: &mut Diagnostic, f: &str, expected: Kinds) {
        // It has its own help: `and_then`.
        if f == "flat_map" {
            return;
        }
        if f != "for" {
            let wanted = if expected & !NUMBER == 0 || matches!(expected, TEXT | LIST | BOOL) { expected } else { 0 };
            d.helps.insert(0, self.help(wanted));
            return;
        }
        // `for line in read_file("notes.txt") do`: how a loop is written is not the question.
        let x = self.x.as_deref().unwrap_or("x");
        let file = self.result && (self.inside == TEXT || self.inside == 0 && x.starts_with("read_file("));
        d.helps = vec![if file {
            t!(
                "a Result is `Ok(text)` or `Err(why)`; for each line of the text (no line after a failure):\n  for line in lines(unwrap_or({x} \"\")) do ... end",
                "un Result est `Ok(texte)` ou `Err(raison)` ; pour chaque ligne du texte (aucune après un échec) :\n  for ligne in lines(unwrap_or({x} \"\")) do ... end"
            )
        } else {
            self.help(LIST)
        }];
    }
}

/// `first(xs) + 1`: the element itself.
pub fn first_or_last(e: Option<&Expr>) -> Option<String> {
    let (f, xs) = match &e?.kind {
        ExprKind::Call(f, args) if args.len() == 1 => match f.kind {
            ExprKind::Var(f) => (f, &args[0]),
            _ => return None,
        },
        ExprKind::Method(recv, f, args, _) if args.is_empty() => (*f, &**recv),
        _ => return None,
    };
    let i = match &*f.name() {
        "first" => 0,
        "last" => -1,
        _ => return None,
    };
    let xs = simple(xs).filter(|_| !matches!(xs.kind, ExprKind::Text(_)))?;
    Some(t!(
        "`{xs}[{i}]` gives the element itself (an error if there is none)",
        "`{xs}[{i}]` donne l'élément lui-même (une erreur s'il n'y en a pas)"
    ))
}

/// Whether these fields are those of a date, and whether it has hours.
fn date(has: impl Fn(&str) -> bool) -> Option<bool> {
    (has("year") && has("month") && has("day")).then(|| has("hour"))
}

pub fn date_type(t: &Ty) -> Option<bool> {
    let Ty::Record(r) = t else { return None };
    date(|f| r.get(f).is_some())
}

pub fn date_value(v: &Value) -> Option<bool> {
    let Value::Record(r) = v else { return None };
    date(|f| r.get(f).is_some())
}

/// `a > b`, `a - b` for two dates (`hours`: they have one).
pub fn dates(op: BinOp, a: Option<String>, b: Option<String>, hours: bool) -> Option<String> {
    let (a, b) = match (a, b) {
        (Some(a), Some(b)) => (a, b),
        _ => ("a".into(), "b".into()),
    };
    let f = if hours { "seconds_between" } else { "days_between" };
    Some(match op {
        BinOp::Sub => {
            t!("between two dates, use `{f}`: `{f}({b} {a})`", "entre deux dates, utilisez `{f}` : `{f}({b} {a})`")
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let sym = op.symbol();
            t!("to compare two dates: `{f}({b} {a}) {sym} 0`", "pour comparer deux dates : `{f}({b} {a}) {sym} 0`")
        }
        _ => return None,
    })
}

/// A Float where only a whole number fits: most often the result of `/`.
/// `e` is known by the checker; while running, `x` is its code. None for a
/// number written there (`1.5`): it was not divided.
pub fn whole_number(e: Option<&Expr>, x: Option<String>) -> Option<String> {
    if let Some(text) = e.and_then(division) {
        return Some(t!(
            "`/` always gives a Float: `{text}` divides in whole numbers",
            "`/` donne toujours un Float : `{text}` divise en nombres entiers"
        ));
    }
    let x = match e {
        Some(e) => simple(e),
        None => x.filter(|t| t.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'))),
    };
    let x = x.unwrap_or_else(|| "x".into());
    if x.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit()) || e.is_some_and(is_number) {
        return None;
    }
    Some(t!(
        "`/` always gives a Float: for a whole number, divide with `//`, like `(a + b) // 2`, or cut the decimals: `int({x})`",
        "`/` donne toujours un Float : pour un nombre entier, divisez avec `//`, comme `(a + b) // 2`, ou coupez les décimales : `int({x})`"
    ))
}

/// `1.5`, `-1.5`.
fn is_number(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_) | ExprKind::Float(_) => true,
        ExprKind::Unary(_, x) => is_number(x),
        _ => false,
    }
}

/// The code of one side of the range at `at`.
pub fn range_side(at: Span, left: bool) -> Option<String> {
    let text = written(at)?;
    let (a, b) = text.split_once("..")?;
    Some(if left { a } else { b }.trim().to_string())
}

/// `(lo + hi) // 2` for `(lo + hi) / 2`.
fn division(e: &Expr) -> Option<String> {
    let ExprKind::Binary(BinOp::Div, _, _, op) = &e.kind else { return None };
    let (before, after) = (Span { end: op.start, ..e.span }, Span { start: op.end, ..e.span });
    Some(format!("{} // {}", written(before)?, written(after)?))
}

/// `xs[i]` or `set_at(xs i x)` where `i` is the number of elements: a loop
/// on `0..len(xs)`. `i` and `xs` are the code, as written.
pub fn past_the_end(xs: Option<&str>, i: Option<&str>) -> Option<String> {
    // Not for `xs[3]`, `xs[len(xs)]` nor `xs[j + 1]`: only the name of a loop.
    let i = i.filter(|i| !i.starts_with(|c: char| c.is_ascii_digit()) && i.chars().all(|c| c.is_alphanumeric() || c == '_'))?;
    let xs = xs.filter(|x| x.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.'))).unwrap_or("xs");
    Some(t!(
        "if `{i}` comes from a range: it includes its end, so write `0..len({xs}) - 1`",
        "si `{i}` vient d'un intervalle : il comprend sa fin, écrivez donc `0..len({xs}) - 1`"
    ))
}

/// The same for a call: `set_at(xs i x)`, `xs.set_at(i x)`, `xs |> set_at(i x)`.
pub fn past_the_end_of_call(call: Span) -> Option<String> {
    let text = written(call)?;
    let (before, args) = text.split_once('(')?;
    // The first parenthesis is the one of the call when it closes at its end:
    // not for `xs |> push(4) |> set_at(i x)`.
    let mut open = 1;
    let closes = args.find(|c| {
        open += (c == '(') as i32 - (c == ')') as i32;
        open == 0
    })?;
    if closes + 1 != args.len() {
        return None;
    }
    let mut words = args[..closes].split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty());
    let xs = match before.rsplit_once("|>").or_else(|| before.rsplit_once('.')) {
        Some((xs, _)) => xs.trim(),
        None => words.next()?,
    };
    // A list written in several words: the next one is not the position.
    if xs.matches(['(', '[', '{']).count() != xs.matches([')', ']', '}']).count() {
        return None;
    }
    let i = words.next()?;
    // `set_at(xs i + 1 x)`: the position is not the name of a loop.
    if words.next().is_some_and(|w| matches!(w, "+" | "-" | "*" | "/" | "//" | "%" | "**" | "|>")) {
        return None;
    }
    past_the_end(Some(xs), Some(i))
}

/// `r == "Paris" or "paris"`: the comparison to write again, for the wrong
/// condition `r` on the right of `op`, whose left side is `l`.
pub fn repeat_comparison(op: BinOp, l: &Expr, r: &Expr) -> Option<String> {
    /// The comparison nearest to the end of `e`.
    fn comparison(e: &Expr) -> Option<(BinOp, &Expr, &Expr, Span)> {
        match &e.kind {
            ExprKind::Binary(op @ (BinOp::Eq | BinOp::Ne), a, b, _) => Some((*op, a, b, e.span)),
            ExprKind::Binary(BinOp::And | BinOp::Or, a, b, _) => comparison(b).or_else(|| comparison(a)),
            _ => None,
        }
    }
    /// A value written in the code, of these kinds.
    fn literal(e: &Expr) -> Option<Kinds> {
        Some(match e.kind {
            ExprKind::Text(_) | ExprKind::Template(_) => TEXT,
            ExprKind::Int(_) => INT,
            ExprKind::Float(_) => NUMBER,
            ExprKind::Symbol(_) => types::SYMBOL,
            _ => return None,
        })
    }
    let (cmp, a, b, span) = comparison(l)?;
    let kind = literal(r)?;
    if literal(b).is_some_and(|k| k & kind == 0) {
        return None;
    }
    let (whole, a, r) = (written(span)?, simple(a)?, written(r.span)?);
    // `x != 1 or 2` means neither: `x != 1 or x != 2` is always true.
    let (word, cmp) = match (cmp, op) {
        (BinOp::Eq, BinOp::Or) => ("or", "=="),
        (BinOp::Ne, _) => ("and", "!="),
        _ => return None,
    };
    Some(t!(
        "write the whole comparison again: `{whole} {word} {a} {cmp} {r}`",
        "écrivez de nouveau toute la comparaison : `{whole} {word} {a} {cmp} {r}`"
    ))
}

/// `r == ("Paris" or "Rome")`: each comparison to write.
pub fn compared_with_or(cmp: BinOp, l: &Expr, r: &Expr) -> Option<String> {
    fn values<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) -> bool {
        match &e.kind {
            ExprKind::Binary(BinOp::Or, a, b, _) => values(a, out) && values(b, out),
            ExprKind::Text(_) | ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Symbol(_) | ExprKind::Var(_) => {
                out.push(e);
                true
            }
            _ => false,
        }
    }
    let word = match cmp {
        BinOp::Eq => "or",
        // `x != (1 or 2)` means neither.
        BinOp::Ne => "and",
        _ => return None,
    };
    let mut all = Vec::new();
    if !matches!(r.kind, ExprKind::Binary(BinOp::Or, ..)) || !values(r, &mut all) || all.len() > 4 {
        return None;
    }
    let (l, sign) = (simple(l)?, cmp.symbol());
    let each = all.iter().map(|v| Some(format!("{l} {sign} {}", written(v.span)?))).collect::<Option<Vec<_>>>()?;
    let new = each.join(&format!(" {word} "));
    Some(t!("write the whole comparison again: `{new}`", "écrivez de nouveau toute la comparaison : `{new}`"))
}

/// A value of a type of the program does not change like a record: it is
/// built again. `new`: the fields that change, with their new value.
pub fn build_again(ty: &str, ctor: &str, fields: &[String], old: Option<&str>, new: &[(String, String)]) -> Option<String> {
    if !new.iter().all(|(k, _)| fields.contains(k)) {
        return None;
    }
    let old = old.unwrap_or("x");
    let arg = |f: &String| match new.iter().find(|(k, _)| k == f) {
        Some((_, v)) => v.clone(),
        None if new.is_empty() => f.clone(),
        None => format!("{old}.{f}"),
    };
    let args: Vec<String> = fields.iter().map(arg).collect();
    let mut call = format!("{ctor}({})", args.join(" "));
    if call.chars().count() > 80 {
        call = format!("{ctor}({})", fields.join(" "));
    }
    Some(t!(
        "a value of type `{ty}` is not a record: build it again, with its constructor: `{call}`",
        "une valeur de type `{ty}` n'est pas un enregistrement : construisez-la à nouveau, avec son constructeur : `{call}`"
    ))
}

/// The same while running, where only the value is known.
pub fn build_again_value(v: &Value) -> Option<String> {
    let Value::Variant(var) = v else { return None };
    if types::kind_of(v) & (OPTION | RESULT) != 0 || var.ctor.fields.is_empty() {
        return None;
    }
    let fields: Vec<String> = var.ctor.fields.iter().map(|f| f.to_string()).collect();
    build_again(&var.ctor.type_name.name(), &var.ctor.name.name(), &fields, None, &[])
}

/// `sort` (or `max`...) of values that have no order: records.
pub fn sort_key(name: &str, a: &Value, b: &Value) -> Option<String> {
    let (Value::Record(r), Value::Record(s)) = (a, b) else { return None };
    let dates = date_value(a).is_some() && date_value(b).is_some();
    let key = match name {
        "sort" => "sort_by",
        "max" => "max_by",
        "min" => "min_by",
        // `sort_by(events fn(e) = e.date)`: the function gave these records.
        _ if dates => {
            return Some(t!(
                "a date is a record, without an order: give a text instead, with `format_date(date)`",
                "une date est un enregistrement, sans ordre : donnez plutôt un texte, avec `format_date(date)`"
            ))
        }
        _ => return None,
    };
    if dates {
        return Some(t!("for dates: `{key}(list format_date)`", "pour des dates : `{key}(liste format_date)`"));
    }
    let field = r.iter().find(|(k, v)| s.get(k).is_some_and(|w| v.compare(w).is_some()))?.0;
    Some(t!(
        "records have no order: choose a field, like `{key}(list fn(x) = x.{field})`",
        "les enregistrements n'ont pas d'ordre : choisissez un champ, comme `{key}(liste fn(x) = x.{field})`"
    ))
}

/// The help of a call with too many arguments, for the ways of other languages.
pub fn too_many(name: &str, args: &[&Expr], kinds: &[Kinds]) -> Option<String> {
    match (name, args) {
        // Python's `d.get("a", 0)`.
        ("get", [d, key, or]) => {
            let (d, key, or) = match (simple(d), simple(key), written(or.span)) {
                (Some(d), Some(key), Some(or)) => (d, key, or),
                _ => (t!("dict", "dico"), t!("key", "cle"), t!("default", "defaut")),
            };
            Some(t!(
                "with a default value: `unwrap_or(get({d} {key}) {or})`",
                "avec une valeur par défaut : `unwrap_or(get({d} {key}) {or})`"
            ))
        }
        // JavaScript's `users.sort(fn(a b) = a.age - b.age)`, or a key.
        ("sort", [xs, f]) if kinds.get(1) == Some(&FUNC) => {
            let xs = simple(xs).unwrap_or_else(|| t!("list", "liste"));
            let (by, param, key) = sort_function(f).unwrap_or(("sort_by", "x".into(), "x.age".into()));
            Some(t!(
                "to choose what to sort by, give a function of one element: `{by}({xs} fn({param}) = {key})`",
                "pour choisir selon quoi trier, donnez une fonction d'un élément : `{by}({xs} fn({param}) = {key})`"
            ))
        }
        _ => None,
    }
}

/// `fn(a b) = a.age - b.age`: the function to sort by, `a` and `a.age`.
fn sort_function(f: &Expr) -> Option<(&'static str, String, String)> {
    let ExprKind::Lambda(def) = &f.kind else { return None };
    let [clause] = def.clauses.as_slice() else { return None };
    let name = |p: &crate::ast::Pattern| match p.kind {
        crate::ast::PatKind::Bind(s) => Some(s),
        _ => None,
    };
    let field = |e: &Expr| match &e.kind {
        ExprKind::Field(x, field, _) => match x.kind {
            ExprKind::Var(s) => Some((s, field.to_string())),
            _ => None,
        },
        _ => None,
    };
    match clause.params.as_slice() {
        [p] => Some(("sort_by", name(p)?.to_string(), written(clause.body.span)?)),
        [p, q] => {
            let (p, q) = (name(p)?, name(q)?);
            let ExprKind::Binary(BinOp::Sub, l, r, _) = &clause.body.kind else { return None };
            let ((l, lf), (r, rf)) = (field(l)?, field(r)?);
            let by = match () {
                _ if lf != rf => return None,
                _ if (l, r) == (p, q) => "sort_by",
                _ if (l, r) == (q, p) => "sort_by_desc",
                _ => return None,
            };
            Some((by, p.to_string(), format!("{p}.{lf}")))
        }
        _ => None,
    }
}

/// `{}` and `{a: 1}` are records, not dicts: for a loop.
pub fn record_or_dict() -> String {
    t!(
        "for keys that are data, use a dict: start with `dict()`, not `{{}}` (an empty record), or write `for key value in dict(record) do`",
        "pour des clés qui sont des données, utilisez un dictionnaire : commencez par `dict()`, pas `{{}}` (un enregistrement vide), ou écrivez `for cle valeur in dict(enreg) do`"
    )
}

/// A text that would be a number with a point in place of its comma.
pub fn comma(text: &str, f: &str) -> Option<String> {
    let t = text.trim();
    let point = t.replacen(',', ".", 1);
    if !t.contains(',') || point.replace('_', "").parse::<f64>().is_err() {
        return None;
    }
    // `int("4,5")` too: `int` reads the text "4.5".
    Some(t!(
        "decimal numbers are written with a point: `{point}`; to accept a comma too: `{f}(replace(t \",\" \".\"))`",
        "les nombres décimaux s'écrivent avec un point : `{point}` ; pour accepter aussi la virgule : `{f}(replace(t \",\" \".\"))`"
    ))
}
