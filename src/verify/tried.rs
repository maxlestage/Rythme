//! Runs the functions that only compute, on a few values: a promise that is
//! false for one of them is broken, for sure.
//!
//! The values are always the same ones, and nothing of the program runs but
//! these functions: no line of the file, no function that prints, asks or
//! writes.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::rc::Rc;

use crate::ast::{self, Expr, ExprKind, FnDef, Item, PatKind, PromiseKind, Stmt, TypeKind};
use crate::driver::Driver;
use crate::interp::Interp;
use crate::source::Span;
use crate::symbol::Sym;
use crate::value::{Record, Value};

use super::reason::{only_computes, Place, Seen, What};

/// The most cases for a function, and the calls each of them may make.
const CASES: usize = 300;
const CALLS: u64 = 20_000;

pub fn try_functions(path: &Path, items: &[Item], found: &mut BTreeMap<Place, (Seen, usize)>) {
    let functions: Vec<&Rc<FnDef>> = items
        .iter()
        .filter_map(|i| match i {
            Item::Stmt(Stmt::Fn(d)) => Some(d),
            _ => None,
        })
        .collect();
    let with_promises = |d: &FnDef| {
        let mut any = false;
        walk(d, &mut |e| {
            any |= matches!(&e.kind, ExprKind::Promise(p) if p.kind != PromiseKind::Requires) || matches!(e.kind, ExprKind::Call(..))
        });
        any
    };
    let chosen: Vec<&&Rc<FnDef>> = functions.iter().filter(|d| with_promises(d) && computes(d, &functions)).collect();
    if chosen.is_empty() || found.is_empty() {
        return;
    }
    // Another driver: it defines the functions, and runs no line of the file.
    let mut driver = Driver::new();
    driver.quiet = true;
    let Some(module) = driver.load_file(path) else { return };
    let here = crate::source::get(super::file_of(items).unwrap_or(0)).map(|f| f.text.clone());
    driver.definitions(&module);
    driver.interp.pure_only = true;
    for def in chosen {
        let (Some(name), Some(kinds)) = (def.name, kinds(def)) else { continue };
        let Some(f) = driver.interp.globals.get(&name).cloned() else { continue };
        let at = def.span;
        let mut kept = 0;
        for args in cases(&driver.interp, &kinds, &(numbers(def), decimals(def))) {
            driver.interp.set_step_limit(CALLS);
            let shown: Vec<String> = args.iter().map(Value::repr).collect();
            let done = crate::io::captured_by(|| driver.interp.call(f.clone(), args, at)).0;
            let d = match done {
                Ok(_) => {
                    kept += 1;
                    continue;
                }
                Err(d) => d,
            };
            // (An error of its own, or its own `requires`: not a case.)
            let Some(span) = d.span.filter(|s| d.code == "E029" && (s.start, s.end) != (at.start, at.end)) else { continue };
            let place = found.keys().copied().find(|(p, what, _)| {
                let same = (p.start, p.end) == (span.start, span.end) && what.is_promise();
                same && crate::source::get(p.file).map(|f| f.text.clone()) == here
            });
            if let Some((seen, _)) = place.and_then(|p| found.get_mut(&p)) {
                debug_assert!(!seen.proved, "proved, and false for {name}({})", shown.join(" "));
                if seen.broken.is_none() {
                    seen.broken = Some(format!("{name}({})", shown.join(" ")));
                }
            }
        }
        for (place, (_, cases)) in found.iter_mut() {
            let own = ast_promises(def).any(|s| s == place.0);
            if own && matches!(place.1, What::Ensures | What::Invariant) {
                *cases = kept;
            }
        }
    }
    driver.interp.set_step_limit(u64::MAX);
}

/// The places of the `ensures` and of the `invariant`s of a function.
fn ast_promises(def: &FnDef) -> impl Iterator<Item = Span> {
    let mut out = Vec::new();
    walk(def, &mut |e| {
        if let ExprKind::Promise(p) = &e.kind {
            out.push(p.at);
        }
    });
    out.into_iter()
}

fn walk(def: &FnDef, f: &mut dyn FnMut(&Expr)) {
    fn go(e: &Expr, f: &mut dyn FnMut(&Expr)) {
        f(e);
        super::reason::each_inner(e, &mut |x| go(x, f));
    }
    def.clauses.iter().flat_map(|c| c.guard.iter().chain(&c.defaults).chain([&c.body])).for_each(|e| go(e, f));
}

/// Does this function only compute, with functions that only compute?
fn computes(def: &Rc<FnDef>, functions: &[&Rc<FnDef>]) -> bool {
    let mut seen: HashSet<Sym> = HashSet::new();
    let mut next = vec![def.clone()];
    while let Some(d) = next.pop() {
        if d.is_async {
            return false;
        }
        // The names given inside it.
        let mut own: HashSet<Sym> = d.name.into_iter().collect();
        let mut names = Vec::new();
        d.clauses.iter().flat_map(|c| &c.params).for_each(|p| p.bindings(&mut names));
        walk(&d, &mut |e| match &e.kind {
            ExprKind::Lambda(d) => d.clauses.iter().flat_map(|c| &c.params).for_each(|p| p.bindings(&mut names)),
            ExprKind::Match(_, arms) => arms.iter().for_each(|a| a.pat.bindings(&mut names)),
            ExprKind::Block(stmts) => stmts.iter().for_each(|s| match s {
                Stmt::Let(p, _) => p.bindings(&mut names),
                Stmt::Fn(d) => {
                    own.extend(d.name);
                    d.clauses.iter().flat_map(|c| &c.params).for_each(|p| p.bindings(&mut names));
                }
                Stmt::Expr(_) => {}
            }),
            _ => {}
        });
        own.extend(names.into_iter().map(|(s, _)| s));
        let mut ok = true;
        let mut use_name = |s: Sym, written: bool| {
            if own.contains(&s) || &*s.name() == "result" {
                return;
            }
            match functions.iter().find(|f| f.name == Some(s)) {
                Some(f) => {
                    if seen.insert(s) {
                        next.push((*f).clone());
                    }
                }
                None if crate::builtins::lookup(&s.name()).is_some() => ok &= only_computes(&s.name()),
                None => ok &= !written,
            }
        };
        walk(&d, &mut |e| match &e.kind {
            ExprKind::Var(s) => use_name(*s, true),
            ExprKind::Method(_, s, _, _) => use_name(*s, true),
            ExprKind::Field(_, s, _) => use_name(Sym::new(s), false),
            _ => {}
        });
        if !ok {
            return false;
        }
    }
    true
}

enum Kind {
    Int,
    Float,
    Bool,
    Ints,
    Floats,
    Text,
    ListOfTexts,
    /// `Option(Int)`, or of another simple kind.
    Option(Box<Kind>),
    /// `{x: Int ok: Bool}`
    Fields(Vec<(Rc<str>, Kind)>),
    /// `Dict(Text Int)`, or with keys that are whole numbers.
    Texts,
    Numbers,
}

/// The kinds of its parameters, when they are written and simple.
fn kinds(def: &FnDef) -> Option<Vec<Kind>> {
    let [clause] = &def.clauses[..] else { return None };
    let kind = |p: &ast::Pattern| {
        let t = p.ty.as_ref().filter(|_| matches!(p.kind, PatKind::Bind(_)))?;
        kind_of(t, 0)
    };
    clause.params.iter().map(kind).collect()
}

fn kind_of(t: &ast::TypeExpr, depth: usize) -> Option<Kind> {
    let is = |t: &ast::TypeExpr, name: &str| matches!(&t.kind, TypeKind::Named(n, args) if args.is_empty() && &*n.name() == name);
    match &t.kind {
        _ if is(t, "Int") => Some(Kind::Int),
        _ if is(t, "Float") => Some(Kind::Float),
        _ if is(t, "Bool") => Some(Kind::Bool),
        _ if is(t, "Text") => Some(Kind::Text),
        TypeKind::List(inside) if is(inside, "Int") => Some(Kind::Ints),
        TypeKind::List(inside) if is(inside, "Float") => Some(Kind::Floats),
        TypeKind::List(inside) if is(inside, "Text") => Some(Kind::ListOfTexts),
        TypeKind::Named(n, args) => match (&*n.name(), &args[..]) {
            ("List", [of]) if is(of, "Int") => Some(Kind::Ints),
            ("List", [of]) if is(of, "Float") => Some(Kind::Floats),
            ("List", [of]) if is(of, "Text") => Some(Kind::ListOfTexts),
            ("Option", [of]) if depth < 2 => Some(Kind::Option(Box::new(kind_of(of, depth + 1)?))),
            ("Dict", [key, of]) if is(of, "Int") && is(key, "Text") => Some(Kind::Texts),
            ("Dict", [key, of]) if is(of, "Int") && is(key, "Int") => Some(Kind::Numbers),
            _ => None,
        },
        TypeKind::Record(fields) if depth < 2 => {
            let all: Option<Vec<_>> = fields.iter().map(|(k, t)| Some((k.clone(), kind_of(t, depth + 1)?))).collect();
            all.map(Kind::Fields)
        }
        _ => None,
    }
}

/// The numbers to try: small ones, and those around the ones of the function.
fn numbers(def: &FnDef) -> Vec<i64> {
    let mut near = BTreeSet::new();
    walk(def, &mut |e| {
        if let ExprKind::Int(n) = e.kind {
            near.extend([n.saturating_sub(1), n, n.saturating_add(1), n.saturating_neg()]);
        }
    });
    let mut out = vec![0, 1, -1, 2, -2, 3, -3, 4, 5, 7, -7, 10, 12, 25, 100, -100];
    out.extend(near.into_iter().filter(|n| n.abs() <= 100_000).take(24));
    let mut seen = HashSet::new();
    out.retain(|n| seen.insert(*n));
    out
}

/// The decimal numbers to try.
fn decimals(def: &FnDef) -> Vec<f64> {
    let mut out = vec![0.0, 1.0, -1.0, 0.5, 2.0, -0.5, 1.5, -2.5, 3.0, 0.1, 10.0, 99.99, -100.0, 1000.0];
    walk(def, &mut |e| {
        if let ExprKind::Float(x) = e.kind {
            out.extend([x, -x, x / 2.0, x + 1.0].into_iter().filter(|x| x.is_finite()));
        }
    });
    let mut seen = HashSet::new();
    out.retain(|x| seen.insert(x.to_bits()));
    out.truncate(30);
    out
}

/// The arguments to try, the simplest ones first.
fn cases(it: &Interp, kinds: &[Kind], numbers: &(Vec<i64>, Vec<f64>)) -> Vec<Vec<Value>> {
    let mut out = together(kinds.iter().map(|k| values(it, k, numbers)).collect());
    out.truncate(CASES);
    out
}

/// Some values of this kind, the simplest ones first.
fn values(it: &Interp, kind: &Kind, numbers: &(Vec<i64>, Vec<f64>)) -> Vec<Value> {
    let ints = |ns: &[i64]| Value::list(ns.iter().map(|n| Value::Int(*n)).collect());
    let dict = |pairs: &[(Value, i64)]| Value::dict(pairs.iter().map(|(k, n)| (k.clone(), Value::Int(*n))).collect());
    let some = |key: &dyn Fn(i64) -> Value| {
        let all: [&[(i64, i64)]; 6] = [&[], &[(0, 0)], &[(1, 1)], &[(0, 1), (1, -2)], &[(1, 5), (2, 0), (3, 3)], &[(0, -1), (2, 7)]];
        all.iter().map(|ps| dict(&ps.iter().map(|(k, n)| (key(*k), *n)).collect::<Vec<_>>())).collect()
    };
    match kind {
        Kind::Float => numbers.1.iter().map(|x| Value::Float(*x)).collect(),
        Kind::Floats => {
            let all: [&[f64]; 6] = [&[], &[0.0], &[1.5], &[-1.0], &[0.5, 2.0, 3.25], &[3.0, -2.5, 0.0]];
            all.map(|xs| Value::list(xs.iter().map(|x| Value::Float(*x)).collect())).to_vec()
        }
        Kind::Int => numbers.0.iter().map(|n| Value::Int(*n)).collect(),
        Kind::Bool => vec![Value::Bool(false), Value::Bool(true)],
        Kind::Ints => [&[][..], &[0], &[1], &[-1], &[1, 2, 3], &[3, -2], &[-5, -5], &[7, 0, 7, 2]].map(ints).to_vec(),
        Kind::Text => ["", "a", "ab", " a ", "12", "-3", "a,b", "é", "hello world"].map(|t| Value::Text(t.into())).to_vec(),
        Kind::ListOfTexts => {
            let all: [&[&str]; 5] = [&[], &["a"], &[""], &["ab", "", "c"], &["12", "x"]];
            all.map(|ts| Value::list(ts.iter().map(|t| Value::Text((*t).into())).collect())).to_vec()
        }
        Kind::Option(of) => std::iter::once(it.none()).chain(values(it, of, numbers).into_iter().map(|v| it.some(v))).collect(),
        Kind::Numbers => some(&Value::Int),
        Kind::Texts => some(&|n| Value::Text(["", "a", "b", "Ana"][n as usize].into())),
        Kind::Fields(fields) => together(fields.iter().map(|(_, k)| values(it, k, numbers)).collect())
            .into_iter()
            .map(|vals| {
                let mut r = Record::default();
                fields.iter().zip(vals).for_each(|((k, _), v)| r.set(k.clone(), v));
                Value::Record(Rc::new(r))
            })
            .collect(),
    }
}

/// One of each, in every way, the simplest ones first.
fn together(choices: Vec<Vec<Value>>) -> Vec<Vec<Value>> {
    let mut out: Vec<Vec<Value>> = Vec::new();
    // By how far each choice is from the first one, all together.
    let most: usize = choices.iter().map(|c| c.len().saturating_sub(1)).sum();
    fn fill(choices: &[Vec<Value>], left: usize, args: &mut Vec<Value>, out: &mut Vec<Vec<Value>>) {
        if out.len() >= CASES {
            return;
        }
        let Some((first, rest)) = choices.split_first() else {
            if left == 0 {
                out.push(args.clone());
            }
            return;
        };
        for (i, value) in first.iter().enumerate().take(left + 1) {
            args.push(value.clone());
            fill(rest, left - i, args, out);
            args.pop();
        }
    }
    for total in 0..=most {
        fill(&choices, total, &mut Vec::new(), &mut out);
    }
    out
}
