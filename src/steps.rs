//! Step-by-step evaluation, for teaching: `rythme steps file.ry` (in French
//! `rythme etapes`), `:steps` in the REPL and the "Steps" button of the
//! playground show how each expression is reduced, in the substitution model:
//!
//! ```text
//! fib(3)
//!   → fib(2) + fib(1)
//!   → fib(1) + fib(0) + fib(1)
//!   → ...
//!   → 2
//! ```
//!
//! This is a small evaluator of its own, over the syntax tree: the expression
//! being computed is a term, in which the arguments of a call are written
//! into the body of the function. It follows the interpreter exactly (the
//! same order of evaluation, the same errors), and uses its operations, its
//! built-in functions and its patterns, so that each result is the one the
//! program gives when it runs (`tests/steps.rs` checks it on every example).
//!
//! A step is one call or one operation. A call shows the body of the
//! function with its arguments in place, already simplified as far as it can
//! be without calling another function: `fib(3)` gives `fib(2) + fib(1)`, not
//! `if 3 < 2 then 3 else fib(3 - 1) + fib(3 - 2)`. Built-in functions, and
//! functions of other files, give their result in one step.
//!
//! Code that loops, changes names or uses `return` is not such a term: it is
//! followed line by line (`Stepper::follow`), with the values of its names,
//! and its expressions are the terms. What is no longer shown of it runs in
//! the interpreter (`Stepper::unseen`).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::compile;
use crate::diagnostic::{Diagnostic, Fallible};
use crate::driver::{Driver, Module, Reported};
use crate::interp::{self, too_big, Interp, Mode, Wrap, MAX_LIST, MAX_TEXT};
use crate::io::RealPath;
use crate::source::Span;
use crate::symbol::Sym;
use crate::value::*;
use crate::vm::{set_part, ChangeStep};

/// The limits of a step-by-step evaluation.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Steps shown for each expression; the rest is computed without being shown.
    pub max_steps: usize,
    /// The longest line shown, in characters.
    pub width: usize,
    /// Steps made in all, shown or not, before the evaluation is stopped (a
    /// program that never ends).
    pub limit: u64,
    /// Show the steps (otherwise only compute, for the tests).
    pub show: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options { max_steps: 200, width: 100, limit: 10_000_000, show: true }
    }
}

/// The most lines shown for one step.
const MAX_LINES: usize = 24;

/// How deep a call is still followed line by line: deeper, it is one step.
const MAX_LEVEL: usize = 12;

/// How deeply terms may be nested: each level is a nested call of the
/// functions below, and a browser has a small stack.
#[cfg(target_arch = "wasm32")]
const MAX_DEPTH: u32 = 1200;
#[cfg(not(target_arch = "wasm32"))]
const MAX_DEPTH: u32 = 10_000;

// ----- terms --------------------------------------------------------------

/// An expression being computed: the syntax tree, where the names already
/// known are replaced by their values.
struct Term {
    k: K,
    /// Where its own errors are shown.
    span: Span,
    /// The expression it came from: where its value is said to come from.
    /// (`hide(x)` becomes `x`, but an error about its value points at `hide(x)`.)
    outer: Span,
}

enum K {
    Val(Value),
    /// A local name whose value is not known yet (defined by a block or a
    /// case of `match` around it, before it runs).
    Local(Sym),
    /// A name of the program, looked up when it is needed.
    Global(Sym),
    Template(Vec<Part>),
    List(Vec<Elem>),
    Record(Vec<Fld>),
    /// An anonymous function, with the values of the names it uses.
    Lambda(Rc<FnDef>, Env),
    Call(Box<Term>, Vec<Term>, Look),
    /// `value.name(args)`: the value, the name, the function `name` and the arguments.
    Method(Box<Term>, Sym, Box<Term>, Vec<Term>, Span),
    /// `value.name`: the field `name`, or else the function `name` (the
    /// last term) called with the value.
    Field(Box<Term>, Rc<str>, Span, Box<Term>),
    Index(Box<Term>, Box<Term>),
    Unary(UnOp, Box<Term>),
    Binary(BinOp, Box<Term>, Box<Term>, Span),
    Logic(BinOp, Box<Term>, Box<Term>),
    /// The right side of `and` / `or`, whose value must be true or false.
    Truth(Box<Term>),
    If(Box<Term>, Box<Term>, Box<Term>),
    Match(Box<Term>, Vec<Arm>),
    Block(Vec<St>),
    Try(Box<Term>),
    Range(Box<Term>, Box<Term>),
    /// Only shown, like the two below: such code is followed line by line
    /// (see `Stepper::follow`). What it goes through, its names and its body.
    For(Box<Term>, Rc<FnDef>, Env),
    While(Box<Term>, Box<Term>),
    Return(Box<Term>),
    /// `break` or `continue`.
    Jump(&'static str),
    /// `[y][x] += 1`, after the name that changes.
    Change(Vec<Hop>, Option<BinOp>, Box<Term>),
    /// `requires`, `ensures`, `invariant`, and the condition.
    Promise(&'static str, Box<Term>),
    /// The body of a called function: where a `?` returns to, and the
    /// function named in the call trace of an error. Not shown.
    Frame(Box<Term>, Option<(Rc<FnDef>, Span)>),
}

enum Part {
    Lit(Rc<str>),
    Expr(Term),
}

/// A step to a part of a value: `.x` or `[i]`.
enum Hop {
    Field(Rc<str>),
    Index(Term),
}

enum Elem {
    One(Term),
    Spread(Term),
}

enum Fld {
    Field(Rc<str>, Term),
    Spread(Term),
}

struct Arm {
    pat: Pattern,
    guard: Option<Term>,
    body: Term,
}

enum St {
    Let(Pattern, Term),
    Expr(Term),
    /// Local functions written one after the other (they see each other).
    Fns(Vec<Rc<FnDef>>, Env),
    /// `name = fn(...) = ...`, which sees itself.
    SelfFn(Sym, Rc<FnDef>, Env),
}

/// How a call is written.
#[derive(Clone)]
enum Look {
    Plain,
    /// `x.name(args)`, calling `name(x args)`.
    Method(Sym),
    /// `record.name(args)`, calling the function in the field `name`.
    Field(Value, Sym),
}

/// The values of names, for the functions made while stepping.
type Env = Vec<(Sym, Value)>;

/// Names visible while a piece of code becomes a term: a value, or `None`
/// for a local name defined later.
type Sub = Vec<(Sym, Option<Value>)>;

impl Term {
    fn new(k: K, span: Span) -> Term {
        Term { k, span, outer: span }
    }

    fn val(v: Value, span: Span) -> Term {
        Term::new(K::Val(v), span)
    }

    fn value(&self) -> Option<&Value> {
        match &self.k {
            K::Val(v) => Some(v),
            _ => None,
        }
    }
}

/// The value of a term known to be a value.
fn v(t: &Term) -> &Value {
    match &t.k {
        K::Val(v) => v,
        _ => unreachable!("a value"),
    }
}

/// Puts `new` in the place of `t`, the expression it comes from.
fn replace(t: &mut Term, mut new: Term) {
    new.outer = t.outer;
    *t = new;
}

fn take(t: &mut Term) -> Term {
    std::mem::replace(t, Term::val(Value::Unit, t.span))
}

fn bound_names(p: &Pattern) -> Vec<Sym> {
    let mut out = Vec::new();
    p.bindings(&mut out);
    out.into_iter().map(|(s, _)| s).collect()
}

fn lookup(sub: &Sub, s: Sym) -> Option<&Option<Value>> {
    sub.iter().rev().find(|(n, _)| *n == s).map(|(_, v)| v)
}

/// The known values of `sub`, without the names hidden by a later one.
fn env_of(sub: &Sub) -> Env {
    let mut seen = HashSet::new();
    let mut env = Vec::new();
    for (s, val) in sub.iter().rev() {
        if seen.insert(*s) {
            if let Some(val) = val {
                env.push((*s, val.clone()));
            }
        }
    }
    env.reverse();
    env
}

fn key(k: &str) -> Rc<str> {
    Sym::new(k).name()
}

/// Turns code into a term, replacing the names of `sub` by their values.
fn convert(e: &Expr, sub: &mut Sub) -> Term {
    let span = e.span;
    let bx = |x: &Expr, sub: &mut Sub| Box::new(convert(x, sub));
    let k = match &e.kind {
        ExprKind::Unit => K::Val(Value::Unit),
        ExprKind::Bool(b) => K::Val(Value::Bool(*b)),
        ExprKind::Int(n) => K::Val(Value::Int(*n)),
        ExprKind::Big(n) => K::Val(Value::Big(n.clone())),
        ExprKind::Float(f) => K::Val(Value::Float(*f)),
        ExprKind::Text(s) => K::Val(Value::Text(s.into())),
        ExprKind::Symbol(s) => K::Val(Value::Symbol(*s)),
        ExprKind::Template(parts) => K::Template(
            parts
                .iter()
                .map(|p| match p {
                    TemplatePart::Lit(l) => Part::Lit(l.clone()),
                    TemplatePart::Expr(x) => Part::Expr(convert(x, sub)),
                })
                .collect(),
        ),
        ExprKind::Var(s) | ExprKind::Ctor(s) => name_term(sub, *s),
        ExprKind::List(items) => K::List(
            items
                .iter()
                .map(|it| match it {
                    ListItem::One(x) => Elem::One(convert(x, sub)),
                    ListItem::Spread(x) => Elem::Spread(convert(x, sub)),
                })
                .collect(),
        ),
        ExprKind::Record(items) => K::Record(
            items
                .iter()
                .map(|it| match it {
                    RecordItem::Field(k, _, x) => Fld::Field(key(k), convert(x, sub)),
                    RecordItem::Spread(x) => Fld::Spread(convert(x, sub)),
                })
                .collect(),
        ),
        ExprKind::Lambda(def) => K::Lambda(def.clone(), env_of(sub)),
        ExprKind::Call(f, args) => K::Call(bx(f, sub), args.iter().map(|a| convert(a, sub)).collect(), Look::Plain),
        ExprKind::Method(recv, name, args, nspan) => {
            let recv = bx(recv, sub);
            let func = Box::new(Term::new(name_term(sub, *name), *nspan));
            K::Method(recv, *name, func, args.iter().map(|a| convert(a, sub)).collect(), *nspan)
        }
        ExprKind::Field(x, name, nspan) => {
            let func = Box::new(Term::new(name_term(sub, Sym::new(name)), *nspan));
            K::Field(bx(x, sub), key(name), *nspan, func)
        }
        ExprKind::Index(a, b) => K::Index(bx(a, sub), bx(b, sub)),
        ExprKind::Unary(op, x) => K::Unary(*op, bx(x, sub)),
        ExprKind::Binary(op @ (BinOp::And | BinOp::Or), l, r, _) => K::Logic(*op, bx(l, sub), bx(r, sub)),
        ExprKind::Binary(op, l, r, ospan) => K::Binary(*op, bx(l, sub), bx(r, sub), *ospan),
        ExprKind::If(c, a, b) => K::If(bx(c, sub), bx(a, sub), bx(b, sub)),
        ExprKind::For(list, body) => K::For(bx(list, sub), loop_def(body).clone(), env_of(sub)),
        ExprKind::Match(subject, arms) => {
            let subject = bx(subject, sub);
            let arms = arms
                .iter()
                .map(|a| {
                    let mark = sub.len();
                    sub.extend(bound_names(&a.pat).into_iter().map(|s| (s, None)));
                    let guard = a.guard.as_ref().map(|g| convert(g, sub));
                    let body = convert(&a.body, sub);
                    sub.truncate(mark);
                    Arm { pat: a.pat.clone(), guard, body }
                })
                .collect();
            K::Match(subject, arms)
        }
        ExprKind::Block(stmts) => K::Block(convert_block(stmts, sub)),
        ExprKind::Try(x) => K::Try(bx(x, sub)),
        ExprKind::Range(a, b) => K::Range(bx(a, sub), bx(b, sub)),
        ExprKind::While(c, body) => K::While(bx(c, sub), bx(body, sub)),
        ExprKind::Return(x) => K::Return(bx(x, sub)),
        ExprKind::Promise(p) => {
            let mark = sub.len();
            if p.kind == PromiseKind::Ensures {
                sub.push((Sym::new("result"), None));
            }
            let cond = bx(p.written(), sub);
            sub.truncate(mark);
            K::Promise(p.kind.word(), cond)
        }
        ExprKind::Break => K::Jump("break"),
        ExprKind::Continue => K::Jump("continue"),
        ExprKind::Change(c) => {
            let hops = c.path.iter().map(|s| match s {
                Step::Field(k, _) => Hop::Field(k.clone()),
                Step::Index(i, _) => Hop::Index(convert(i, sub)),
            });
            K::Change(hops.collect(), c.op.map(|(op, _)| op), bx(&c.value, sub))
        }
    };
    Term::new(k, span)
}

fn name_term(sub: &Sub, s: Sym) -> K {
    match lookup(sub, s) {
        Some(Some(val)) => K::Val(val.clone()),
        Some(None) => K::Local(s),
        None => K::Global(s),
    }
}

/// The names and the body of a `for`, written as a function.
fn loop_def(body: &Expr) -> &Rc<FnDef> {
    match &body.kind {
        ExprKind::Lambda(def) => def,
        _ => unreachable!("the body of a `for` is written as a function"),
    }
}

/// The local functions that `stmts` starts with: they see each other.
fn first_functions(stmts: &[Stmt]) -> Vec<Rc<FnDef>> {
    stmts.iter().map_while(|s| if let Stmt::Fn(d) = s { Some(d.clone()) } else { None }).collect()
}

/// The statements of a block, grouped like the interpreter groups them.
fn convert_block(stmts: &[Stmt], sub: &mut Sub) -> Vec<St> {
    let mark = sub.len();
    let mut out = Vec::with_capacity(stmts.len());
    let mut i = 0;
    while i < stmts.len() {
        match &stmts[i] {
            Stmt::Fn(_) => {
                let mut defs = first_functions(&stmts[i..]);
                i += defs.len();
                defs.retain(|d| d.name.is_some());
                if defs.is_empty() {
                    continue;
                }
                let env = env_of(sub);
                sub.extend(defs.iter().filter_map(|d| d.name).map(|n| (n, None)));
                out.push(St::Fns(defs, env));
                continue;
            }
            Stmt::Let(p, x) => match (&p.kind, &x.kind) {
                (PatKind::Bind(name), ExprKind::Lambda(def)) => {
                    out.push(St::SelfFn(*name, def.clone(), env_of(sub)));
                    sub.push((*name, None));
                }
                _ => {
                    let t = convert(x, sub);
                    sub.extend(bound_names(p).into_iter().map(|s| (s, None)));
                    out.push(St::Let(p.clone(), t));
                }
            },
            Stmt::Expr(x) => out.push(St::Expr(convert(x, sub))),
        }
        i += 1;
    }
    sub.truncate(mark);
    out
}

/// Replaces the local names `b` by their values in `t`.
fn subst(t: &mut Term, b: &[(Sym, Value)]) {
    if b.is_empty() {
        return;
    }
    match &mut t.k {
        K::Val(_) | K::Global(_) | K::Jump(_) => {}
        K::Change(hops, _, x) => {
            for h in hops {
                if let Hop::Index(i) = h {
                    subst(i, b);
                }
            }
            subst(x, b);
        }
        K::Promise(word, x) => {
            // `result` only has a value at the end of the function.
            let own: Vec<(Sym, Value)> = b.iter().filter(|(s, _)| *word != "ensures" || &*s.name() != "result").cloned().collect();
            subst(x, &own);
        }
        K::Local(s) => {
            if let Some((_, val)) = b.iter().rev().find(|(n, _)| n == s) {
                t.k = K::Val(val.clone());
            }
        }
        K::Template(parts) => {
            for p in parts {
                if let Part::Expr(x) = p {
                    subst(x, b);
                }
            }
        }
        K::List(items) => {
            for it in items {
                match it {
                    Elem::One(x) | Elem::Spread(x) => subst(x, b),
                }
            }
        }
        K::Record(items) => {
            for it in items {
                match it {
                    Fld::Field(_, x) | Fld::Spread(x) => subst(x, b),
                }
            }
        }
        K::Lambda(_, env) => extend_env(env, b, &[]),
        K::For(list, _, env) => {
            subst(list, b);
            extend_env(env, b, &[]);
        }
        K::Call(f, args, _) => {
            subst(f, b);
            args.iter_mut().for_each(|a| subst(a, b));
        }
        K::Method(recv, _, func, args, _) => {
            subst(recv, b);
            subst(func, b);
            args.iter_mut().for_each(|a| subst(a, b));
        }
        K::Field(x, _, _, func) => {
            subst(x, b);
            subst(func, b);
        }
        K::Unary(_, x) | K::Truth(x) | K::Try(x) | K::Frame(x, _) | K::Return(x) => subst(x, b),
        K::Index(x, y) | K::Binary(_, x, y, _) | K::Logic(_, x, y) | K::Range(x, y) | K::While(x, y) => {
            subst(x, b);
            subst(y, b);
        }
        K::If(c, x, y) => {
            subst(c, b);
            subst(x, b);
            subst(y, b);
        }
        K::Match(subject, arms) => {
            subst(subject, b);
            for arm in arms {
                let hidden = bound_names(&arm.pat);
                let inner: Vec<(Sym, Value)> = b.iter().filter(|(s, _)| !hidden.contains(s)).cloned().collect();
                if let Some(g) = &mut arm.guard {
                    subst(g, &inner);
                }
                subst(&mut arm.body, &inner);
            }
        }
        K::Block(stmts) => {
            let mut b: Vec<(Sym, Value)> = b.to_vec();
            for st in stmts {
                if b.is_empty() {
                    break;
                }
                match st {
                    St::Let(p, x) => {
                        subst(x, &b);
                        let hidden = bound_names(p);
                        b.retain(|(s, _)| !hidden.contains(s));
                    }
                    St::Expr(x) => subst(x, &b),
                    St::Fns(defs, env) => {
                        let hidden: Vec<Sym> = defs.iter().filter_map(|d| d.name).collect();
                        extend_env(env, &b, &hidden);
                        b.retain(|(s, _)| !hidden.contains(s));
                    }
                    St::SelfFn(name, _, env) => {
                        extend_env(env, &b, &[*name]);
                        b.retain(|(s, _)| s != name);
                    }
                }
            }
        }
    }
}

fn extend_env(env: &mut Env, b: &[(Sym, Value)], hidden: &[Sym]) {
    for (s, val) in b {
        if hidden.contains(s) {
            continue;
        }
        match env.iter_mut().find(|(n, _)| n == s) {
            Some(slot) => slot.1 = val.clone(),
            None => env.push((*s, val.clone())),
        }
    }
}

// ----- the evaluator ------------------------------------------------------

/// What one step did.
enum S {
    /// The term is a value: nothing to do.
    Val,
    Did,
    Err(Box<Diagnostic>),
    /// A `?` found a `None` or an `Err`: the function returns it.
    Ret(Value),
}

/// The result of an evaluation that is not shown (a guard).
enum H {
    Val(Value),
    Ret(Value),
    Err(Box<Diagnostic>),
}

pub struct Stepper<'a> {
    it: &'a mut Interp,
    opts: Options,
    /// The functions made while stepping, with the values of the names they use.
    known: HashMap<usize, Known>,
    /// The files whose functions are shown step by step.
    files: HashSet<u32>,
    /// In the REPL, the functions of the earlier inputs too.
    repl: bool,
    left: u64,
    /// How each function met is shown.
    ways: HashMap<usize, Way>,
    /// The code being evaluated is not shown (a guard).
    quiet: bool,
    /// The lines shown for this expression, and whether there were too many:
    /// the rest is not shown.
    shown: usize,
    hid: bool,
    /// It was said that the rest is not shown.
    told: bool,
    /// How deep the lines are written: 1 for the steps of the expression.
    level: usize,
    /// How many loops are being followed.
    loops: usize,
    /// The last expression shown, and how deep.
    last: Vec<String>,
    last_level: usize,
}

/// How the calls of a function are shown.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// Its body takes the place of the call.
    Terms,
    /// It loops, changes names or uses `return`: line by line.
    Lines,
    /// One of its guards or of its default values does: in one step.
    Whole,
}

fn way(def: &FnDef) -> Way {
    let acts = |e: &Expr, c: &Clause| acts(e, &mut c.params.iter().flat_map(bound_names).collect(), &|_| false);
    // (The result of a function with an `ensures` is checked by the machine.)
    let checked = |c: &Clause| crate::ast::promises(&c.body).any(|p| p.kind == PromiseKind::Ensures);
    if def.clauses.iter().any(|c| checked(c) || c.defaults.iter().chain(&c.guard).any(|g| acts(g, c))) {
        Way::Whole
    } else if def.clauses.iter().any(|c| acts(&c.body, c)) {
        Way::Lines
    } else {
        Way::Terms
    }
}

/// Does this code loop, use `return`, or give a new value to a name: one of
/// `names`, the local names it sees, or a value of the program (`value`)?
/// What the functions written in it do is not looked at.
fn acts(e: &Expr, names: &mut Vec<Sym>, value: &dyn Fn(Sym) -> bool) -> bool {
    let mark = names.len();
    let found = match &e.kind {
        ExprKind::For(..) | ExprKind::While(..) | ExprKind::Return(_) => true,
        ExprKind::Break | ExprKind::Continue | ExprKind::Change(_) | ExprKind::Promise(_) => true,
        ExprKind::Lambda(_) => false,
        ExprKind::Block(stmts) => stmts.iter().any(|s| match s {
            Stmt::Let(p, x) => {
                let given = bound_names(p);
                let found = acts(x, names, value) || given.iter().any(|s| names.contains(s) || value(*s));
                names.extend(given);
                found
            }
            Stmt::Expr(x) => acts(x, names, value),
            Stmt::Fn(def) => {
                names.extend(def.name);
                false
            }
        }),
        ExprKind::Match(subject, arms) => {
            acts(subject, names, value)
                || arms.iter().any(|a| {
                    names.extend(bound_names(&a.pat));
                    let found = a.guard.as_ref().is_some_and(|g| acts(g, names, value)) || acts(&a.body, names, value);
                    names.truncate(mark);
                    found
                })
        }
        _ => {
            let mut found = false;
            crate::check::each_inner(e, &mut |x| found = found || acts(x, names, value));
            found
        }
    };
    names.truncate(mark);
    found
}

/// The names of the program written in `e`.
fn names_in(e: &Expr, out: &mut Vec<Sym>) {
    if let ExprKind::Var(s) = &e.kind {
        out.push(*s);
    }
    crate::check::each_inner(e, &mut |x| names_in(x, out));
}

/// The names that code followed line by line sees.
struct Scope {
    /// The local names and their values, innermost last.
    names: Env,
    /// The first ones, which a function took from around it: it never
    /// changes them.
    kept: usize,
    /// The code of a function or of a test, not of the top level.
    function: bool,
    /// The function, and where it was called.
    call: Option<(Rc<FnDef>, Span)>,
}

impl Scope {
    fn sub(&self) -> Sub {
        self.names.iter().map(|(s, v)| (*s, Some(v.clone()))).collect()
    }
}

/// What code followed line by line gave.
enum Flow {
    Val(Value),
    /// A `return` or a `?`: the function gives this value.
    Ret(Value),
    /// A `break` or a `continue`: the loop around ends, or goes on.
    Break,
    Continue,
}

/// The value of `Flow::Val`; a `return` leaves the code around.
macro_rules! val {
    ($e:expr) => {
        match $e? {
            Flow::Val(v) => v,
            ret => return Ok(ret),
        }
    };
}

/// What is shown of an expression followed line by line, besides its steps.
#[derive(Clone, Copy)]
enum Say<'h> {
    Nothing,
    /// Its value too, all of it after this: `total = `.
    Value(&'h str),
    /// The same, but nothing when its value needs no step: `if `.
    Steps(&'h str),
}

/// A function made while stepping.
struct Known {
    /// Kept, so that its address is not given to another one.
    _function: Rc<Closure>,
    /// The values of the names it uses, and the functions of its group.
    env: Env,
    /// `step` for `step = fn(...) = ...`.
    name: Option<Sym>,
}

macro_rules! sub {
    ($self:ident, $x:expr, $d:expr) => {
        match $self.step($x, $d) {
            S::Val => {}
            other => return other,
        }
    };
}

macro_rules! fail {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(d) => return S::Err(d),
        }
    };
}

impl<'a> Stepper<'a> {
    pub fn new(it: &'a mut Interp, opts: Options) -> Stepper<'a> {
        Stepper {
            it,
            left: opts.limit,
            opts,
            known: HashMap::new(),
            files: HashSet::new(),
            repl: false,
            ways: HashMap::new(),
            quiet: false,
            shown: 0,
            hid: false,
            told: false,
            level: 1,
            loops: 0,
            last: Vec::new(),
            last_level: 0,
        }
    }

    /// The functions of this file are shown step by step.
    pub fn add_file(&mut self, file: u32) {
        self.files.insert(file);
    }

    /// The values of the names a function sees, if its calls are shown step by step.
    fn env_for(&self, clo: &Rc<Closure>) -> Option<Env> {
        if let Some(k) = self.known.get(&(Rc::as_ptr(clo) as usize)) {
            return Some(k.env.clone());
        }
        let file = clo.def.span.file;
        let own = self.files.contains(&file) || (self.repl && crate::source::get(file).is_some_and(|f| f.name == "<repl>"));
        (own && clo.captured.is_empty() && clo.siblings.is_none()).then(Vec::new)
    }

    fn lookup(&self, s: Sym, span: Span) -> Fallible<Value> {
        let stored = self.it.stored(s);
        match self.it.globals.get(&stored) {
            Some(val) => Ok(val.clone()),
            None => Err(self.it.unknown_name(stored, &compile::Scope::default(), span)),
        }
    }

    /// Makes the functions of a block (or an anonymous function) with the
    /// interpreter itself, so that built-in functions can call them: the
    /// code `fn(names...) = do <definitions>; [functions] end`, called with
    /// the values of the names they use.
    fn make_functions(&mut self, defs: &[(Sym, Rc<FnDef>)], lambda: bool, env: &Env, span: Span) -> Fallible<Vec<Value>> {
        let e = |kind: ExprKind| Expr::new(kind, span);
        let body = if lambda {
            e(ExprKind::Lambda(defs[0].1.clone()))
        } else {
            let mut stmts: Vec<Stmt> = Vec::new();
            for (name, def) in defs {
                if def.name.is_some() {
                    stmts.push(Stmt::Fn(def.clone()));
                } else {
                    stmts.push(Stmt::Let(Pattern::new(PatKind::Bind(*name), span), e(ExprKind::Lambda(def.clone()))));
                }
            }
            stmts.push(Stmt::Expr(e(ExprKind::List(defs.iter().map(|(n, _)| ListItem::One(e(ExprKind::Var(*n)))).collect()))));
            e(ExprKind::Block(stmts))
        };
        let params = env.iter().map(|(s, _)| Pattern::new(PatKind::Bind(*s), span)).collect();
        let clause = Rc::new(Clause { params, defaults: Vec::new(), guard: None, body, span, ret: None });
        let maker = FnDef { name: None, clauses: vec![clause], arity: env.len(), doc: None, span, is_async: false };
        let code = compile::function(&maker, &self.it.names);
        let maker = Closure { def: Rc::new(maker), code: Rc::new(code), captured: Vec::new(), siblings: None };
        let made = self.it.call(Value::Func(Rc::new(maker)), env.iter().map(|(_, v)| v.clone()).collect(), span)?;
        let made = match made {
            Value::List(l) => l.iter().cloned().collect(),
            single => vec![single],
        };
        // Each one sees the values of the names it uses, and the functions of its group.
        let mut inner = env.clone();
        if !lambda {
            let named: Env = defs.iter().map(|(n, _)| *n).zip(made.iter().cloned()).collect();
            extend_env(&mut inner, &named, &[]);
        }
        for (f, (name, _)) in made.iter().zip(defs) {
            if let Value::Func(c) = f {
                let name = (!lambda).then_some(*name);
                self.known.insert(Rc::as_ptr(c) as usize, Known { _function: c.clone(), env: inner.clone(), name });
            }
        }
        Ok(made)
    }

    fn lambda(&mut self, def: &Rc<FnDef>, env: &Env, span: Span) -> Fallible<Value> {
        let name = Sym::new("fn");
        Ok(self.make_functions(&[(name, def.clone())], true, env, span)?.remove(0))
    }

    /// One step of the evaluation of `t`, in the order of the interpreter.
    fn step(&mut self, t: &mut Term, depth: u32) -> S {
        if depth > MAX_DEPTH {
            return S::Err(too_deep(t.span));
        }
        let d = depth + 1;
        let span = t.span;
        match &mut t.k {
            K::Val(_) => {
                t.span = t.outer;
                S::Val
            }
            K::Local(s) | K::Global(s) => {
                let s = *s;
                t.k = K::Val(fail!(self.lookup(s, span)));
                S::Did
            }
            K::Template(parts) => {
                for p in parts.iter_mut() {
                    if let Part::Expr(x) = p {
                        sub!(self, x, d);
                    }
                }
                t.k = K::Val(fail!(template(parts, span)));
                S::Did
            }
            K::List(items) => {
                for it in items.iter_mut() {
                    match it {
                        Elem::One(x) => sub!(self, x, d),
                        Elem::Spread(x) => {
                            sub!(self, x, d);
                            if !matches!(v(x), Value::List(_)) {
                                return S::Err(interp::spread_error(v(x), x.span, true));
                            }
                        }
                    }
                }
                t.k = K::Val(fail!(list(items, span)));
                S::Did
            }
            K::Record(items) => {
                for it in items.iter_mut() {
                    match it {
                        Fld::Field(_, x) => sub!(self, x, d),
                        Fld::Spread(x) => {
                            sub!(self, x, d);
                            if !matches!(v(x), Value::Record(_)) {
                                return S::Err(interp::spread_error(v(x), x.span, false));
                            }
                        }
                    }
                }
                t.k = K::Val(record(items));
                S::Did
            }
            K::Lambda(def, env) => {
                let (def, env) = (def.clone(), std::mem::take(env));
                t.k = K::Val(fail!(self.lambda(&def, &env, span)));
                S::Did
            }
            K::Call(f, args, look) => {
                sub!(self, f, d);
                for a in args.iter_mut() {
                    sub!(self, a, d);
                }
                let fv = v(f).clone();
                let av: Vec<Value> = args.iter().map(|a| v(a).clone()).collect();
                let look = look.clone();
                replace(t, fail!(self.call(fv, av, look, span, d)));
                S::Did
            }
            K::Method(recv, name, func, args, nspan) => {
                sub!(self, recv, d);
                let (name, nspan) = (*name, *nspan);
                let rv = v(recv).clone();
                let field = match &rv {
                    Value::Record(r) => r.get(&name.name()).cloned(),
                    _ => None,
                };
                let mut args = std::mem::take(args);
                let (f, look) = match field {
                    Some(f) => (f, Look::Field(rv, name)),
                    None => {
                        let f = match &func.k {
                            K::Val(f) => f.clone(),
                            _ => fail!(self.method_function(name, nspan)),
                        };
                        args.insert(0, Term::val(rv, recv.span));
                        (f, Look::Method(name))
                    }
                };
                t.k = K::Call(Box::new(Term::val(f, nspan)), args, look);
                S::Did
            }
            K::Field(x, name, nspan, func) => {
                sub!(self, x, d);
                if let Some(val) = interp::field_of(v(x), name) {
                    t.k = K::Val(val);
                    return S::Did;
                }
                // `xs.sum`: no field, so the function `sum` called with the value, if there is one.
                let f = match &func.k {
                    K::Val(f) => Some(f.clone()),
                    K::Global(s) => self.lookup(*s, *nspan).ok(),
                    _ => None,
                };
                match f {
                    Some(f) if f.is_callable() => {
                        let x = std::mem::replace(&mut **x, Term::val(Value::Unit, span));
                        t.k = K::Call(Box::new(Term::val(f, *nspan)), vec![x], Look::Plain);
                    }
                    _ => t.k = K::Val(fail!(self.it.field(v(x), name, *nspan))),
                }
                S::Did
            }
            K::Index(x, i) => {
                sub!(self, x, d);
                sub!(self, i, d);
                t.k = K::Val(fail!(interp::index(v(x), v(i), span, i.span)));
                S::Did
            }
            K::Unary(op, x) => {
                sub!(self, x, d);
                t.k = K::Val(fail!(interp::unary(*op, v(x), span, x.span)));
                S::Did
            }
            K::Binary(op, l, r, ospan) => {
                sub!(self, l, d);
                sub!(self, r, d);
                t.k = K::Val(fail!(interp::binop(*op, v(l), v(r), *ospan)));
                S::Did
            }
            K::Logic(op, l, r) => {
                sub!(self, l, d);
                let left = fail!(interp::truth(v(l), l.span));
                if (*op == BinOp::And) != left {
                    t.k = K::Val(Value::Bool(left));
                } else {
                    t.k = K::Truth(Box::new(take(r)));
                }
                S::Did
            }
            K::Truth(r) => {
                sub!(self, r, d);
                t.k = K::Val(Value::Bool(fail!(interp::truth(v(r), r.span))));
                S::Did
            }
            K::If(c, a, b) => {
                sub!(self, c, d);
                let chosen = if fail!(interp::truth(v(c), c.span)) { take(a) } else { take(b) };
                replace(t, chosen);
                S::Did
            }
            K::Match(subject, arms) => {
                sub!(self, subject, d);
                let val = v(subject).clone();
                let subject_span = subject.span;
                let mut arms = std::mem::take(arms);
                for mut arm in arms.drain(..) {
                    let mut binds = Vec::new();
                    if !interp::match_pattern(&arm.pat, &val, &self.it.names, &mut binds) {
                        continue;
                    }
                    if let Some(mut g) = arm.guard.take() {
                        subst(&mut g, &binds);
                        let gspan = g.span;
                        match self.hidden(g, d) {
                            H::Val(gv) => {
                                if !fail!(interp::truth(&gv, gspan)) {
                                    continue;
                                }
                            }
                            H::Ret(r) => return S::Ret(r),
                            H::Err(e) => return S::Err(e),
                        }
                    }
                    subst(&mut arm.body, &binds);
                    replace(t, arm.body);
                    return S::Did;
                }
                S::Err(interp::no_case(&val, subject_span))
            }
            K::Block(stmts) => {
                if stmts.is_empty() {
                    t.k = K::Val(Value::Unit);
                    return S::Did;
                }
                if stmts.len() == 1 {
                    if let St::Expr(x) = &mut stmts[0] {
                        let new = take(x);
                        replace(t, new);
                        return S::Did;
                    }
                }
                let binds = match &mut stmts[0] {
                    St::Let(p, x) => {
                        sub!(self, x, d);
                        let mut binds = Vec::new();
                        if !interp::match_pattern(p, v(x), &self.it.names, &mut binds) {
                            return S::Err(interp::pattern_mismatch(p.span, v(x)));
                        }
                        binds
                    }
                    St::Expr(x) => {
                        sub!(self, x, d);
                        Vec::new()
                    }
                    St::Fns(defs, env) => {
                        let defs: Vec<(Sym, Rc<FnDef>)> = defs.iter().filter_map(|d| Some((d.name?, d.clone()))).collect();
                        let env = std::mem::take(env);
                        let made = fail!(self.make_functions(&defs, false, &env, span));
                        defs.iter().map(|(n, _)| *n).zip(made).collect()
                    }
                    St::SelfFn(name, def, env) => {
                        let (name, def, env) = (*name, def.clone(), std::mem::take(env));
                        let made = fail!(self.make_functions(&[(name, def)], false, &env, span));
                        vec![(name, made[0].clone())]
                    }
                };
                stmts.remove(0);
                let mut rest = Term::new(K::Block(std::mem::take(stmts)), span);
                subst(&mut rest, &binds);
                // `do <expression> end` is that expression.
                if let K::Block(stmts) = &mut rest.k {
                    if let [St::Expr(x)] = stmts.as_mut_slice() {
                        rest = take(x);
                    }
                }
                replace(t, rest);
                S::Did
            }
            // Never reached: the code they are in is followed line by line.
            K::For(..) | K::While(..) | K::Return(_) | K::Jump(_) | K::Change(..) | K::Promise(..) => S::Err(not_stepped(span)),
            K::Try(x) => {
                sub!(self, x, d);
                let val = v(x).clone();
                match self.it.wrap(&val) {
                    Wrap::Some | Wrap::Ok => {
                        t.k = K::Val(Interp::payload(&val));
                        S::Did
                    }
                    Wrap::None | Wrap::Err => S::Ret(val),
                    Wrap::Other => S::Err(interp::try_error(&val, span)),
                }
            }
            K::Range(a, b) => {
                sub!(self, a, d);
                sub!(self, b, d);
                t.k = K::Val(fail!(interp::range(v(a), v(b), span)));
                S::Did
            }
            K::Frame(body, info) => {
                // A call in the last position of a function replaces it (a tail call).
                if matches!(body.k, K::Frame(..)) {
                    let new = take(body);
                    replace(t, new);
                    return S::Did;
                }
                match self.step(body, d) {
                    S::Val => {
                        let new = take(body);
                        replace(t, new);
                        S::Did
                    }
                    S::Did => S::Did,
                    S::Ret(r) => {
                        t.k = K::Val(r);
                        S::Did
                    }
                    S::Err(mut e) => {
                        if let Some((def, call)) = info {
                            interp::add_frame(&mut e, def, *call);
                        }
                        S::Err(e)
                    }
                }
            }
        }
    }

    /// The function `name` of `value.name(...)`, when the value has no such field.
    fn method_function(&self, name: Sym, nspan: Span) -> Fallible<Value> {
        self.lookup(name, nspan).map_err(|mut d| {
            crate::hints::no_method(&mut d, name);
            d
        })
    }

    /// A call: the body of the function, with its arguments in place and
    /// simplified, or the result of a built-in function.
    fn call(&mut self, f: Value, args: Vec<Value>, look: Look, span: Span, depth: u32) -> Fallible<Term> {
        let Value::Func(clo) = &f else { return Ok(Term::val(self.it.call(f, args, span)?, span)) };
        let way = *self.ways.entry(Rc::as_ptr(&clo.def) as usize).or_insert_with(|| way(&clo.def));
        let whole = match way {
            Way::Terms => false,
            Way::Lines => self.hid || self.quiet || self.level > MAX_LEVEL,
            Way::Whole => true,
        };
        let env = if whole { None } else { self.env_for(clo) };
        let Some(env) = env else { return Ok(Term::val(self.it.call(f, args, span)?, span)) };
        let def = clo.def.clone();
        if args.len() < def.min_arity() || args.len() > def.arity {
            return Err(interp::fn_arity_error(&def, args.len(), span));
        }
        'clauses: for clause in &def.clauses {
            let mut binds = Vec::new();
            for (p, a) in clause.params.iter().zip(&args) {
                if !interp::match_pattern(p, a, &self.it.names, &mut binds) {
                    continue 'clauses;
                }
            }
            let mut sub: Sub = env.iter().map(|(s, v)| (*s, Some(v.clone()))).collect();
            sub.extend(binds.into_iter().map(|(s, v)| (s, Some(v))));
            for (i, param) in clause.params.iter().enumerate().skip(args.len()) {
                let value = def.default_of(i).expect("a default value");
                match self.hidden(convert(value, &mut sub), depth) {
                    H::Val(v) => sub.extend(bound_names(param).into_iter().map(|s| (s, Some(v.clone())))),
                    // A `?` there ends the call.
                    H::Ret(r) => return Ok(Term::val(r, span)),
                    H::Err(mut e) => {
                        interp::add_frame(&mut e, &def, span);
                        return Err(e);
                    }
                }
            }
            if let Some(g) = &clause.guard {
                match self.hidden(convert(g, &mut sub), depth) {
                    H::Val(gv) => {
                        if !interp::truth(&gv, g.span)? {
                            continue;
                        }
                    }
                    // A `?` in a guard ends the call.
                    H::Ret(r) => return Ok(Term::val(r, span)),
                    H::Err(e) => return Err(e),
                }
            }
            if way == Way::Lines {
                let names = sub.into_iter().filter_map(|(s, v)| Some((s, v?))).collect();
                let mut sc = Scope { names, kept: env.len(), function: true, call: Some((def.clone(), span)) };
                let args = args.iter().map(|a| Term::val(a.clone(), span)).collect();
                let call = Term::new(K::Call(Box::new(Term::val(f.clone(), span)), args, look), span);
                let result = self.follow_call(&call, &clause.body, &mut sc, depth + 8).map_err(|mut e| {
                    // (A broken `requires` is about the call: the body did not start.)
                    if e.code != "E029" || e.span != Some(span) {
                        interp::add_frame(&mut e, &def, span);
                    }
                    e
                })?;
                return Ok(Term::val(result, span));
            }
            let body = convert(&clause.body, &mut sub);
            let mut frame = Term::new(K::Frame(Box::new(body), Some((def.clone(), span))), span);
            self.pure(&mut frame, depth);
            return Ok(frame);
        }
        Err(interp::no_clause(&def, &args, span))
    }

    /// Evaluates a term without showing its steps.
    fn hidden(&mut self, mut t: Term, depth: u32) -> H {
        let quiet = std::mem::replace(&mut self.quiet, true);
        let result = loop {
            match self.step(&mut t, depth) {
                S::Val => break H::Val(v(&t).clone()),
                S::Did => {
                    if let Err(e) = self.count(t.span, false) {
                        break H::Err(e);
                    }
                }
                S::Ret(r) => break H::Ret(r),
                S::Err(e) => break H::Err(e),
            }
        };
        self.quiet = quiet;
        result
    }

    fn count(&mut self, span: Span, in_loop: bool) -> Fallible<()> {
        if self.left == 0 {
            return Err(too_many_steps(self.opts.limit, span, in_loop));
        }
        self.left -= 1;
        Ok(())
    }

    /// Simplifies `t` as far as possible without calling a function and
    /// without an error: the operations on known values, the cases chosen by
    /// known values. Returns whether `t` is now a value.
    fn pure(&mut self, t: &mut Term, depth: u32) -> bool {
        if depth > MAX_DEPTH {
            return false;
        }
        let d = depth + 1;
        let span = t.span;
        loop {
            let done = match &mut t.k {
                K::Val(_) => {
                    t.span = t.outer;
                    return true;
                }
                K::Local(_) => return false,
                K::Global(s) => match self.lookup(*s, span) {
                    Ok(val) => K::Val(val),
                    Err(_) => return false,
                },
                K::Template(parts) => {
                    let mut all = true;
                    for p in parts.iter_mut() {
                        if let Part::Expr(x) = p {
                            all &= self.pure(x, d);
                        }
                    }
                    match all.then(|| template(parts, span)) {
                        Some(Ok(val)) => K::Val(val),
                        _ => return false,
                    }
                }
                K::List(items) => {
                    let mut all = true;
                    for it in items.iter_mut() {
                        match it {
                            Elem::One(x) => all &= self.pure(x, d),
                            Elem::Spread(x) => all &= self.pure(x, d) && matches!(x.value(), Some(Value::List(_))),
                        }
                    }
                    match all.then(|| list(items, span)) {
                        Some(Ok(val)) => K::Val(val),
                        _ => return false,
                    }
                }
                K::Record(items) => {
                    let mut all = true;
                    for it in items.iter_mut() {
                        match it {
                            Fld::Field(_, x) => all &= self.pure(x, d),
                            Fld::Spread(x) => all &= self.pure(x, d) && matches!(x.value(), Some(Value::Record(_))),
                        }
                    }
                    if !all {
                        return false;
                    }
                    K::Val(record(items))
                }
                K::Lambda(def, env) => match self.lambda(&def.clone(), &env.clone(), span) {
                    Ok(val) => K::Val(val),
                    Err(_) => return false,
                },
                K::Call(f, args, _) => {
                    let mut all = self.pure(f, d);
                    for a in args.iter_mut() {
                        all &= self.pure(a, d);
                    }
                    // Only a value of a type is made without a call.
                    match f.value() {
                        Some(Value::Ctor(c)) if all && c.quick == args.len() => {
                            let fields = args.iter().map(|a| v(a).clone()).collect();
                            K::Val(Value::Variant(Rc::new(Variant { ctor: c.clone(), fields })))
                        }
                        _ => return false,
                    }
                }
                K::Method(recv, ..) => {
                    if !self.pure(recv, d) {
                        if let K::Method(_, _, _, args, _) = &mut t.k {
                            for a in args.iter_mut() {
                                self.pure(a, d);
                            }
                        }
                        return false;
                    }
                    match self.step(t, d) {
                        S::Did => continue,
                        _ => return false,
                    }
                }
                K::Field(x, name, nspan, _) => {
                    if !self.pure(x, d) {
                        return false;
                    }
                    match self.it.field(v(x), name, *nspan) {
                        Ok(val) => K::Val(val),
                        Err(_) => return false,
                    }
                }
                K::Index(x, i) => {
                    let a = self.pure(x, d);
                    if !(self.pure(i, d) && a) {
                        return false;
                    }
                    match interp::index(v(x), v(i), span, i.span) {
                        Ok(val) => K::Val(val),
                        Err(_) => return false,
                    }
                }
                K::Unary(op, x) => {
                    if !self.pure(x, d) {
                        return false;
                    }
                    match interp::unary(*op, v(x), span, x.span) {
                        Ok(val) => K::Val(val),
                        Err(_) => return false,
                    }
                }
                K::Binary(op, l, r, ospan) => {
                    let a = self.pure(l, d);
                    if !(self.pure(r, d) && a) {
                        return false;
                    }
                    match interp::binop(*op, v(l), v(r), *ospan) {
                        Ok(val) => K::Val(val),
                        Err(_) => return false,
                    }
                }
                K::Range(a, b) => {
                    let x = self.pure(a, d);
                    if !(self.pure(b, d) && x) {
                        return false;
                    }
                    match interp::range(v(a), v(b), span) {
                        Ok(val) => K::Val(val),
                        Err(_) => return false,
                    }
                }
                K::Logic(op, l, r) => {
                    if !self.pure(l, d) {
                        return false;
                    }
                    match v(l) {
                        Value::Bool(left) if (*op == BinOp::And) != *left => K::Val(Value::Bool(*left)),
                        Value::Bool(_) => {
                            t.k = K::Truth(Box::new(take(r)));
                            continue;
                        }
                        _ => return false,
                    }
                }
                K::Truth(r) => {
                    if !self.pure(r, d) {
                        return false;
                    }
                    match v(r) {
                        Value::Bool(b) => K::Val(Value::Bool(*b)),
                        _ => return false,
                    }
                }
                K::If(c, a, b) => {
                    if !self.pure(c, d) {
                        return false;
                    }
                    match v(c) {
                        Value::Bool(true) => {
                            let new = take(a);
                            replace(t, new);
                            continue;
                        }
                        Value::Bool(false) => {
                            let new = take(b);
                            replace(t, new);
                            continue;
                        }
                        _ => return false,
                    }
                }
                K::Match(subject, arms) => {
                    if !self.pure(subject, d) {
                        return false;
                    }
                    let val = v(subject).clone();
                    let mut chosen = None;
                    for (i, arm) in arms.iter().enumerate() {
                        let mut binds = Vec::new();
                        if !interp::match_pattern(&arm.pat, &val, &self.it.names, &mut binds) {
                            continue;
                        }
                        if let Some(g) = &arm.guard {
                            let mut g = clone_term(g);
                            subst(&mut g, &binds);
                            if !self.pure(&mut g, d) {
                                return false;
                            }
                            match v(&g) {
                                Value::Bool(true) => {}
                                Value::Bool(false) => continue,
                                _ => return false,
                            }
                        }
                        chosen = Some((i, binds));
                        break;
                    }
                    let Some((i, binds)) = chosen else { return false };
                    let mut body = take(&mut arms[i].body);
                    subst(&mut body, &binds);
                    replace(t, body);
                    continue;
                }
                K::Block(stmts) => {
                    let alone = stmts.len() == 1;
                    match stmts.first_mut() {
                        None => K::Val(Value::Unit),
                        Some(St::Expr(x)) if alone => {
                            let new = take(x);
                            replace(t, new);
                            continue;
                        }
                        Some(St::Let(p, x)) => {
                            if !self.pure(x, d) {
                                return false;
                            }
                            let mut binds = Vec::new();
                            if !interp::match_pattern(p, v(x), &self.it.names, &mut binds) {
                                return false;
                            }
                            stmts.remove(0);
                            let mut rest = Term::new(K::Block(std::mem::take(stmts)), span);
                            subst(&mut rest, &binds);
                            replace(t, rest);
                            continue;
                        }
                        Some(St::Expr(x)) => {
                            if !self.pure(x, d) {
                                return false;
                            }
                            stmts.remove(0);
                            continue;
                        }
                        Some(St::Fns(..) | St::SelfFn(..)) => match self.step(t, d) {
                            S::Did => continue,
                            _ => return false,
                        },
                    }
                }
                K::For(..) | K::While(..) | K::Return(_) | K::Jump(_) | K::Change(..) | K::Promise(..) => return false,
                K::Try(x) => {
                    if !self.pure(x, d) {
                        return false;
                    }
                    let val = v(x);
                    match self.it.wrap(val) {
                        Wrap::Some | Wrap::Ok => K::Val(Interp::payload(val)),
                        _ => return false,
                    }
                }
                K::Frame(body, _) => {
                    if matches!(body.k, K::Frame(..)) {
                        let new = take(body);
                        replace(t, new);
                        continue;
                    }
                    if !self.pure(body, d) {
                        return false;
                    }
                    let new = take(body);
                    replace(t, new);
                    return true;
                }
            };
            t.k = done;
            return true;
        }
    }

    /// Evaluates an expression of the top level (or the body of a test, with
    /// `in_function`), showing its steps. `pat`: the names it gives a value to.
    pub fn eval(&mut self, e: &Expr, pat: Option<&Pattern>, in_function: bool) -> Fallible<Value> {
        (self.shown, self.hid, self.told, self.level, self.loops) = (0, false, false, 1, 0);
        let mut t = convert(e, &mut Vec::new());
        if self.opts.show {
            self.last = self.render(&t);
            self.last_level = 0;
            let first = St::Let(pat.cloned().unwrap_or(Pattern::new(PatKind::Wildcard, e.span)), t);
            let lines = if pat.is_some() { self.written(|p| p.statement(&first)) } else { self.last.clone() };
            lines.iter().for_each(|line| self.out(line));
            let St::Let(_, term) = first else { unreachable!() };
            t = term;
        }
        let mut sc = Scope { names: Vec::new(), kept: 0, function: in_function, call: None };
        let acts = self.acts(e, &sc);
        let flow = if acts { self.follow(e, &mut sc, Say::Nothing, 0) } else { self.reduce(&mut t, "", true, 0) };
        if self.hid && !self.told {
            self.tell(0);
        }
        let result = match flow? {
            Flow::Val(r) => r,
            Flow::Ret(r) if in_function => r,
            Flow::Ret(_) => return Err(interp::question_outside(e.span)),
            Flow::Break | Flow::Continue => unreachable!("in a loop"),
        };
        // (`xs[0] = 9` has shown the new value of `xs`.)
        if self.opts.show && (acts || self.hid) && !matches!(e.kind, ExprKind::Change(_)) {
            let lines = self.render(&Term::val(result.clone(), e.span));
            self.write("→ ", "", &lines);
        }
        Ok(result)
    }

    /// Evaluates `t`, showing each step after `head`; its value too, with `value`.
    fn reduce(&mut self, t: &mut Term, head: &str, value: bool, depth: u32) -> Fallible<Flow> {
        loop {
            match self.step(t, depth) {
                S::Val => return Ok(Flow::Val(v(t).clone())),
                S::Did => {
                    self.count(t.span, false)?;
                    if value || t.value().is_none() {
                        self.show(head, t);
                    }
                }
                S::Ret(r) => return Ok(Flow::Ret(r)),
                S::Err(d) => return Err(d),
            }
        }
    }

    // ----- line by line -----

    fn acts(&self, e: &Expr, sc: &Scope) -> bool {
        let value = |s: Sym| !sc.function && self.it.values.contains_key(&self.it.stored(s));
        acts(e, &mut sc.names[sc.kept..].iter().map(|(s, _)| *s).collect(), &value)
    }

    /// Follows code that loops, changes names or uses `return`, line by line:
    /// what it computes is not one expression that becomes simpler. The
    /// expressions of its lines are shown with the values of the moment.
    fn follow(&mut self, e: &Expr, sc: &mut Scope, say: Say, depth: u32) -> Fallible<Flow> {
        if self.hid {
            return self.unseen(e, sc);
        }
        self.last.clear();
        let by_line = |st: &Self, sc: &Scope, x: &Expr| matches!(x.kind, ExprKind::Block(_)) || st.acts(x, sc);
        match &e.kind {
            ExprKind::Block(stmts) => {
                let mark = sc.names.len();
                let flow = self.lines(stmts, sc, say, depth);
                sc.names.truncate(mark);
                flow
            }
            ExprKind::If(c, a, b) if by_line(self, sc, a) || by_line(self, sc, b) => {
                let test = val!(self.follow(c, sc, Say::Steps("if "), depth));
                self.follow(if interp::truth(&test, c.span)? { a } else { b }, sc, say, depth)
            }
            ExprKind::Match(subject, arms) if arms.iter().any(|a| by_line(self, sc, &a.body)) => {
                let value = val!(self.follow(subject, sc, Say::Steps("match "), depth));
                let mark = sc.names.len();
                for arm in arms {
                    let mut binds = Vec::new();
                    if !interp::match_pattern(&arm.pat, &value, &self.it.names, &mut binds) {
                        continue;
                    }
                    sc.names.extend(binds);
                    let chosen = match &arm.guard {
                        Some(g) => interp::truth(&val!(self.unseen(g, sc)), g.span)?,
                        None => true,
                    };
                    let flow = if chosen { Some(self.follow(&arm.body, sc, say, depth)) } else { None };
                    sc.names.truncate(mark);
                    if let Some(flow) = flow {
                        return flow;
                    }
                }
                Err(interp::no_case(&value, subject.span))
            }
            ExprKind::For(list, body) => self.for_loop(list, loop_def(body), sc, depth),
            ExprKind::While(c, body) => self.while_loop(c, body, sc, depth),
            ExprKind::Return(x) => Ok(Flow::Ret(val!(self.follow(x, sc, Say::Value("return "), depth)))),
            ExprKind::Promise(p) => {
                self.promise(p, sc)?;
                Ok(Flow::Val(Value::Unit))
            }
            ExprKind::Break => {
                self.say("break");
                Ok(Flow::Break)
            }
            ExprKind::Continue => {
                self.say("continue");
                Ok(Flow::Continue)
            }
            ExprKind::Change(c) => self.change(c, sc, depth),
            // Such code inside an expression runs in one step.
            _ if self.acts(e, sc) => {
                let value = val!(self.unseen(e, sc));
                if let Say::Value(head) | Say::Steps(head) = say {
                    self.show(head, &Term::val(value.clone(), e.span));
                }
                Ok(Flow::Val(value))
            }
            _ => {
                let mut t = convert(e, &mut sc.sub());
                let known = self.pure(&mut t, depth);
                let (head, value) = match say {
                    Say::Nothing => ("", false),
                    Say::Value(head) => (head, true),
                    Say::Steps(head) => (head, !known),
                };
                if value || !known {
                    self.show(head, &t);
                }
                self.reduce(&mut t, head, value, depth)
            }
        }
    }

    fn lines(&mut self, stmts: &[Stmt], sc: &mut Scope, say: Say, depth: u32) -> Fallible<Flow> {
        let mut value = Value::Unit;
        let mut i = 0;
        while i < stmts.len() {
            value = Value::Unit;
            match &stmts[i] {
                Stmt::Fn(def) => {
                    let defs = first_functions(&stmts[i..]);
                    i += defs.len();
                    let defs: Vec<_> = defs.into_iter().filter_map(|d| Some((d.name?, d))).collect();
                    let made = self.make_functions(&defs, false, &env_of(&sc.sub()), def.span)?;
                    sc.names.extend(defs.iter().map(|(n, _)| *n).zip(made));
                    continue;
                }
                Stmt::Let(p, x) => match (&p.kind, &x.kind) {
                    // A new `f = fn(...) = ...` can call itself.
                    (PatKind::Bind(s), ExprKind::Lambda(def)) if !self.has_value(*s, sc) => {
                        let made = self.make_functions(&[(*s, def.clone())], false, &env_of(&sc.sub()), x.span)?;
                        sc.names.extend(made.into_iter().map(|f| (*s, f)));
                    }
                    _ => {
                        let head = format!("{} = ", pattern_text(p));
                        let given = val!(self.follow(x, sc, Say::Value(&head), depth));
                        let mut binds = Vec::new();
                        if !interp::match_pattern(p, &given, &self.it.names, &mut binds) {
                            return Err(interp::pattern_mismatch(p.span, &given));
                        }
                        binds.into_iter().for_each(|(s, v)| self.give(s, v, sc));
                    }
                },
                Stmt::Expr(x) => {
                    let say = if i + 1 == stmts.len() { say } else { Say::Nothing };
                    value = val!(self.follow(x, sc, say, depth));
                }
            }
            i += 1;
        }
        Ok(Flow::Val(value))
    }

    /// `requires n > 0`: the condition, with the values of the moment.
    fn promise(&mut self, p: &Promise, sc: &mut Scope) -> Fallible<()> {
        let cond = p.written();
        let written = if self.opts.show && !self.hid { self.with_values(cond, sc) } else { String::new() };
        let kept = match self.unseen(cond, sc)? {
            Flow::Val(v) => interp::truth(&v, cond.span)?,
            _ => unreachable!("a condition only gives a value"),
        };
        if self.room() && self.opts.show {
            self.write("", "", &[format!("{} {written} → {kept}", p.kind.word())]);
        }
        if kept {
            return Ok(());
        }
        let mut names = Vec::new();
        compile::used_names(cond, &mut names);
        let value = |s: Sym| {
            let own = sc.names.iter().rev().find(|(n, _)| *n == s).map(|(_, v)| v);
            let v = own.or_else(|| self.it.globals.get(&self.it.stored(s)))?;
            (!matches!(v, Value::Func(_) | Value::Builtin(_))).then(|| (s, v.repr()))
        };
        let (def, call) = sc.call.as_ref().map_or((None, p.at), |(d, at)| (Some(&**d), *at));
        Err(interp::broken_promise(p.kind, p.at, def, names.into_iter().filter_map(value).collect(), call))
    }

    /// The `invariant`s of a loop that ended by itself.
    fn invariants(&mut self, body: &Expr, sc: &mut Scope) -> Fallible<()> {
        crate::ast::promises(body).filter(|p| p.kind == PromiseKind::Invariant).try_for_each(|p| self.promise(p, sc))
    }

    /// Shows a line that is a word.
    fn say(&mut self, word: &'static str) {
        if self.room() && self.opts.show {
            self.write("", "", &[word.to_string()]);
        }
    }

    /// `grid[y][x] += 1`: the value given, after the part with its indexes
    /// known (`grid[1][0] += `). It gives the whole new value.
    fn change(&mut self, c: &Change, sc: &mut Scope, depth: u32) -> Fallible<Flow> {
        let ExprKind::Var(name) = &c.from.kind else { unreachable!("a name") };
        let whole = val!(self.unseen(&c.from, sc));
        let mut head = name.to_string();
        let (mut path, mut regs) = (Vec::new(), Vec::new());
        for step in &c.path {
            path.push(match step {
                Step::Field(k, at) => {
                    head.push_str(&format!(".{k}"));
                    ChangeStep::Field(k.clone(), *at)
                }
                Step::Index(i, at) => {
                    let value = val!(self.follow(i, sc, Say::Steps(&format!("{head}[…] : ")), depth));
                    head.push_str(&format!("[{}]", self.on_a_line(&value)));
                    regs.push(value);
                    ChangeStep::Index(regs.len() as u32 - 1, i.span, *at)
                }
            });
        }
        let sign = c.op.map_or("", |(op, _)| op.symbol());
        let value = val!(self.follow(&c.value, sc, Say::Value(&format!("{head} {sign}= ")), depth));
        let new = self.it.new_part(&whole, c.from.span, &path, &regs, c.op, &value)?.unwrap_or(value);
        let mut whole = whole;
        set_part(&mut whole, &path, &regs, new);
        self.show(&format!("{name} = "), &Term::val(whole.clone(), c.from.span));
        Ok(Flow::Val(whole))
    }

    /// Does `s = value` change a name here, rather than make a new one?
    fn has_value(&self, s: Sym, sc: &Scope) -> bool {
        sc.names[sc.kept..].iter().any(|(n, _)| *n == s) || !sc.function && self.it.values.contains_key(&self.it.stored(s))
    }

    /// `s = value`.
    fn give(&mut self, s: Sym, value: Value, sc: &mut Scope) {
        if let Some((_, old)) = sc.names[sc.kept..].iter_mut().rev().find(|(n, _)| *n == s) {
            *old = value;
        } else if self.has_value(s, sc) {
            self.it.globals.insert(self.it.stored(s), value);
        } else {
            sc.names.push((s, value));
        }
    }

    fn for_loop(&mut self, list: &Expr, def: &FnDef, sc: &mut Scope, depth: u32) -> Fallible<Flow> {
        let clause = &def.clauses[0];
        let names: Vec<String> = clause.params.iter().map(pattern_text).collect();
        let head = format!("for {} in ", names.join(" "));
        // (What is not shown is said once, at the end of the loop.)
        self.loops += 1;
        let xs = self.follow(list, sc, Say::Steps(&head), depth);
        self.loops -= 1;
        let xs = val!(xs);
        let made = crate::builtins::for_items(&xs, def.arity, list.span, clause.span)?;
        let items = made.as_ref().unwrap_or(&xs).clone();
        let mark = sc.names.len();
        let mut turns = Turns::default();
        self.loops += 1;
        for i in 0.. {
            let x = match &items {
                Value::List(l) => l.get(i).cloned(),
                // A channel.
                c => crate::tasks::next_turn(self.it, c, list.span)?,
            };
            let Some(x) = &x else { break };
            let mut binds = Vec::new();
            let mut matches = |p: &Pattern, v: &Value| interp::match_pattern(p, v, &self.it.names, &mut binds);
            let fits = match (clause.params.as_slice(), x) {
                ([p], x) => matches(p, x),
                (ps, Value::List(pair)) => pair.len() == ps.len() && ps.iter().zip(pair.iter()).all(|(p, v)| matches(p, v)),
                _ => false,
            };
            if !fits {
                return Err(interp::pattern_mismatch(clause.span, x));
            }
            self.turn(|st| {
                let shown = |(name, v): (String, &Value)| format!("{name} = {}", st.on_a_line(v));
                match binds.as_slice() {
                    [] => shown((names.join(" "), x)),
                    _ => binds.iter().map(|(s, v)| shown((s.to_string(), v))).collect::<Vec<_>>().join("  "),
                }
            });
            sc.names.extend(binds);
            let flow = self.turn_body(&clause.body, &mut turns, sc, depth);
            sc.names.truncate(mark);
            match flow? {
                Flow::Val(_) | Flow::Continue => {}
                Flow::Break => {
                    self.end_loop(&turns);
                    return Ok(Flow::Val(Value::Unit));
                }
                ret @ Flow::Ret(_) => {
                    self.end_loop(&turns);
                    return Ok(ret);
                }
            }
        }
        self.end_loop(&turns);
        self.invariants(&clause.body, sc)?;
        Ok(Flow::Val(Value::Unit))
    }

    fn while_loop(&mut self, test: &Expr, body: &Expr, sc: &mut Scope, depth: u32) -> Fallible<Flow> {
        let code = self.part(test, sc);
        let mut turns = Turns::default();
        self.loops += 1;
        let flow = loop {
            let written = if self.opts.show && !self.hid { self.with_values(test, sc) } else { String::new() };
            let value = match self.run_part(&code, sc)? {
                Flow::Val(v) => v,
                ret => break ret,
            };
            let goes = interp::truth(&value, test.span)?;
            self.turn(|_| if written == goes.to_string() { written } else { format!("{written} → {goes}") });
            if !goes {
                self.end_loop(&turns);
                self.invariants(body, sc)?;
                return Ok(Flow::Val(Value::Unit));
            }
            match self.turn_body(body, &mut turns, sc, depth)? {
                Flow::Val(_) | Flow::Continue => {}
                Flow::Break => break Flow::Val(Value::Unit),
                ret @ Flow::Ret(_) => break ret,
            }
        };
        self.end_loop(&turns);
        Ok(flow)
    }

    /// Shows the start of a turn of a loop.
    fn turn(&mut self, text: impl FnOnce(&Self) -> String) {
        if self.room() && self.opts.show {
            let text = text(self);
            self.write("• ", "", &[text]);
        }
    }

    fn turn_body(&mut self, body: &Expr, turns: &mut Turns, sc: &mut Scope, depth: u32) -> Fallible<Flow> {
        self.count(body.span, true)?;
        if self.hid {
            turns.hidden += 1;
            let code = turns.code.get_or_insert_with(|| self.part(body, sc));
            return self.run_part(code, sc);
        }
        self.level += 1;
        let flow = self.follow(body, sc, Say::Nothing, depth);
        self.level -= 1;
        flow
    }

    fn end_loop(&mut self, turns: &Turns) {
        self.loops -= 1;
        if turns.hidden > 0 || self.hid && !self.told && self.loops == 0 {
            self.tell(turns.hidden);
        }
    }

    /// Follows a call, under the line that shows it.
    fn follow_call(&mut self, call: &Term, body: &Expr, sc: &mut Scope, depth: u32) -> Fallible<Value> {
        let (level, last, last_level) = (self.level, std::mem::take(&mut self.last), self.last_level);
        let lines = if self.opts.show { self.render(call) } else { Vec::new() };
        if lines == last {
            self.level = last_level;
        } else if self.room() {
            self.write("• ", "", &lines);
        }
        self.level += 1;
        let flow = self.follow(body, sc, Say::Nothing, depth);
        (self.level, self.last, self.last_level) = (level, last, last_level);
        let (Flow::Val(value) | Flow::Ret(value)) = flow? else { unreachable!("a jump out of a function") };
        Ok(value)
    }

    /// Runs code in one step, with the interpreter: it may change the names it sees.
    fn unseen(&mut self, e: &Expr, sc: &mut Scope) -> Fallible<Flow> {
        let code = self.part(e, sc);
        self.run_part(&code, sc)
    }

    fn part(&self, e: &Expr, sc: &Scope) -> Unseen {
        let mark = Value::Record(Rc::new(Record::new()));
        let locals: Vec<Sym> = sc.names.iter().map(|(s, _)| *s).collect();
        let known = |s: Sym| self.it.globals.contains_key(&s);
        let values = |s: Sym| !sc.function && self.it.values.contains_key(&s);
        let code = compile::part(e, &self.it.names, &locals, sc.kept, mark.clone(), &known, &values);
        Unseen { code, mark }
    }

    fn run_part(&mut self, part: &Unseen, sc: &mut Scope) -> Fallible<Flow> {
        let values = sc.names.iter_mut().map(|(_, v)| std::mem::replace(v, Value::Unit)).collect();
        let result = self.it.run_part(&part.code, values, sc.function)?;
        match &result {
            Value::List(l) if l.iter().next().is_some_and(|first| first.is_same(&part.mark)) => {
                let mut given = l.iter().skip(1).cloned();
                let value = given.next().unwrap_or(Value::Unit);
                sc.names.iter_mut().zip(given).for_each(|((_, old), new)| *old = new);
                Ok(match &value {
                    Value::Symbol(s) if &*s.name() == compile::BREAK => Flow::Break,
                    Value::Symbol(s) if &*s.name() == compile::CONTINUE => Flow::Continue,
                    _ => Flow::Val(value),
                })
            }
            _ => Ok(Flow::Ret(result)),
        }
    }

    // ----- what is written -----

    /// Is there room for one more line? If not, nothing more is shown.
    fn room(&mut self) -> bool {
        if self.hid {
            return false;
        }
        if self.shown == self.opts.max_steps {
            self.hid = true;
            // (A loop says at its end how many turns are not shown.)
            if self.loops == 0 {
                self.tell(0);
            }
            return false;
        }
        self.shown += 1;
        true
    }

    /// Says that the rest is not shown: `turns` turns of a loop, or steps.
    fn tell(&mut self, turns: u64) {
        self.told = true;
        let n = self.opts.max_steps;
        let text = match turns {
            0 => t!(
                "... (more steps, not shown: {n} are shown at most, change it with --max)",
                "... (d'autres étapes, non montrées : {n} au plus sont montrées, à changer avec --max)"
            ),
            1 => t!(
                "... (1 more turn, not shown: {n} steps are shown at most, change it with --max)",
                "... (encore 1 tour, non montré : {n} étapes au plus sont montrées, à changer avec --max)"
            ),
            _ => t!(
                "... ({turns} more turns, not shown: {n} steps are shown at most, change it with --max)",
                "... (encore {turns} tours, non montrés : {n} étapes au plus sont montrées, à changer avec --max)"
            ),
        };
        if self.opts.show {
            crate::io::out_line(&format!("{}{text}", "  ".repeat(self.level)));
        }
    }

    /// Shows a step, unless it is written like the one before.
    fn show(&mut self, head: &str, t: &Term) {
        if self.hid {
            return;
        }
        let lines = if self.opts.show { self.render(t) } else { Vec::new() };
        if self.opts.show && lines == self.last || !self.room() {
            return;
        }
        self.write("→ ", head, &lines);
        self.last = lines;
        self.last_level = self.level;
    }

    fn write(&self, mark: &str, head: &str, lines: &[String]) {
        let margin = "  ".repeat(self.level);
        for (i, line) in lines.iter().enumerate() {
            let start = if i == 0 { format!("{mark}{head}") } else { "  ".to_string() };
            self.out(&format!("{margin}{start}{line}"));
        }
    }

    fn out(&self, line: &str) {
        crate::io::out_line(&clip(line, self.opts.width));
    }

    /// The condition of a `while`, with the values of its names.
    fn with_values(&self, e: &Expr, sc: &Scope) -> String {
        let mut names = Vec::new();
        names_in(e, &mut names);
        let mut sub: Sub = Vec::new();
        for s in names {
            let stored = self.it.stored(s);
            if self.it.values.contains_key(&stored) {
                sub.push((s, self.it.globals.get(&stored).cloned()));
            }
        }
        sub.extend(sc.sub());
        self.render(&convert(e, &mut sub)).join(" ")
    }

    fn on_a_line(&self, v: &Value) -> String {
        self.written(|p| p.value(v)).join(" ")
    }

    /// The lines that show a term.
    fn render(&self, t: &Term) -> Vec<String> {
        self.written(|p| p.term(t, LOW))
    }

    fn written(&self, write: impl FnOnce(&mut Printer)) -> Vec<String> {
        let mut p = Printer { out: String::new(), indent: 0, budget: self.opts.width * (MAX_LINES + 1) + 64, known: &self.known };
        write(&mut p);
        // Written as `rythme fmt` would: without its needless commas.
        let out = crate::format::without_commas(&p.out).unwrap_or(p.out);
        let mut lines: Vec<String> = out.lines().map(str::to_string).collect();
        if out.len() > p.budget || lines.len() > MAX_LINES {
            lines.truncate(MAX_LINES);
            if let Some(l) = lines.last_mut() {
                l.push_str(" …");
            }
        }
        lines
    }
}

/// Code run in one step: the first element of the list it gives (see `compile::part`).
struct Unseen {
    code: compile::Code,
    mark: Value,
}

/// The turns of a loop that are not shown: how many, and the code of its body.
#[derive(Default)]
struct Turns {
    hidden: u64,
    code: Option<Unseen>,
}

/// Cuts a line to `width` columns of the terminal (`日` takes two).
fn clip(line: &str, width: usize) -> String {
    use crate::diagnostic::{char_width, display_width};
    if display_width(line) <= width {
        return line.to_string();
    }
    let room = width.saturating_sub(1).max(1);
    let mut s = String::new();
    let mut used = 0;
    for c in line.chars() {
        used += char_width(c);
        if used > room {
            break;
        }
        s.push(c);
    }
    s.push('…');
    s
}

fn template(parts: &[Part], span: Span) -> Fallible<Value> {
    let mut s = String::new();
    for p in parts {
        match p {
            Part::Lit(l) => s.push_str(l),
            Part::Expr(x) => v(x).write_display(&mut s),
        }
        if s.len() > MAX_TEXT {
            return Err(too_big(false, span));
        }
    }
    Ok(Value::Text(s.into()))
}

fn list(items: &[Elem], span: Span) -> Fallible<Value> {
    let mut out = Vec::with_capacity(items.len());
    for it in items {
        match it {
            Elem::One(x) => out.push(v(x).clone()),
            Elem::Spread(x) => match v(x) {
                Value::List(l) if out.len() + l.len() > MAX_LIST => return Err(too_big(true, span)),
                Value::List(l) => out.extend(l.iter().cloned()),
                other => return Err(interp::spread_error(other, x.span, true)),
            },
        }
    }
    Ok(Value::list(out))
}

/// Like the interpreter: different names and no `..` make a record of a
/// known shape; otherwise the fields are set one after the other.
fn record(items: &[Fld]) -> Value {
    let mut keys: Vec<Rc<str>> = Vec::new();
    for it in items {
        match it {
            Fld::Field(k, _) if !keys.contains(k) => keys.push(k.clone()),
            _ => break,
        }
    }
    if keys.len() == items.len() {
        let vals = items
            .iter()
            .map(|it| match it {
                Fld::Field(_, x) | Fld::Spread(x) => v(x).clone(),
            })
            .collect();
        return Value::Record(Rc::new(Record::with_shape(Rc::new(Shape::new(keys)), vals)));
    }
    let mut r = Record::new();
    for (i, it) in items.iter().enumerate() {
        match it {
            Fld::Field(k, x) => r.set(k.clone(), v(x).clone()),
            Fld::Spread(x) => {
                if let Value::Record(src) = v(x) {
                    if i == 0 {
                        r = (**src).clone();
                    } else {
                        for (k, val) in src.iter() {
                            r.set(k.clone(), val.clone());
                        }
                    }
                }
            }
        }
    }
    Value::Record(Rc::new(r))
}

/// A copy of a term (the guard of a case, tried without being used up).
fn clone_term(t: &Term) -> Term {
    let b = |x: &Term| Box::new(clone_term(x));
    let k = match &t.k {
        K::Val(v) => K::Val(v.clone()),
        K::Local(s) => K::Local(*s),
        K::Global(s) => K::Global(*s),
        K::Template(parts) => K::Template(
            parts
                .iter()
                .map(|p| match p {
                    Part::Lit(l) => Part::Lit(l.clone()),
                    Part::Expr(x) => Part::Expr(clone_term(x)),
                })
                .collect(),
        ),
        K::List(items) => K::List(
            items
                .iter()
                .map(|it| match it {
                    Elem::One(x) => Elem::One(clone_term(x)),
                    Elem::Spread(x) => Elem::Spread(clone_term(x)),
                })
                .collect(),
        ),
        K::Record(items) => K::Record(
            items
                .iter()
                .map(|it| match it {
                    Fld::Field(k, x) => Fld::Field(k.clone(), clone_term(x)),
                    Fld::Spread(x) => Fld::Spread(clone_term(x)),
                })
                .collect(),
        ),
        K::Lambda(d, env) => K::Lambda(d.clone(), env.clone()),
        K::For(list, d, env) => K::For(b(list), d.clone(), env.clone()),
        K::Call(f, args, look) => K::Call(b(f), args.iter().map(clone_term).collect(), look.clone()),
        K::Method(r, n, f, args, s) => K::Method(b(r), *n, b(f), args.iter().map(clone_term).collect(), *s),
        K::Field(x, n, s, f) => K::Field(b(x), n.clone(), *s, b(f)),
        K::Index(x, y) => K::Index(b(x), b(y)),
        K::Unary(op, x) => K::Unary(*op, b(x)),
        K::Binary(op, x, y, s) => K::Binary(*op, b(x), b(y), *s),
        K::Logic(op, x, y) => K::Logic(*op, b(x), b(y)),
        K::Truth(x) => K::Truth(b(x)),
        K::If(c, x, y) => K::If(b(c), b(x), b(y)),
        K::Match(s, arms) => K::Match(
            b(s),
            arms.iter().map(|a| Arm { pat: a.pat.clone(), guard: a.guard.as_ref().map(clone_term), body: clone_term(&a.body) }).collect(),
        ),
        K::Block(stmts) => K::Block(
            stmts
                .iter()
                .map(|s| match s {
                    St::Let(p, x) => St::Let(p.clone(), clone_term(x)),
                    St::Expr(x) => St::Expr(clone_term(x)),
                    St::Fns(d, env) => St::Fns(d.clone(), env.clone()),
                    St::SelfFn(n, d, env) => St::SelfFn(*n, d.clone(), env.clone()),
                })
                .collect(),
        ),
        K::Try(x) => K::Try(b(x)),
        K::Range(x, y) => K::Range(b(x), b(y)),
        K::While(x, y) => K::While(b(x), b(y)),
        K::Return(x) => K::Return(b(x)),
        K::Jump(word) => K::Jump(word),
        K::Promise(word, x) => K::Promise(word, b(x)),
        K::Change(hops, op, x) => {
            let hops = hops.iter().map(|h| match h {
                Hop::Field(k) => Hop::Field(k.clone()),
                Hop::Index(i) => Hop::Index(clone_term(i)),
            });
            K::Change(hops.collect(), *op, b(x))
        }
        K::Frame(x, info) => K::Frame(b(x), info.clone()),
    };
    Term { k, span: t.span, outer: t.outer }
}

fn not_stepped(span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "",
        t!(
            "this code changes names as it runs, and cannot be shown step by step",
            "ce code change des noms en s'exécutant, et ne peut pas être montré étape par étape"
        ),
    )
    .at(span)
    .boxed()
}

fn too_deep(span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "",
        t!(
            "this calculation became too deep to be shown step by step (more than {MAX_DEPTH} operations inside each other)",
            "ce calcul est devenu trop profond pour être montré étape par étape (plus de {MAX_DEPTH} opérations les unes dans les autres)"
        ),
    )
    .at(span)
    .help(t!(
        "try it with smaller values, or run the program normally: `rythme file.ry`",
        "essayez avec des valeurs plus petites, ou lancez le programme normalement : `rythme fichier.ry`"
    ))
    .boxed()
}

fn too_many_steps(limit: u64, span: Span, in_loop: bool) -> Box<Diagnostic> {
    Diagnostic::error(
        "",
        t!(
            "the evaluation was stopped after {limit} steps: does it ever end?",
            "l'évaluation a été arrêtée après {limit} étapes : se termine-t-elle un jour ?"
        ),
    )
    .at(span)
    .help(if in_loop {
        t!(
            "a `while` stops when its condition becomes false: its body must change what the condition reads",
            "un `while` s'arrête quand sa condition devient fausse : son corps doit changer ce que lit la condition"
        )
    } else {
        t!(
            "a function that calls itself must always reach a case where it stops",
            "une fonction qui s'appelle elle-même doit toujours atteindre un cas où elle s'arrête"
        )
    })
    .boxed()
}

// ----- printing -----------------------------------------------------------

/// Writes terms in the style of `rythme fmt`.
struct Printer<'k> {
    out: String,
    indent: usize,
    budget: usize,
    known: &'k HashMap<usize, Known>,
}

// How tightly each kind of expression binds (see the table of precedence
// in the manual): an operand that binds less tightly gets parentheses.
const LOW: u8 = 0;
const OR: u8 = 1;
const AND: u8 = 2;
const NOT: u8 = 3;
const CMP: u8 = 4;
const RANGE: u8 = 6;
const ADD: u8 = 7;
const MUL: u8 = 8;
const NEG: u8 = 9;
const POW: u8 = 10;
const ATOM: u8 = 11;

fn op_level(op: BinOp) -> u8 {
    match op {
        BinOp::Or => OR,
        BinOp::And => AND,
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => CMP,
        BinOp::Add | BinOp::Sub => ADD,
        BinOp::Mul | BinOp::Div | BinOp::IntDiv | BinOp::Mod => MUL,
        BinOp::Pow => POW,
    }
}

/// Is the code at `span` written on one line?
fn on_one_line(span: Span) -> bool {
    crate::source::get(span.file)
        .and_then(|f| f.text.get(span.start as usize..span.end as usize).map(|s| !s.contains('\n')))
        .unwrap_or(false)
}

/// Is this block written `do ... end`, not on the lines after `fn(x)`?
fn starts_with_do(span: Span) -> bool {
    let after = |f: &crate::source::SourceFile| {
        let rest = f.text.get(span.start as usize..)?.strip_prefix("do")?;
        Some(!rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    };
    crate::source::get(span.file).and_then(|f| after(&f)).unwrap_or(false)
}

/// Are the branches of this `if` written on several lines, up to an `end`?
fn on_lines(t: &Term) -> bool {
    let K::If(_, a, b) = &t.k else { return false };
    let block = |x: &Term| matches!(&x.k, K::Block(stmts) if stmts.len() != 1 || !on_one_line(t.span));
    block(a) || block(b) || on_lines(b)
}

/// What the parser gives an `if` without `else`.
fn is_nothing(t: &Term) -> bool {
    matches!(t.k, K::Val(Value::Unit)) && t.span.start == t.span.end
}

impl Printer<'_> {
    fn full(&self) -> bool {
        self.out.len() > self.budget
    }

    fn push(&mut self, s: &str) {
        self.out.push_str(s);
    }

    /// Writes `n` elements of a bracket with `each`, separated by spaces as
    /// in code: `[1 -2]`, `f(a b)`.
    fn elements(&mut self, n: usize, mut each: impl FnMut(&mut Self, usize)) {
        for i in 0..n {
            if self.full() {
                break;
            }
            if i > 0 {
                self.push(" ");
            }
            each(self, i);
        }
    }

    fn newline(&mut self) {
        self.out.push('\n');
        for _ in 0..self.indent {
            self.out.push_str("  ");
        }
    }

    fn value_level(&self, v: &Value) -> u8 {
        match v {
            Value::Int(n) if *n < 0 => NEG,
            Value::Big(n) if n.is_negative() => NEG,
            Value::Float(f) if f.is_sign_negative() && !f.is_nan() => NEG,
            Value::Func(c) if c.def.name.is_none() => match self.known.get(&(Rc::as_ptr(c) as usize)) {
                Some(Known { name: Some(_), .. }) | None => ATOM,
                Some(_) => LOW,
            },
            _ => ATOM,
        }
    }

    fn level(&self, t: &Term) -> u8 {
        match &t.k {
            K::Val(v) => self.value_level(v),
            K::Lambda(..) | K::If(..) | K::For(..) | K::While(..) | K::Return(_) => LOW,
            K::Unary(UnOp::Neg, _) => NEG,
            K::Unary(UnOp::Not, _) => NOT,
            K::Binary(op, ..) | K::Logic(op, ..) => op_level(*op),
            K::Range(..) => RANGE,
            K::Truth(x) | K::Frame(x, _) => self.level(x),
            _ => ATOM,
        }
    }

    /// Writes `t`, in parentheses if it binds less tightly than `need`.
    fn term(&mut self, t: &Term, need: u8) {
        if self.full() {
            return;
        }
        let paren = self.level(t) < need;
        if paren {
            self.push("(");
        }
        self.bare(t);
        if paren {
            self.push(")");
        }
    }

    fn args(&mut self, args: &[Term]) {
        self.push("(");
        self.elements(args.len(), |p, i| p.term(&args[i], LOW));
        self.push(")");
    }

    fn bare(&mut self, t: &Term) {
        match &t.k {
            K::Val(v) => self.value(v),
            K::Local(s) | K::Global(s) => self.push(&s.name()),
            K::Template(parts) => {
                self.push("\"");
                for p in parts {
                    match p {
                        Part::Lit(l) => self.text_inside(l),
                        Part::Expr(x) => match &x.k {
                            K::Val(v) => self.text_inside(&v.display()),
                            _ => {
                                self.push("{");
                                self.term(x, LOW);
                                self.push("}");
                            }
                        },
                    }
                }
                self.push("\"");
            }
            K::List(items) => {
                self.push("[");
                self.elements(items.len(), |p, i| match &items[i] {
                    Elem::One(x) => p.term(x, LOW),
                    Elem::Spread(x) => {
                        p.push("..");
                        p.term(x, ATOM);
                    }
                });
                self.push("]");
            }
            K::Record(items) => {
                self.push("{");
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        self.push(" ");
                    }
                    match it {
                        Fld::Field(k, x) => {
                            self.key(k);
                            self.term(x, LOW);
                        }
                        Fld::Spread(x) => {
                            self.push("..");
                            self.term(x, ATOM);
                        }
                    }
                }
                self.push("}");
            }
            K::Lambda(def, env) => self.lambda(def, env),
            K::Call(f, args, look) => match look {
                Look::Plain => {
                    self.term(f, ATOM);
                    self.args(args);
                }
                Look::Method(name) => {
                    self.term(&args[0], ATOM);
                    self.push(".");
                    self.push(&name.name());
                    self.args(&args[1..]);
                }
                Look::Field(recv, name) => {
                    if self.value_level(recv) < ATOM {
                        self.push("(");
                        self.value(recv);
                        self.push(")");
                    } else {
                        self.value(recv);
                    }
                    self.push(".");
                    self.push(&name.name());
                    self.args(args);
                }
            },
            K::Method(recv, name, _, args, _) => {
                self.term(recv, ATOM);
                self.push(".");
                self.push(&name.name());
                self.args(args);
            }
            K::Field(x, name, ..) => {
                self.term(x, ATOM);
                self.push(".");
                self.push(name);
            }
            K::Index(x, i) => {
                self.term(x, ATOM);
                self.push("[");
                self.term(i, LOW);
                self.push("]");
            }
            K::Unary(UnOp::Neg, x) => {
                self.push("-");
                self.term(x, POW);
            }
            K::Unary(UnOp::Not, x) => {
                self.push("not ");
                self.term(x, CMP);
            }
            K::Binary(op, l, r, _) | K::Logic(op, l, r) => {
                let level = op_level(*op);
                let (left, right) = match op {
                    BinOp::Pow => (ATOM, NEG),
                    _ if level == CMP => (CMP + 1, CMP + 1),
                    _ => (level, level + 1),
                };
                self.term(l, left);
                self.push(&format!(" {} ", op.symbol()));
                self.term(r, right);
            }
            K::Range(a, b) => {
                self.term(a, RANGE + 1);
                self.push("..");
                self.term(b, RANGE + 1);
            }
            K::Truth(x) | K::Frame(x, _) => self.bare(x),
            K::If(..) => {
                let lines = on_lines(t);
                self.if_chain(t, lines);
                if lines {
                    self.newline();
                    self.push("end");
                }
            }
            K::Match(subject, arms) => {
                self.push("match ");
                self.term(subject, OR);
                self.indent += 1;
                for arm in arms {
                    self.newline();
                    self.pattern(&arm.pat);
                    if let Some(g) = &arm.guard {
                        self.push(" if ");
                        self.term(g, LOW);
                    }
                    self.push(" -> ");
                    match &arm.body.k {
                        K::Block(stmts) if stmts.len() == 1 && on_one_line(arm.body.span) => self.statement(&stmts[0]),
                        _ => self.term(&arm.body, LOW),
                    }
                }
                self.indent -= 1;
                self.newline();
                self.push("end");
            }
            K::Block(stmts) => {
                self.push("do");
                self.statements(stmts);
            }
            K::For(list, def, env) => {
                self.push("for ");
                let clause = &def.clauses[0];
                for p in &clause.params {
                    self.pattern(p);
                    self.push(" ");
                }
                self.push("in ");
                self.term(list, OR);
                let mut sub: Sub = env.iter().map(|(s, v)| (*s, Some(v.clone()))).collect();
                sub.extend(clause.params.iter().flat_map(bound_names).map(|s| (s, None)));
                self.loop_body(&convert(&clause.body, &mut sub), t.span);
            }
            K::Try(x) => {
                self.term(x, ATOM);
                self.push("?");
            }
            K::While(c, body) => {
                self.push("while ");
                self.term(c, OR);
                self.loop_body(body, t.span);
            }
            K::Return(x) => {
                self.push("return");
                if !matches!(x.k, K::Val(Value::Unit)) {
                    self.push(" ");
                    self.term(x, LOW);
                }
            }
            K::Jump(word) => self.push(word),
            K::Promise(word, x) => {
                self.push(word);
                self.push(" ");
                self.term(x, LOW);
            }
            K::Change(hops, op, x) => {
                for h in hops {
                    match h {
                        Hop::Field(k) => self.push(&format!(".{k}")),
                        Hop::Index(i) => {
                            self.push("[");
                            self.term(i, LOW);
                            self.push("]");
                        }
                    }
                }
                self.push(&format!(" {}= ", op.map_or("", BinOp::symbol)));
                self.term(x, LOW);
            }
        }
    }

    fn key(&mut self, k: &str) {
        if is_plain_key(k) {
            self.push(k);
        } else {
            write_text_repr(k, &mut self.out);
        }
        self.push(": ");
    }

    /// Characters of a text, written between its quotes.
    fn text_inside(&mut self, s: &str) {
        let mut quoted = String::new();
        write_text_repr(s, &mut quoted);
        self.push(&quoted[1..quoted.len() - 1]);
    }

    fn value(&mut self, v: &Value) {
        if self.full() {
            return;
        }
        match v {
            Value::Unit => self.push("()"),
            Value::Bool(b) => self.push(if *b { "true" } else { "false" }),
            Value::Int(n) => self.push(&n.to_string()),
            Value::Big(n) => self.push(&n.to_string()),
            Value::Float(f) => self.push(&fmt_float(*f)),
            Value::Text(s) => write_text_repr(s, &mut self.out),
            Value::Symbol(s) => {
                self.push(":");
                self.push(&s.name());
            }
            Value::List(l) => {
                self.push("[");
                self.elements(l.len(), |p, i| p.value(&l.as_slice()[i]));
                self.push("]");
            }
            Value::Dict(m) => {
                self.push("dict(");
                for (i, (k, x)) in m.iter().enumerate() {
                    if self.full() {
                        break;
                    }
                    if i > 0 {
                        self.push(" ");
                    }
                    self.value(k);
                    self.push(" => ");
                    self.value(x);
                }
                self.push(")");
            }
            Value::Set(m) => {
                self.push("set(");
                let items: Vec<&Value> = m.keys().collect();
                self.elements(items.len(), |p, i| p.value(items[i]));
                self.push(")");
            }
            Value::Record(r) => {
                self.push("{");
                for (i, (k, x)) in r.iter().enumerate() {
                    if self.full() {
                        break;
                    }
                    if i > 0 {
                        self.push(" ");
                    }
                    self.key(k);
                    self.value(x);
                }
                self.push("}");
            }
            Value::Variant(var) => {
                self.push(&var.ctor.name.name());
                if !var.fields.is_empty() {
                    self.push("(");
                    self.elements(var.fields.len(), |p, i| p.value(&var.fields[i]));
                    self.push(")");
                }
            }
            Value::Func(c) => match c.def.name {
                Some(n) => self.push(&n.shown().name()),
                None => match self.known.get(&(Rc::as_ptr(c) as usize)) {
                    Some(Known { name: Some(n), .. }) => self.push(&n.name()),
                    Some(Known { env, .. }) => {
                        let (def, env) = (c.def.clone(), env.clone());
                        self.lambda(&def, &env);
                    }
                    None => self.push("<fn>"),
                },
            },
            Value::Builtin(b) => self.push(b.name),
            Value::Ctor(c) => self.push(&c.name.name()),
        }
    }

    fn pattern(&mut self, p: &Pattern) {
        match &p.kind {
            PatKind::Wildcard => self.push("_"),
            PatKind::Bind(s) => self.push(&s.name()),
            PatKind::Unit => self.push("()"),
            PatKind::Bool(b) => self.push(if *b { "true" } else { "false" }),
            PatKind::Int(n) => self.push(&n.to_string()),
            PatKind::Big(n) => self.push(&n.to_string()),
            PatKind::Float(f) => self.push(&fmt_float(*f)),
            PatKind::Text(s) => write_text_repr(s, &mut self.out),
            PatKind::Range(lo, hi) => self.push(&format!("{lo}..{hi}")),
            PatKind::Prefix(s, rest) => {
                write_text_repr(s, &mut self.out);
                self.push(" + ");
                self.pattern(rest);
            }
            PatKind::Symbol(s) => {
                self.push(":");
                self.push(&s.name());
            }
            PatKind::Ctor(name, ps) => {
                self.push(&name.name());
                if !ps.is_empty() {
                    self.push("(");
                    for (i, p) in ps.iter().enumerate() {
                        if i > 0 {
                            self.push(" ");
                        }
                        self.pattern(p);
                    }
                    self.push(")");
                }
            }
            PatKind::List(ps, rest) => {
                self.push("[");
                for (i, p) in ps.iter().enumerate() {
                    if i > 0 {
                        self.push(" ");
                    }
                    self.pattern(p);
                }
                if let Some(rest) = rest {
                    if !ps.is_empty() {
                        self.push(" ");
                    }
                    self.push("..");
                    if let Some((s, _)) = rest {
                        self.push(&s.name());
                    }
                }
                self.push("]");
            }
            PatKind::Record(fields) => {
                self.push("{");
                for (i, (k, p)) in fields.iter().enumerate() {
                    if i > 0 {
                        self.push(" ");
                    }
                    match &p.kind {
                        PatKind::Bind(s) if *s.name() == **k => self.push(k),
                        _ => {
                            self.key(k);
                            self.pattern(p);
                        }
                    }
                }
                self.push("}");
            }
            PatKind::Or(alts) => {
                for (i, p) in alts.iter().enumerate() {
                    if i > 0 {
                        self.push(" | ");
                    }
                    self.pattern(p);
                }
            }
        }
    }

    /// The parameters of a clause, their default values with those of `env` in place.
    fn params(&mut self, clause: &Clause, env: &Env) {
        let mut sub: Sub = env.iter().map(|(s, v)| (*s, Some(v.clone()))).collect();
        let given = clause.params.len() - clause.defaults.len();
        self.push("(");
        for (i, p) in clause.params.iter().enumerate() {
            if i > 0 {
                self.push(" ");
            }
            self.pattern(p);
            if i >= given {
                self.push(" = ");
                let value = convert(&clause.defaults[i - given], &mut sub);
                self.term(&value, LOW);
            }
            sub.extend(bound_names(p).into_iter().map(|s| (s, None)));
        }
        self.push(")");
    }

    /// The body of a clause, with the values of `env` in place: after ` = `,
    /// or on the next lines for a block.
    fn body(&mut self, clause: &Clause, env: &Env) {
        let mut sub: Sub = env.iter().map(|(s, v)| (*s, Some(v.clone()))).collect();
        for p in &clause.params {
            sub.extend(bound_names(p).into_iter().map(|s| (s, None)));
        }
        if let Some(g) = &clause.guard {
            self.push(" if ");
            let g = convert(g, &mut sub);
            self.term(&g, LOW);
        }
        let body = convert(&clause.body, &mut sub);
        match &body.k {
            // A block of one short expression is shown as `fn(x) = x * 2`.
            K::Block(stmts) if matches!(stmts.as_slice(), [St::Expr(x)] if on_one_line(x.outer)) => {
                if let [St::Expr(x)] = stmts.as_slice() {
                    self.push(" = ");
                    self.term(x, LOW);
                }
            }
            K::Block(stmts) => {
                if starts_with_do(clause.body.span) {
                    self.push(" = do");
                }
                self.statements(stmts);
            }
            _ => {
                self.push(" = ");
                self.term(&body, LOW);
            }
        }
    }

    /// The body of a loop at `span`: on its line, or on the next ones.
    fn loop_body(&mut self, body: &Term, span: Span) {
        self.push(" do");
        match &body.k {
            K::Block(stmts) if stmts.len() == 1 && on_one_line(span) => {
                self.push(" ");
                self.statement(&stmts[0]);
            }
            K::Block(stmts) => self.statements(stmts),
            _ => unreachable!("the body of a loop is a block"),
        }
    }

    /// An `if` and those after its `else`, without the `end` that closes them.
    fn if_chain(&mut self, t: &Term, lines: bool) {
        let K::If(c, a, b) = &t.k else { return self.branch(t, lines, LOW) };
        self.push("if ");
        self.term(c, OR);
        self.push(" then");
        let alone = is_nothing(b);
        self.branch(a, lines, if alone || matches!(a.k, K::Return(_) | K::Jump(_)) { LOW } else { OR });
        if alone {
            return;
        }
        if lines {
            self.newline();
        } else {
            self.push(" ");
        }
        self.push("else");
        if matches!(b.k, K::If(..)) {
            self.push(" ");
        }
        self.if_chain(b, lines);
    }

    fn branch(&mut self, t: &Term, lines: bool, need: u8) {
        match &t.k {
            K::Block(stmts) if lines => self.indented(stmts),
            _ if lines => {
                self.indent += 1;
                self.newline();
                self.term(t, LOW);
                self.indent -= 1;
            }
            K::Block(stmts) if stmts.len() == 1 => {
                self.push(" ");
                self.statement(&stmts[0]);
            }
            _ => {
                self.push(" ");
                self.term(t, need);
            }
        }
    }

    /// The statements of a block, one per line, then `end`.
    fn statements(&mut self, stmts: &[St]) {
        self.indented(stmts);
        self.newline();
        self.push("end");
    }

    fn indented(&mut self, stmts: &[St]) {
        self.indent += 1;
        for st in stmts {
            self.newline();
            self.statement(st);
        }
        self.indent -= 1;
    }

    fn statement(&mut self, st: &St) {
        match st {
            St::Let(p, x) => {
                self.pattern(p);
                match &x.k {
                    // `total += x` is read as `total = total + x`: its sign is one character longer.
                    K::Binary(op, _, r, sign) if (sign.end - sign.start) as usize == op.symbol().len() + 1 => {
                        self.push(&format!(" {}= ", op.symbol()));
                        self.term(r, LOW);
                    }
                    K::Change(..) => self.bare(x),
                    _ => {
                        self.push(" = ");
                        self.term(x, LOW);
                    }
                }
            }
            St::Expr(x) => self.term(x, LOW),
            St::Fns(defs, env) => {
                for (i, def) in defs.iter().enumerate() {
                    if i > 0 {
                        self.newline();
                    }
                    self.named(def, env);
                }
            }
            St::SelfFn(name, def, env) => {
                self.push(&name.name());
                self.push(" = ");
                self.lambda(def, env);
            }
        }
    }

    fn lambda(&mut self, def: &FnDef, env: &Env) {
        self.push("fn");
        if let Some(clause) = def.clauses.first() {
            self.params(clause, env);
            self.body(clause, env);
        }
    }

    fn named(&mut self, def: &FnDef, env: &Env) {
        for (i, clause) in def.clauses.iter().enumerate() {
            if i > 0 {
                self.newline();
            }
            self.push("fn ");
            self.push(&def.name.map(|n| n.name()).unwrap_or_else(|| Rc::from("")));
            self.params(clause, env);
            self.body(clause, env);
        }
    }
}

// ----- running files ------------------------------------------------------

/// Shows the evaluation of the top-level definitions and expressions of a
/// checked module, step by step (its functions and types are defined first,
/// as when it runs). With `only_last`, the items before the last ones run
/// without being shown, and their expressions are skipped (`rythme steps
/// file.ry "fib(5)"`).
pub fn run_module(driver: &mut Driver, m: &Rc<Module>, opts: Options, only_last: Option<usize>) -> Result<(), Reported> {
    let repl = driver.repl;
    driver.prepare(m, Mode::Run)?;
    let first_shown = only_last.map(|n| m.items.len().saturating_sub(n)).unwrap_or(0);
    match run_items(&mut driver.interp, &m.items, opts, first_shown, repl) {
        Ok(shown) => {
            if !shown && opts.show {
                crate::io::out_line(&t!(
                    "Nothing to show: this file only has definitions. Give an expression to compute, like: rythme steps file.ry \"fib(5)\"",
                    "Rien à montrer : ce fichier n'a que des définitions. Donnez une expression à calculer, comme : rythme etapes fichier.ry \"fib(5)\""
                ));
            }
            Ok(())
        }
        Err(d) => {
            driver.report(&d);
            Err(Reported)
        }
    }
}

/// Runs checked items like `Interp::exec_items` in `Mode::Run`, with the
/// stepper, from the item `first_shown` on (the definitions before it are
/// made by the interpreter; of the expressions before it, only those that
/// change a name run, and nothing they write is shown).
/// `repl`: the functions typed in earlier inputs are shown step by step too.
/// Returns whether an expression was shown.
pub fn run_items(it: &mut Interp, items: &[Item], opts: Options, first_shown: usize, repl: bool) -> Fallible<bool> {
    it.define_items(items);
    let mut st = Stepper::new(it, opts);
    st.files = items.iter().filter_map(item_file).collect();
    st.repl = repl;
    let mut shown_any = false;
    for (i, item) in items.iter().enumerate() {
        let (pat, e) = match item {
            Item::Stmt(Stmt::Let(pat, e)) => (Some(pat), e),
            Item::Stmt(Stmt::Expr(e)) => (None, e),
            _ => continue,
        };
        if i < first_shown {
            if let Some(pat) = pat {
                let v = st.it.eval_top(e).map_err(|d| st.it.explain_incomplete(d))?;
                st.it.bind_global(pat, v)?;
            } else {
                st.it.eval_for_names(e)?;
            }
            continue;
        }
        if shown_any && opts.show {
            crate::io::out_line("");
        }
        shown_any = true;
        let v = st.eval(e, pat, false)?;
        if let Some(pat) = pat {
            st.it.bind_global(pat, v)?;
        }
    }
    Ok(shown_any)
}

/// The file of the code of an item.
fn item_file(item: &Item) -> Option<u32> {
    match item {
        Item::Stmt(Stmt::Fn(def)) => Some(def.span.file),
        Item::Stmt(Stmt::Let(p, _)) => Some(p.span.file),
        Item::Stmt(Stmt::Expr(e)) => Some(e.span.file),
        Item::Type(t) => Some(t.span.file),
        Item::Test(_, _, span) => Some(span.file),
        Item::Use(u) => Some(u.span.file),
    }
}

fn pattern_text(p: &Pattern) -> String {
    let known = HashMap::new();
    let mut pr = Printer { out: String::new(), indent: 0, budget: usize::MAX, known: &known };
    pr.pattern(p);
    pr.out
}

/// Evaluates the body of a test with the stepper, without showing it (to
/// compare with the interpreter).
pub fn eval_test(it: &mut Interp, test: &interp::TestCase, opts: Options) -> Fallible<Value> {
    it.names = test.names.clone();
    let mut st = Stepper::new(it, opts);
    st.files.insert(test.span.file);
    st.eval(&test.body, None, true)
}

/// `rythme steps file.ry [expression] [--max N] [--width N]`.
pub fn command(args: &[String]) -> i32 {
    let mut opts = Options::default();
    let mut rest: Vec<&String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let (flag, value) = match a.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
            _ => (a.as_str(), None),
        };
        if matches!(flag, "--max" | "--width") {
            let value = match value {
                Some(v) => Some(v),
                None => {
                    i += 1;
                    args.get(i).cloned()
                }
            };
            match value.as_deref().map(str::parse::<usize>) {
                Some(Ok(n)) if n > 0 && flag == "--max" => opts.max_steps = n,
                Some(Ok(n)) if n >= 20 && flag == "--width" => opts.width = n,
                _ => {
                    crate::io::err_line(&t!(
                        "`{flag}` needs a number, like `--max 50` or `--width 80` (20 at least)",
                        "`{flag}` attend un nombre, comme `--max 50` ou `--width 80` (20 au moins)"
                    ));
                    return 2;
                }
            }
        } else if flag.starts_with("--") && flag[2..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            // `--5` is an expression; `--bogus` a mistaken option, not the name `bogus`.
            let mut msg = t!("unknown option `{flag}` for `rythme steps`", "option inconnue `{flag}` pour `rythme etapes`");
            if let Some(best) = crate::suggest::closest(flag, ["--max", "--width"]) {
                msg.push_str(&t!("\ndid you mean `{best}`?", "\nvouliez-vous dire `{best}` ?"));
            }
            msg.push_str(&t!(
                "\nthe options are: --max N, --width N (see `rythme help steps`)",
                "\nles options sont : --max N, --width N (voir `rythme help steps`)"
            ));
            crate::io::err_line(&msg);
            return 2;
        } else {
            rest.push(a);
        }
        i += 1;
    }
    let (file, expr) = match rest.as_slice() {
        [file] => (file.as_str(), None),
        [file, expr] => (file.as_str(), Some(expr.as_str())),
        _ => {
            crate::io::err_line(&t!(
                "usage: rythme steps file.ry [expression] [--max N] [--width N]\nexample: rythme steps fibonacci.ry \"fib(4)\"",
                "utilisation : rythme etapes fichier.ry [expression] [--max N] [--width N]\nexemple : rythme etapes fibonacci.ry \"fib(4)\""
            ));
            return 2;
        }
    };
    let mut driver = Driver::new();
    driver.shows_values = true;
    let mut path = std::path::PathBuf::from(file);
    if !path.is_file() && path.extension().is_none() {
        path.set_extension("ry");
    }
    let module = match expr {
        None => driver.load_file(&path),
        Some(code) => {
            // The expression is computed after the definitions of the file.
            let src = match crate::driver::read_source(&path) {
                Ok(s) => s,
                Err(d) => {
                    driver.report(&d);
                    return 1;
                }
            };
            let items = match crate::lexer::lex(code, u32::MAX).and_then(crate::parser::parse) {
                Ok(items) => items.len(),
                Err(_) => 1,
            };
            let base = path.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
            let canon = path.real().ok();
            let src = src.trim_end();
            let whole = format!("{src}\n{code}");
            let name = path.display().to_string();
            // Messages show the expression as itself, not as more lines of the file.
            driver.tail = Some((src.len() + 1, "<expression>".to_string()));
            match driver.load_source(&name, &whole, canon, &base) {
                Some(m) => return if run_module(&mut driver, &m, opts, Some(items.max(1))).is_ok() { 0 } else { 1 },
                None => return 1,
            }
        }
    };
    match module {
        Some(m) if run_module(&mut driver, &m, opts, None).is_ok() => 0,
        _ => 1,
    }
}
