//! The kind of a name that gets new values, when every value given to it is
//! surely of the same kind: `r = input("? ")`, given twice, is a Text; so is
//! `c` a List after `c = ["a"]` and `c = c.push("b")`.
//!
//! The rest of the checker knows nothing of such a name (see [`super::assign`]);
//! what is found here only serves warnings, so that no program that runs is
//! refused because of it. It is read in the code alone: a value that is not
//! plain enough (another name, a function of the program) says nothing.

use std::collections::{HashMap, HashSet};

use super::assign::Assigned;
use super::{each_inner, literal};
use crate::ast::*;
use crate::source::Span;
use crate::symbol::Sym;
use crate::types::{self, Outcome, Ty, DATA, DICT, INT, LIST, NUMBER, RECORD, TEXT};
use crate::value::Value;

/// A name that gets new values: one of the top level, or a local one, known
/// by the place of its first value.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Name {
    Global(Sym),
    Local(Span),
}

/// One of the values given to a name.
pub(super) struct Given {
    pub ty: Ty,
    /// The value itself, when it is written in the code (`0`).
    pub literal: Option<Value>,
    pub at: Span,
}

/// A name that gets a value, where, and the value when it is written there.
type Assigning<'e> = (Sym, Span, Option<&'e Expr>);

#[derive(Default)]
pub(super) struct Kept {
    /// The kind of all the values of a name.
    pub kinds: HashMap<Name, Ty>,
    /// The values of a name whose kinds differ, when all are known.
    pub mixed: HashMap<Name, Vec<Given>>,
}

/// `builtin`: does this name surely mean the built-in function, everywhere in the file?
pub(super) fn find(items: &[Item], assigned: &Assigned, builtin: &dyn Fn(Sym) -> bool) -> Kept {
    let mut kept = Kept::default();
    if assigned.globals.is_empty() && assigned.locals.is_empty() {
        return kept;
    }
    let mut lets: Vec<(&Pattern, &Expr, bool)> = Vec::new();
    for item in items {
        match item {
            Item::Stmt(s) => in_stmt(s, true, &mut lets),
            Item::Test(_, body, _) => in_expr(body, &mut lets),
            Item::Type(_) | Item::Use(_) => {}
        }
    }
    let mut values: HashMap<Name, Vec<Assigning>> = HashMap::new();
    // A name whose first value is not in the code (a parameter, the name of a loop).
    let mut first: HashSet<Name> = HashSet::new();
    for (p, e, top) in lets {
        let mut names = Vec::new();
        p.bindings(&mut names);
        for (s, at) in names {
            let name = if assigned.sites.contains(&at) {
                assigned.first.get(&at).map_or(Name::Global(s), |f| Name::Local(*f))
            } else if assigned.locals.contains(&at) {
                first.insert(Name::Local(at));
                Name::Local(at)
            } else if top && assigned.globals.contains(&s) {
                first.insert(Name::Global(s));
                Name::Global(s)
            } else {
                continue;
            };
            values.entry(name).or_default().push((s, at, matches!(p.kind, PatKind::Bind(_)).then_some(e)));
        }
    }
    for (name, mut given) in values {
        if !first.contains(&name) {
            continue;
        }
        given.sort_by_key(|(_, at, _)| at.start);
        let Some(given) = given.into_iter().map(|(s, at, e)| e.map(|e| (s, at, e))).collect::<Option<Vec<_>>>() else { continue };
        let (s, _, start) = given[0];
        let Some(start) = surely(start, None, builtin) else { continue };
        // Every value is of the kind of the first one, if the name is of this kind before.
        let same = |k: &Ty| {
            given.iter().all(|(_, _, e)| surely(e, Some((s, k)), builtin).is_some_and(|t| t.kinds() & !k.kinds() == 0 && same_data(&t, k)))
        };
        if same(&start) {
            kept.kinds.insert(name, start);
        } else if start.only(NUMBER) && same(&Ty::Num) {
            kept.kinds.insert(name, Ty::Num);
        } else if let Some(all) = given
            .iter()
            .map(|(_, at, e)| surely(e, None, builtin).map(|ty| Given { ty, literal: literal(e), at: *at }))
            .collect::<Option<Vec<_>>>()
        {
            kept.mixed.insert(name, all);
        }
    }
    kept
}

/// Two types defined with `type` (Option, Result...) are different ones.
fn same_data(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::Data(a), Ty::Data(b)) => a.name == b.name,
        _ => true,
    }
}

/// The `name = value` of a statement: (name, value, at the top level).
fn in_stmt<'e>(s: &'e Stmt, top: bool, out: &mut Vec<(&'e Pattern, &'e Expr, bool)>) {
    match s {
        Stmt::Let(p, e) => {
            in_expr(e, out);
            out.push((p, e, top));
        }
        Stmt::Expr(e) => in_expr(e, out),
        Stmt::Fn(def) => in_fn(def, out),
    }
}

fn in_fn<'e>(def: &'e FnDef, out: &mut Vec<(&'e Pattern, &'e Expr, bool)>) {
    for c in &def.clauses {
        c.defaults.iter().chain(&c.guard).for_each(|g| in_expr(g, out));
        in_expr(&c.body, out);
    }
}

fn in_expr<'e>(e: &'e Expr, out: &mut Vec<(&'e Pattern, &'e Expr, bool)>) {
    match &e.kind {
        ExprKind::Block(stmts) => stmts.iter().for_each(|s| in_stmt(s, false, out)),
        ExprKind::Lambda(def) => in_fn(def, out),
        _ => each_inner(e, &mut |x| in_expr(x, out)),
    }
}

/// The kind of value `e` surely gives, if it gives one, without what is
/// inside it (a list of anything). `me`: a name, and its kind.
fn surely(e: &Expr, me: Option<(Sym, &Ty)>, builtin: &dyn Fn(Sym) -> bool) -> Option<Ty> {
    let kind = |x: &Expr| surely(x, me, builtin);
    let call = |f: Sym, args: Vec<Ty>| -> Option<Ty> {
        if !builtin(f) {
            return None;
        }
        match types::builtin_call(&f.name(), &args)? {
            Outcome::Gives(t) => bare(&t),
            Outcome::Wrong { .. } => None,
        }
    };
    let arg = |x: &Expr| kind(x).unwrap_or(Ty::Any);
    match &e.kind {
        ExprKind::Bool(_) => Some(Ty::Bool),
        ExprKind::Int(_) | ExprKind::Big(_) => Some(Ty::Int),
        ExprKind::Float(_) => Some(Ty::Float),
        ExprKind::Text(_) | ExprKind::Template(_) => Some(Ty::Text),
        ExprKind::Symbol(_) => Some(Ty::Symbol),
        ExprKind::List(_) => Some(Ty::list(Ty::Any)),
        ExprKind::Range(..) => Some(Ty::list(Ty::Int)),
        ExprKind::Record(_) => Some(Ty::record(Vec::new(), false)),
        // (Whatever its parts become.)
        ExprKind::Change(c) => kind(&c.from),
        ExprKind::Var(s) => me.filter(|(n, _)| n == s).map(|(_, t)| t.clone()),
        ExprKind::Unary(UnOp::Not, _) => Some(Ty::Bool),
        ExprKind::Unary(UnOp::Neg, x) => kind(x).filter(|t| t.only(NUMBER)),
        ExprKind::Binary(op, a, b, _) => arith(*op, kind(a), kind(b)),
        ExprKind::If(_, a, b) => {
            let (a, b) = (kind(a)?, kind(b)?);
            (a.kinds() == b.kinds() && same_data(&a, &b)).then_some(a)
        }
        ExprKind::Call(f, args) => match &f.kind {
            ExprKind::Var(f) => call(*f, args.iter().map(arg).collect()),
            _ => None,
        },
        // Not a record, nor a value of a type of the program, whose field it could be.
        ExprKind::Method(x, f, args, _) => {
            let x = kind(x).filter(|t| t.never(RECORD | DATA))?;
            call(*f, std::iter::once(x).chain(args.iter().map(arg)).collect())
        }
        ExprKind::Field(x, f, _) => call(Sym::new(f), vec![kind(x).filter(|t| t.never(RECORD | DATA | DICT))?]),
        _ => None,
    }
}

fn arith(op: BinOp, a: Option<Ty>, b: Option<Ty>) -> Option<Ty> {
    let has = |k| a.as_ref().is_some_and(|t| t.kinds() == k) || b.as_ref().is_some_and(|t| t.kinds() == k);
    let int = || a.as_ref().is_some_and(|t| t.kinds() == INT) && b.as_ref().is_some_and(|t| t.kinds() == INT);
    match op {
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::And | BinOp::Or => Some(Ty::Bool),
        // A text, or a list, joined to anything gives a text, or a list (or stops the program).
        BinOp::Add if has(TEXT) => Some(Ty::Text),
        BinOp::Add if has(LIST) => Some(Ty::list(Ty::Any)),
        BinOp::Div => (a?.only(NUMBER) && b?.only(NUMBER)).then_some(Ty::Float),
        BinOp::Pow => (a?.only(NUMBER) && b?.only(NUMBER)).then_some(Ty::Num),
        _ if int() => Some(Ty::Int),
        _ => (a?.only(NUMBER) && b?.only(NUMBER)).then_some(Ty::Num),
    }
}

/// The kind alone, without what is inside; nothing for a function, or when it is not known.
fn bare(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Never | Ty::Any | Ty::Unit | Ty::Func(_) => None,
        Ty::List(_) => Some(Ty::list(Ty::Any)),
        Ty::Dict(..) => Some(Ty::dict(Ty::Any, Ty::Any)),
        Ty::Set(_) => Some(Ty::set(Ty::Any)),
        Ty::Record(_) => Some(Ty::record(Vec::new(), false)),
        Ty::Data(d) => Some(Ty::data(d.name, None)),
        t => Some(t.clone()),
    }
}
