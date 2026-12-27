//! `rythme verify`: what is known of the promises of a program (`requires`,
//! `ensures`, `invariant`, `where`) without running it.
//!
//! Each promise gets one word, always the weakest one that is certain:
//! `PROVED` (true each time, for every value), `CHECKED` (looked at while the
//! program runs, which stops when it is false) or `BROKEN` (a case where it is
//! false was found). `docs/VERIFICATION.md` says exactly what they mean, and
//! what a report must say with them.
//!
//! The words, the keys and the names of the JSON report are in English in
//! every language, like the codes of the errors.

mod numbers;
mod reason;
mod tried;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

use crate::ast::{self, Expr, ExprKind, Item, PromiseKind, Stmt};
use crate::driver::{find_program, Driver, Module};
use crate::lsp::json::{obj, Json};
use crate::machine::Format;
use crate::source::{self, Span};
use crate::symbol::Sym;

use reason::{each_expr, Reasoner, Scope, Seen, What, Why, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Word {
    Proved,
    Checked,
    Broken,
}

impl Word {
    fn text(self) -> &'static str {
        match self {
            Word::Proved => "PROVED",
            Word::Checked => "CHECKED",
            Word::Broken => "BROKEN",
        }
    }
}

/// A line of the report.
struct Line {
    what: What,
    at: Span,
    /// The condition, as written.
    text: String,
    word: Word,
    why: String,
    values: Option<String>,
    assumes: Vec<Rc<str>>,
    /// How many cases were tried, by running the function.
    cases: usize,
}

struct Report {
    path: String,
    sha256: String,
    lines: Vec<Line>,
    /// Why the program may never end; `None` when it always does.
    may_not_end: Option<String>,
}

/// `rythme verify file.ry`
pub fn command(files: &[String], format: Format) -> i32 {
    let mut reports = Vec::new();
    for name in files {
        let mut driver = Driver::new();
        let loaded = match find_program(name, &[]) {
            Ok(path) => driver.load_file(&path).map(|m| (path, m)),
            Err(d) => {
                driver.report(&d);
                None
            }
        };
        // A file with errors: they are shown, there is nothing to verify yet.
        let Some((path, module)) = loaded else { return 1 };
        reports.push(verify(&path, &module, &driver, true));
    }
    match format {
        Format::Json => crate::machine::print(json(&reports)),
        Format::Text => reports.iter().for_each(|r| crate::io::out(&text(r))),
    }
    i32::from(reports.iter().any(|r| overall(r) == "BROKEN"))
}

/// The report of a file as JSON, for the tests; empty when it has errors.
/// No value is tried: a false `PROVED` would be hidden by the `BROKEN` found.
pub fn json_of(path: &Path) -> String {
    let mut driver = Driver::new();
    driver.quiet = true;
    let module = driver.load_file(path);
    module.map(|m| json(&[verify(path, &m, &driver, false)]).to_string()).unwrap_or_default()
}

fn verify(path: &Path, module: &Rc<Module>, driver: &Driver, tries: bool) -> Report {
    let world = world(module, driver);
    let mut reasoner = Reasoner::new(&world);
    reasoner.file(&module.items);
    let mut found: BTreeMap<_, (Seen, usize)> = reasoner.places.iter().map(|(p, s)| (*p, (s.clone(), 0))).collect();
    // A function that nothing calls here, or whose calls may not all be seen.
    each_expr(&module.items, &mut |e| {
        let ExprKind::Promise(p) = &e.kind else { return };
        if p.kind == PromiseKind::Requires {
            let called = found.keys().any(|(_, what, cond)| *what == What::Requires && *cond == p.at);
            if !called || reasoner.lost {
                let why = if reasoner.lost { Why::NotFollowed } else { Why::NoCall };
                found.insert((p.at, What::Requires, p.at), (Seen { why: Some(why), ..Seen::default() }, 0));
            }
        }
    });
    for item in &module.items {
        let Item::Type(t) = item else { continue };
        if let Some(rule) = &t.rule {
            if reasoner.lost || !found.keys().any(|(_, what, cond)| *what == What::Where && *cond == rule.span) {
                let why = if reasoner.lost { Why::NotFollowed } else { Why::NoCall };
                found.insert((rule.span, What::Where, rule.span), (Seen { why: Some(why), ..Seen::default() }, 0));
            }
        }
    }
    if tries {
        tried::try_functions(path, &module.items, &mut found);
    }
    // (The conditions of another file are in the report of that file.)
    let own = file_of(&module.items);
    let here = found.into_iter().filter(|((at, ..), _)| Some(at.file) == own);
    let mut lines: Vec<Line> = here.map(|(place, (seen, cases))| line(place, seen, cases)).collect();
    lines.sort_by_key(|l| (l.at.start, l.at.end, l.what));
    let source = std::fs::read(path).unwrap_or_default();
    Report {
        path: crate::project::shown(path),
        sha256: crate::sha256::hex(&source),
        lines,
        may_not_end: may_not_end(&module.items, &world, &reasoner),
    }
}

fn line((at, what, cond): reason::Place, seen: Seen, cases: usize) -> Line {
    let word = match &seen {
        Seen { broken: Some(_), .. } => Word::Broken,
        Seen { proved: true, .. } => Word::Proved,
        _ => Word::Checked,
    };
    let text = match what {
        What::Division => t!("the divisor is not 0", "le diviseur n'est pas 0"),
        What::Index => t!("the index is in the list", "l'indice est dans la liste"),
        _ => ast::short_text(cond),
    };
    let values = seen.broken.filter(|v| !v.is_empty());
    let why = match (word, &seen.why) {
        (Word::Proved, _) => t!("by the integer rules", "par les règles des entiers"),
        (Word::Broken, _) => match &values {
            Some(v) => t!("false with {v}", "faux avec {v}"),
            None => t!("false each time", "faux à chaque fois"),
        },
        (_, Some(Why::NoType(s))) => t!("the type of `{s}` is not written: `{s}: Int`?", "le type de `{s}` n'est pas écrit : `{s}: Int` ?"),
        (_, Some(Why::NoProof)) => t!("no proof found", "pas de preuve trouvée"),
        (_, Some(Why::AsValue)) => {
            t!("called through a value, with arguments not known here", "appelée par une valeur, avec des arguments inconnus ici")
        }
        (_, Some(Why::NotFollowed)) => {
            t!("this code is never reached, or too complex to follow", "ce code n'est jamais atteint, ou trop complexe à suivre")
        }
        (_, Some(Why::NoCall)) => t!("nothing uses it in this file", "rien ne s'en sert dans ce fichier"),
        (_, Some(Why::Unknown) | None) => t!("it depends on a value not known here", "cela dépend d'une valeur inconnue ici"),
    };
    Line { what, at, text, word, why, values, assumes: seen.assumes.into_iter().collect(), cases }
}

/// What each file of the program sees: its own names, then those of the files it uses.
fn world(module: &Rc<Module>, driver: &Driver) -> World {
    let mut all = driver.modules();
    all.push(module.clone());
    let by_key: HashMap<_, _> = driver.modules().into_iter().filter_map(|m| Some(((m.path.clone()?, m.ns), m))).collect();
    let mut world = World::new();
    for m in &all {
        let Some(file) = file_of(&m.items) else { continue };
        let mut scope = Scope::default();
        let add = |scope: &mut Scope, start: &Rc<Module>, name: Option<Sym>| {
            let (mut seen, mut next) = (HashSet::new(), vec![start.clone()]);
            while let Some(m) = next.pop() {
                if seen.insert(Rc::as_ptr(&m)) {
                    next.extend(m.deps.iter().filter_map(|k| by_key.get(k).cloned()));
                    scope.add(&m.items, name);
                }
            }
        };
        for (name, key) in &m.named {
            if let Some(used) = by_key.get(key) {
                add(&mut scope, used, Some(*name));
            }
        }
        for used in m.deps.iter().filter_map(|k| by_key.get(k)) {
            add(&mut scope, used, None);
        }
        // Last: its own names win.
        scope.add(&m.items, None);
        world.insert(file, scope);
    }
    world
}

fn file_of(items: &[Item]) -> Option<u32> {
    items.iter().find_map(|item| match item {
        Item::Stmt(Stmt::Fn(def)) => Some(def.span.file),
        Item::Stmt(Stmt::Let(_, e) | Stmt::Expr(e)) => Some(e.span.file),
        Item::Type(t) => Some(t.span.file),
        Item::Test(_, _, span) => Some(span.file),
        Item::Use(_) => None,
    })
}

/// Something in the program may go on for ever, or this is not known.
fn may_not_end(items: &[Item], world: &World, reasoner: &Reasoner) -> Option<String> {
    let scope = file_of(items).and_then(|f| world.get(&f))?;
    if items.iter().any(|i| matches!(i, Item::Use(_))) {
        return Some(t!("it uses other files", "il utilise d'autres fichiers"));
    }
    let mut why = None;
    let mut bound: HashSet<Sym> = HashSet::new();
    fn names(p: &ast::Pattern, bound: &mut HashSet<Sym>) {
        let mut out = Vec::new();
        p.bindings(&mut out);
        bound.extend(out.into_iter().map(|(s, _)| s));
    }
    let of_def = |d: &ast::FnDef, bound: &mut HashSet<Sym>| d.clauses.iter().flat_map(|c| &c.params).for_each(|p| names(p, bound));
    for item in items {
        match item {
            Item::Stmt(Stmt::Fn(d)) => of_def(d, &mut bound),
            Item::Stmt(Stmt::Let(p, _)) => names(p, &mut bound),
            _ => {}
        }
    }
    each_expr(items, &mut |e| match &e.kind {
        ExprKind::Lambda(d) => of_def(d, &mut bound),
        ExprKind::Match(_, arms) => arms.iter().for_each(|a| names(&a.pat, &mut bound)),
        ExprKind::Block(stmts) => stmts.iter().for_each(|s| match s {
            Stmt::Let(p, _) => names(p, &mut bound),
            Stmt::Fn(d) => {
                bound.extend(d.name);
                of_def(d, &mut bound);
            }
            Stmt::Expr(_) => {}
        }),
        _ => {}
    });
    let unknown = |s: Sym| {
        // (A task ends when its function does, and `await` with it.)
        let ends = |f: &str| reason::only_computes(f) && f != "unfold" || matches!(f, "await" | "await_all" | "await_for" | "cancel");
        let known = scope.has_function(s) || scope.is_builtin(s) && ends(&s.name());
        bound.contains(&s) || !known && !matches!(&*s.name(), "print" | "debug")
    };
    each_expr(items, &mut |e| {
        let found = match &e.kind {
            ExprKind::While(..) if !reasoner.loop_ends(e.span) => Some(t!("a `while` may never end", "un `while` peut ne jamais finir")),
            ExprKind::Call(f, _) => match &f.kind {
                ExprKind::Var(s) if unknown(*s) => Some(t!("what `{s}` does is not known here", "ce que fait `{s}` n'est pas connu ici")),
                ExprKind::Var(_) | ExprKind::Ctor(_) | ExprKind::Lambda(_) => None,
                _ => Some(t!("it calls a function that is not known here", "il appelle une fonction inconnue ici")),
            },
            ExprKind::Method(_, s, _, _) if unknown(*s) => {
                Some(t!("what `{s}` does is not known here", "ce que fait `{s}` n'est pas connu ici"))
            }
            _ => None,
        };
        if why.is_none() {
            why = found;
        }
    });
    why.or_else(|| calls_itself(items, scope, reasoner).map(|s| t!("`{s}` calls itself", "`{s}` s'appelle elle-même")))
}

/// A function that may come back to itself, by the names written in the functions.
fn calls_itself(items: &[Item], scope: &Scope, reasoner: &Reasoner) -> Option<Sym> {
    let mut uses: HashMap<Sym, HashSet<Sym>> = HashMap::new();
    for item in items {
        let Item::Stmt(Stmt::Fn(d)) = item else { continue };
        let Some(name) = d.name else { continue };
        let mut found = HashSet::new();
        let mut see = |e: &Expr| match &e.kind {
            ExprKind::Var(s) | ExprKind::Method(_, s, _, _) if scope.has_function(*s) => drop(found.insert(*s)),
            ExprKind::Field(_, s, _) if scope.has_function(Sym::new(s)) => drop(found.insert(Sym::new(s))),
            _ => {}
        };
        each_expr(std::slice::from_ref(item), &mut |e| see(e));
        if reasoner.function_ends(d) {
            found.remove(&name);
        }
        uses.insert(name, found);
    }
    let reaches = |from: Sym| {
        let (mut seen, mut next) = (HashSet::new(), vec![from]);
        while let Some(s) = next.pop() {
            for t in uses.get(&s).into_iter().flatten() {
                if *t == from {
                    return true;
                }
                if seen.insert(*t) {
                    next.push(*t);
                }
            }
        }
        false
    };
    let mut all: Vec<Sym> = uses.keys().copied().collect();
    all.sort_by_key(|s| s.name());
    all.into_iter().find(|s| reaches(*s))
}

/// One word for several lines, and how many have each.
fn summary<'a>(lines: impl Iterator<Item = &'a Line>) -> (&'static str, Vec<(Word, usize)>) {
    let mut counts = [(Word::Proved, 0), (Word::Checked, 0), (Word::Broken, 0)];
    lines.for_each(|l| counts.iter_mut().filter(|(w, _)| *w == l.word).for_each(|(_, n)| *n += 1));
    let counts: Vec<(Word, usize)> = counts.into_iter().filter(|(_, n)| *n > 0).collect();
    let word = match &counts[..] {
        [] => "NONE",
        [(w, _)] => w.text(),
        all if all.iter().any(|(w, _)| *w == Word::Broken) => "BROKEN",
        _ => "PARTIAL",
    };
    (word, counts)
}

fn overall(r: &Report) -> &'static str {
    let word = |w| r.lines.iter().any(|l| l.word == w);
    if word(Word::Broken) {
        "BROKEN"
    } else if word(Word::Checked) || r.may_not_end.is_some() || r.lines.is_empty() {
        "NOT FULLY VERIFIED"
    } else {
        "FULLY VERIFIED"
    }
}

fn place(at: Span) -> (usize, usize) {
    source::get(at.file).map_or((1, 1), |f| f.line_col(at.start as usize))
}

fn text(r: &Report) -> String {
    let mut out = format!("rythme verify {}        rythme {} · sha256:{}\n\n", r.path, crate::VERSION, &r.sha256[..12]);
    let mut part = |title: &str, (word, counts): (&str, Vec<(Word, usize)>)| {
        let counts: Vec<String> = counts.iter().map(|(w, n)| format!("{n} {}", w.text())).collect();
        out.push_str(format!("{title:<20}{word:<13}{}", counts.join(", ")).trim_end());
        out.push('\n');
    };
    part("Contracts", summary(r.lines.iter().filter(|l| l.what.is_promise())));
    part("Division by zero", summary(r.lines.iter().filter(|l| l.what == What::Division)));
    part("Index in range", summary(r.lines.iter().filter(|l| l.what == What::Index)));
    match &r.may_not_end {
        None => out.push_str("Termination         PROVED\n"),
        Some(why) => out.push_str(&format!("Termination         NOT PROVED   {why}\n")),
    }
    // Each promise, and the other places that are not proved.
    let shown: Vec<(String, &Line)> = r
        .lines
        .iter()
        .filter(|l| l.what.is_promise() || l.word != Word::Proved)
        .map(|l| {
            let word = if l.what.is_promise() { format!("{} ", l.what.word()) } else { String::new() };
            (format!("{}:{}  {word}{}", r.path, place(l.at).0, l.text), l)
        })
        .collect();
    let width = shown.iter().map(|(s, _)| s.chars().count()).max().unwrap_or(0).min(72);
    if !shown.is_empty() {
        out.push('\n');
    }
    for (what, l) in shown {
        let pad = " ".repeat(width.saturating_sub(what.chars().count()));
        out.push_str(&format!("{what}{pad}  {:<8} {}\n", l.word.text(), l.why));
        if !l.assumes.is_empty() {
            let list: Vec<&str> = l.assumes.iter().map(|a| &**a).collect();
            out.push_str(&t!("    relying on: {}\n", "    en s'appuyant sur : {}\n", list.join("; ")));
        }
        if l.cases > 0 && l.word == Word::Checked {
            out.push_str(&t!("    true in the {} cases tried\n", "    vrai dans les {} cas essayés\n", l.cases));
        }
    }
    out.push_str(&t!(
        "\nRelies on, not proved: the integer rules, the compiler, the virtual machine (TESTED); the types written in the code\nLeaves out: the other errors that stop a program, its time and its memory\n",
        "\nS'appuie sur ceci, sans l'avoir prouvé : les règles des entiers, le compilateur, la machine virtuelle (TESTED) ; les types écrits dans le code\nLaisse de côté : les autres erreurs qui arrêtent un programme, son temps et sa mémoire\n"
    ));
    out.push_str(&format!("\nOverall: {}\n", overall(r)));
    out
}

fn json(reports: &[Report]) -> Json {
    let mut lines = Vec::new();
    for r in reports {
        for l in &r.lines {
            let (row, column) = place(l.at);
            let mut o = obj([
                ("kind", l.what.word().into()),
                ("text", l.text.as_str().into()),
                ("at", obj([("path", r.path.as_str().into()), ("line", row.into()), ("column", column.into())])),
                ("status", l.word.text().into()),
            ]);
            match l.word {
                Word::Proved => {
                    o.set("by", "integers".into());
                    o.set("assumes", Json::Arr(l.assumes.iter().map(|a| (&**a).into()).collect()));
                }
                Word::Checked => {
                    o.set("why", l.why.as_str().into());
                    if l.cases > 0 {
                        o.set("cases", l.cases.into());
                    }
                }
                Word::Broken => o.set("values", l.values.as_deref().unwrap_or("").into()),
            }
            lines.push(o);
        }
    }
    let files = reports.iter().map(|r| {
        obj([
            ("path", r.path.as_str().into()),
            ("sha256", r.sha256.as_str().into()),
            ("termination", if r.may_not_end.is_none() { "PROVED" } else { "NOT PROVED" }.into()),
            ("overall", overall(r).into()),
        ])
    });
    let relies = [("integers", "TESTED"), ("compiler", "TESTED"), ("vm", "TESTED"), ("written_types", "NOT PROVED")];
    let all: Vec<&str> = reports.iter().map(overall).collect();
    let worst = ["BROKEN", "NOT FULLY VERIFIED"].into_iter().find(|w| all.contains(w)).unwrap_or("FULLY VERIFIED");
    let head = crate::machine::head("verify");
    crate::machine::with(
        head,
        vec![
            ("files", Json::Arr(files.collect())),
            ("promises", Json::Arr(lines)),
            ("relies_on", Json::Arr(relies.iter().map(|(n, s)| obj([("name", (*n).into()), ("status", (*s).into())])).collect())),
            ("overall", worst.into()),
        ],
    )
}
