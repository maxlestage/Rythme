//! Reads each form again and says what cannot be: an error here is always one
//! of the compiler, never one of the program. Run after each step in the
//! tests and in debug builds.

use std::collections::{HashMap, HashSet};
use std::mem::discriminant;

use crate::hir::{self, Expr, FnId, GlobalId, Item, Kind, LocalId, Pat, Step, Taken};
use crate::mir::{Block, BlockData, Body, Callee, Effect, End, Module, Op, Test, Val};
use crate::syntax::{BinOp, Span, Ty, BOOL, INT, LIST, RECORD};
use crate::types::{self, Facts};

type Check = Result<(), String>;

macro_rules! must {
    ($ok:expr, $($why:tt)+) => {
        if !$ok {
            return Err(format!($($why)+));
        }
    };
}

/// Stops when the HIR that `step` gives is broken.
pub fn assert_hir(m: &hir::Module, step: &str) {
    if cfg!(debug_assertions) {
        if let Err(why) = hir(m) {
            panic!("broken HIR after `{step}`: {why}\n{}", crate::show::hir(m));
        }
    }
}

/// Stops when the types that `step` gives to the HIR say too much.
pub fn assert_types(m: &mut hir::Module, step: &str) {
    if cfg!(debug_assertions) {
        if let Err(why) = hir_types(m) {
            panic!("broken HIR after `{step}`: {why}\n{}", crate::show::hir(m));
        }
    }
}

/// Stops when the MIR that `step` gives is broken.
pub fn assert_mir(m: &Module, step: &str) {
    if cfg!(debug_assertions) {
        if let Err(why) = mir(m) {
            panic!("broken MIR after `{step}`: {why}\n{}", crate::show::mir(m));
        }
    }
}

// ----- the HIR ------------------------------------------------------------

pub fn hir(m: &hir::Module) -> Check {
    let mut made = vec![0; m.fns.len()];
    for (g, f) in &m.defs {
        must!((g.0 as usize) < m.globals.len(), "def: no global {}", g.0);
        must!((f.0 as usize) < m.fns.len(), "def: no function {}", f.0);
        made[f.0 as usize] += 1;
    }
    for f in m.types.iter().filter_map(|t| t.rule) {
        must!((f.0 as usize) < m.fns.len(), "a type: no function {}", f.0);
        made[f.0 as usize] += 1;
    }
    globals(&m.globals, m.fns.len())?;
    let code = |c: &hir::Code, what: String, made: &mut Vec<u32>| {
        let mut s = Scope { m, locals: &c.locals, group: &[], has: vec![false; c.locals.len()], loops: 0, made };
        s.expr(&c.body).map_err(|why| format!("{what}: {why}"))
    };
    for (i, c) in m.top.iter().enumerate() {
        code(c, format!("line {i}"), &mut made)?;
    }
    for (name, c) in &m.tests {
        code(c, format!("test {name:?}"), &mut made)?;
    }
    for (i, f) in m.fns.iter().enumerate() {
        function(m, FnId(i as u32), f, &mut made).map_err(|why| format!("fn#{i}: {why}"))?;
    }
    for (i, n) in made.iter().enumerate() {
        must!(*n == 1, "fn#{i} is made at {n} places");
    }
    let since = since(&m.globals, |i, has| {
        let c = m.top.get(i)?;
        c.body.each_global(has);
        Some(())
    });
    let mut lines = m.top.iter().enumerate().chain(m.tests.iter().map(|t| (TESTS, &t.1)));
    m.defs.iter().try_for_each(|(_, f)| sure_in(m, &since, 0, *f))?;
    lines.try_for_each(|(line, c)| sure(m, &since, line, &c.body))
}

/// Are the types of `m` still right when they are found again? (It puts the
/// right ones.)
pub fn hir_types(m: &mut hir::Module) -> Check {
    must!(!types::module(m), "the types are not those of its code");
    Ok(())
}

/// The number of the line that comes after them all: the tests run there.
pub const TESTS: usize = usize::MAX - 1;

/// The first line where each name of the program surely has a value.
/// `gives(i, has)` calls `has` on those that the line `i` gives.
fn since(globals: &[hir::Global], mut gives: impl FnMut(usize, &mut dyn FnMut(GlobalId)) -> Option<()>) -> Vec<usize> {
    let mut since: Vec<usize> = globals.iter().map(|g| if g.before { 0 } else { usize::MAX }).collect();
    let mut line = 0;
    while gives(line, &mut |g| since[g.0 as usize] = since[g.0 as usize].min(line + 1)).is_some() {
        line += 1;
    }
    since
}

/// Do the names that `e` says to have a value have one in this line?
fn sure(m: &hir::Module, since: &[usize], line: usize, e: &Expr) -> Check {
    match e.kind {
        Kind::Global(g, true) => {
            must!(since[g.0 as usize] <= line, "`{}` may not have a value yet", m.globals[g.0 as usize].stored);
        }
        Kind::Closure(f) => sure_in(m, since, line, f)?,
        _ => {}
    }
    let mut ok = Ok(());
    e.each(&mut |x| {
        if ok.is_ok() {
            ok = sure(m, since, line, x);
        }
    });
    ok
}

/// The same in a function that this line makes.
fn sure_in(m: &hir::Module, since: &[usize], line: usize, f: FnId) -> Check {
    let f = &m.fns[f.0 as usize];
    let code = f.clauses.iter().flat_map(|c| c.guard.iter().chain([&c.body]));
    f.defaults.iter().chain(code).try_for_each(|e| sure(m, since, line, e))
}

fn globals(globals: &[hir::Global], fns: usize) -> Check {
    let mut seen = HashSet::new();
    for g in globals {
        must!(seen.insert(g.stored), "two globals named {}", g.stored);
        if let hir::Is::Fn(f) = g.is {
            must!((f.0 as usize) < fns, "global {}: no function {}", g.stored, f.0);
        }
    }
    Ok(())
}

fn function(m: &hir::Module, id: FnId, f: &hir::Function, made: &mut Vec<u32>) -> Check {
    let arity = f.arity as usize;
    must!(f.locals.len() >= arity, "a parameter without its name");
    must!(!f.clauses.is_empty(), "no definition");
    must!(f.defaults.is_empty() || f.clauses.len() == 1, "default values with several definitions");
    must!(f.defaults.len() <= arity, "more default values than parameters");
    must!(f.group.is_empty() || f.group.contains(&id), "not in its own group");
    for g in &f.group {
        let other = m.fns.get(g.0 as usize).ok_or("a group with an unknown function")?;
        must!(other.group == f.group, "fn#{} is not in the same group", g.0);
        must!(
            other.captures.iter().map(|c| c.0).eq(f.captures.iter().map(|c| c.0)),
            "fn#{} of its group does not take the same values",
            g.0
        );
    }
    let mut has = vec![false; f.locals.len()];
    has[..arity].fill(true);
    for (_, l) in &f.captures {
        must!(has.get(l.0 as usize) == Some(&false), "the captured name #{} is not a new one", l.0);
        has[l.0 as usize] = true;
    }
    for (i, value) in f.defaults.iter().enumerate() {
        // A default value sees the parameters before its own.
        let mut has = has.clone();
        has[arity - f.defaults.len() + i..arity].fill(false);
        for p in f.clauses[0].params.iter().take(arity - f.defaults.len()) {
            p.each_name(&mut |l| has[l.0 as usize] = true);
        }
        Scope { m, locals: &f.locals, group: &f.group, has, loops: 0, made }.expr(value)?;
    }
    for c in &f.clauses {
        must!(c.params.len() == arity, "a definition with {} parameters instead of {arity}", c.params.len());
        let mut s = Scope { m, locals: &f.locals, group: &f.group, has: has.clone(), loops: 0, made };
        for (i, p) in c.params.iter().enumerate() {
            // A plain name is the parameter itself.
            match p {
                Pat::Bind(l) if (l.0 as usize) < arity => must!(l.0 as usize == i, "the parameter {i} is named #{}", l.0),
                p => s.pat(p, true)?,
            }
        }
        c.guard.iter().try_for_each(|g| s.expr(g))?;
        s.expr(&c.body)?;
    }
    Ok(())
}

/// The names of a function or of a line, as its code is read.
struct Scope<'a> {
    m: &'a hir::Module,
    locals: &'a [hir::Local],
    group: &'a [FnId],
    /// The local names with a value.
    has: Vec<bool>,
    loops: u32,
    /// How many closures of each function are written.
    made: &'a mut Vec<u32>,
}

impl Scope<'_> {
    /// `new`: its names did not have a value (otherwise they may).
    fn pat(&mut self, p: &Pat, new: bool) -> Check {
        let mut names = Vec::new();
        p.each_name(&mut |l| names.push(l));
        for (i, l) in names.iter().enumerate() {
            must!((l.0 as usize) < self.has.len(), "no local name #{}", l.0);
            must!(!names[..i].contains(l), "a pattern gives #{} twice", l.0);
            must!(!new || !self.has[l.0 as usize], "a pattern gives #{} again", l.0);
        }
        self.shape(p)?;
        names.iter().for_each(|l| self.has[l.0 as usize] = true);
        Ok(())
    }

    fn shape(&self, p: &Pat) -> Check {
        match p {
            Pat::Any | Pat::Bind(_) | Pat::Const(_) | Pat::Range(..) => Ok(()),
            Pat::Prefix(_, p) => self.shape(p),
            Pat::Ctor(_, ps) | Pat::List(ps, _) => ps.iter().try_for_each(|p| self.shape(p)),
            Pat::Record(fs) => fs.iter().try_for_each(|(_, p)| self.shape(p)),
            Pat::Or(ps) => {
                let mut names = false;
                p.each_name(&mut |_| names = true);
                must!(!names, "a pattern with `|` gives a name");
                must!(!ps.is_empty(), "an empty pattern with `|`");
                ps.iter().try_for_each(|p| self.shape(p))
            }
        }
    }

    fn read(&self, l: LocalId) -> Check {
        must!((l.0 as usize) < self.has.len(), "no local name #{}", l.0);
        must!(self.has[l.0 as usize], "#{} is read before it has a value", l.0);
        Ok(())
    }

    fn global(&self, g: GlobalId) -> Check {
        must!((g.0 as usize) < self.m.globals.len(), "no global {}", g.0);
        Ok(())
    }

    fn name(&mut self, n: &hir::Name) -> Check {
        must!(matches!(n.func.kind, Kind::Local(_) | Kind::Sibling(_) | Kind::Global(..)), "the function of `.{}` is not a name", n.field);
        self.expr(&n.func)
    }

    fn exprs<'e>(&mut self, es: impl IntoIterator<Item = &'e Expr>) -> Check {
        es.into_iter().try_for_each(|e| self.expr(e))
    }

    /// The code `f` reads may run or not: its names stay its own.
    fn maybe(&mut self, f: impl FnOnce(&mut Self) -> Check) -> Check {
        let has = self.has.clone();
        f(self)?;
        self.has = has;
        Ok(())
    }

    fn expr(&mut self, e: &Expr) -> Check {
        match &e.kind {
            Kind::Const(_) => Ok(()),
            Kind::Local(l) => self.read(*l),
            Kind::Sibling(f) => {
                must!(self.group.contains(f), "fn#{} is not in the group", f.0);
                Ok(())
            }
            Kind::Global(g, _) => self.global(*g),
            Kind::Closure(f) => {
                let m = self.m;
                let f = m.fns.get(f.0 as usize).ok_or_else(|| format!("no function {}", f.0)).inspect(|_| self.made[f.0 as usize] += 1)?;
                f.captures.iter().try_for_each(|c| match c.0 {
                    Taken::Local(l) => self.read(l),
                    Taken::Sibling(g) => {
                        must!(self.group.contains(&g), "takes fn#{}, not in the group", g.0);
                        Ok(())
                    }
                })
            }
            Kind::Unary(_, x) | Kind::Try(x) | Kind::Return(x) => self.expr(x),
            Kind::Binary(BinOp::And | BinOp::Or, a, b, _) => {
                self.expr(a)?;
                self.maybe(|s| s.expr(b))
            }
            Kind::Binary(_, a, b, _) | Kind::Range(a, b) | Kind::Index(a, b) => self.exprs([&**a, b]),
            Kind::Call(f, xs) => {
                self.expr(f)?;
                self.exprs(xs)
            }
            Kind::Method(x, n, xs) => {
                self.expr(x)?;
                self.name(n)?;
                self.exprs(xs)
            }
            Kind::Field(x, n) => {
                self.expr(x)?;
                self.name(n)
            }
            Kind::List(items) => items.iter().try_for_each(|i| match i {
                Item::One(x) | Item::Spread(x) => self.expr(x),
            }),
            Kind::Record(fs) => fs.iter().try_for_each(|(_, x)| self.expr(x)),
            Kind::Text(xs) | Kind::Block(xs) => self.exprs(xs),
            Kind::If(c, a, b) => {
                self.expr(c)?;
                self.maybe(|s| s.expr(a))?;
                self.maybe(|s| s.expr(b))
            }
            Kind::Match(x, arms) => {
                self.expr(x)?;
                arms.iter().try_for_each(|a| {
                    self.maybe(|s| {
                        s.pat(&a.pat, true)?;
                        a.guard.iter().try_for_each(|g| s.expr(g))?;
                        s.expr(&a.body)
                    })
                })
            }
            Kind::New(l, x) => {
                self.expr(x)?;
                must!((l.0 as usize) < self.locals.len(), "no local name #{}", l.0);
                must!(!self.has[l.0 as usize], "#{} is new but has a value", l.0);
                self.has[l.0 as usize] = true;
                Ok(())
            }
            Kind::Set(l, x) => {
                self.expr(x)?;
                self.read(*l)
            }
            Kind::SetGlobal(g, x) => {
                self.global(*g)?;
                self.expr(x)
            }
            Kind::Take(p, x, _) => {
                self.expr(x)?;
                self.pat(p, false)
            }
            Kind::For { pats, items, body, after, .. } => {
                must!(!pats.is_empty(), "a `for` without a name");
                self.expr(items)?;
                self.maybe(|s| {
                    pats.iter().try_for_each(|p| s.pat(p, true))?;
                    s.loops += 1;
                    let ok = s.expr(body);
                    s.loops -= 1;
                    ok
                })?;
                self.maybe(|s| s.exprs(after))
            }
            Kind::Promise(p) => {
                self.expr(&p.cond)?;
                p.shown.iter().try_for_each(|(_, x)| self.maybe(|s| s.expr(x)))
            }
            Kind::Ensured(e) => {
                self.maybe(|s| s.expr(&e.body))?;
                self.maybe(|s| {
                    must!(!s.has[e.result.0 as usize], "the result has a value before the end");
                    s.has[e.result.0 as usize] = true;
                    s.exprs(&e.checks)
                })
            }
            Kind::While(c, body, after) => self.maybe(|s| {
                s.expr(c)?;
                s.loops += 1;
                let ok = s.expr(body);
                s.loops -= 1;
                ok?;
                s.exprs(after)
            }),
            Kind::Break | Kind::Continue => {
                must!(self.loops > 0, "`break` or `continue` outside of a loop");
                Ok(())
            }
            Kind::Change { from, path, value, op } => {
                must!(matches!(from.kind, Kind::Local(_) | Kind::Global(..)), "a change of something else than a name");
                must!(!path.is_empty(), "a change of no part");
                must!(!matches!(op, Some((BinOp::And | BinOp::Or, _))), "a change with `and` or `or`");
                self.expr(from)?;
                for s in path {
                    if let Step::Index(i, ..) = s {
                        self.expr(i)?;
                    }
                }
                self.expr(value)
            }
        }
    }
}

// ----- the MIR ------------------------------------------------------------

pub fn mir(m: &Module) -> Check {
    globals(&m.globals, m.bodies.len())?;
    for (g, f) in &m.defs {
        must!((g.0 as usize) < m.globals.len() && (f.0 as usize) < m.bodies.len(), "a def without its name or its function");
    }
    for (i, b) in m.each_body().enumerate() {
        shape(m, b).map_err(|why| match i.checked_sub(m.bodies.len()) {
            None => format!("fn#{i}: {why}"),
            Some(i) => format!("line or test {i}: {why}"),
        })?;
    }
    let around = Around::new(m);
    for (i, b) in m.bodies.iter().enumerate() {
        must!(b.def.is_some(), "fn#{i}: no definition");
        must!(b.group.is_empty() || b.group.contains(&FnId(i as u32)), "fn#{i}: not in its own group");
        around.body(b, around.lines[i]).map_err(|why| format!("fn#{i}: {why}"))?;
    }
    for (i, b) in m.top.iter().enumerate() {
        must!(b.def.is_none() && b.starts.len() == 1 && b.arity() == 0, "line {i}: it is a function");
        around.body(b, i).map_err(|why| format!("line {i}: {why}"))?;
    }
    for (name, b) in &m.tests {
        must!(b.def.is_none() && b.starts.len() == 1 && b.arity() == 0, "test {name:?}: it is a function");
        around.body(b, TESTS).map_err(|why| format!("test {name:?}: {why}"))?;
    }
    Ok(())
}

/// Where each value is computed: its block, and its place there.
type Defs = Vec<Option<(Block, usize)>>;
/// `Body::sources`.
type Sources = [Vec<(Block, usize)>];

/// What the module around a body says about it.
pub struct Around<'a> {
    m: &'a Module,
    arities: Vec<(u32, u32)>,
    /// See [`since`].
    since: Vec<usize>,
    /// The first line that makes each function (0 at the top level).
    pub lines: Vec<usize>,
}

impl<'a> Around<'a> {
    /// `m` was right before the bodies changed.
    pub fn new(m: &'a Module) -> Around<'a> {
        let since = since(&m.globals, |i, has| {
            let b = m.top.get(i)?;
            always_set(b, (0..m.globals.len() as u32).map(GlobalId)).into_iter().for_each(has);
            Some(())
        });
        let mut lines = vec![usize::MAX; m.bodies.len()];
        let made = |b: &Body, line: usize| {
            let ops = b.blocks.iter().flat_map(|b| &b.insts).map(|i| &i.op);
            let of = |op: &Op| if let Op::Closure(f, _) = op { Some((*f, line)) } else { None };
            ops.filter_map(of).collect::<Vec<_>>()
        };
        let rules = m.types.iter().filter_map(|t| t.rule);
        let mut todo: Vec<(FnId, usize)> = m.defs.iter().map(|d| d.1).chain(rules).map(|f| (f, 0)).collect();
        todo.extend(m.top.iter().enumerate().flat_map(|(i, b)| made(b, i)));
        todo.extend(m.tests.iter().flat_map(|t| made(&t.1, TESTS)));
        while let Some((f, line)) = todo.pop() {
            if line < lines[f.0 as usize] {
                lines[f.0 as usize] = line;
                todo.extend(made(&m.bodies[f.0 as usize], line));
            }
        }
        Around { m, arities: m.arities(), since, lines }
    }

    /// One body of the module, or what it becomes; `line`: the first line
    /// that may run it ([`TESTS`] for a test).
    pub fn body(&self, b: &Body, line: usize) -> Check {
        shape(self.m, b)?;
        let facts = Facts { globals: &self.m.globals, arities: &self.arities };
        flow(facts, b, &|g| self.since[g.0 as usize] <= line)
    }
}

/// The names of the program that surely have a value after the line `b`: all
/// of them if it always fails, since nothing runs after it.
fn always_set(b: &Body, all: impl Iterator<Item = GlobalId>) -> Vec<GlobalId> {
    let above = above(b, &b.order(), &b.sources());
    let ends: Vec<usize> = (0..b.blocks.len()).filter(|i| matches!(b.blocks[*i].end, End::Return(_))).collect();
    if ends.is_empty() {
        return all.collect();
    }
    let mut out = Vec::new();
    for (at, block) in b.blocks.iter().enumerate() {
        let sets = block.insts.iter().filter_map(|i| if let Op::SetGlobal(g, _) = i.op { Some(g) } else { None });
        if ends.iter().all(|end| dominates(&above, Block(at as u32), Block(*end as u32))) {
            out.extend(sets);
        }
    }
    out
}

/// The numbers of `b`: each one is in its place and means something in `m`.
fn shape(m: &Module, b: &Body) -> Check {
    must!(!b.blocks.is_empty(), "no block");
    must!(b.starts.first() == Some(&Block(0)), "the first start is not b0");
    let arity = b.arity();
    for (i, s) in b.starts.iter().enumerate() {
        let data = b.blocks.get(s.0 as usize).ok_or("a start in no block")?;
        must!(i <= arity && data.params.len() == arity - i, "the start {i} does not have {i} parameters less");
    }

    // The ids, the numbers of arguments, one place for each value.
    let mut defs: Defs = vec![None; b.vals.len()];
    for (at, block) in b.blocks.iter().enumerate() {
        let at = Block(at as u32);
        let outs = block.insts.iter().enumerate().map(|(i, inst)| (i + 1, inst.out));
        for (i, v) in block.params.iter().map(|v| (0, *v)).chain(outs) {
            let def = defs.get_mut(v.0 as usize).ok_or_else(|| format!("no value v{}", v.0))?;
            must!(def.is_none(), "v{} is computed twice", v.0);
            *def = Some((at, i));
        }
        for (i, g) in block.end.gotos().into_iter().enumerate() {
            let to = b.blocks.get(g.to.0 as usize).ok_or_else(|| format!("b{}: a jump to no block", at.0))?;
            let given = g.args.len() + block.end.given(i);
            must!(given == to.params.len(), "b{} gives {given} values to b{}, which has {} parameters", at.0, g.to.0, to.params.len());
        }
        for inst in &block.insts {
            ids(m, b, &inst.op).map_err(|why| format!("b{}, v{}: {why}", at.0, inst.out.0))?;
        }
        if let End::TailCall { f, args, span, .. } = &block.end {
            must!(b.def.is_some(), "a tail call outside of a function");
            callee(m, b, f, args.len()).map_err(|why| format!("b{}: {why}", at.0))?;
            must!(*span != Span::default(), "b{}: the tail call has no place", at.0);
        }
        if let End::Fail(why, _, span) = &block.end {
            must!(*span != Span::default(), "b{}: the error {why:?} has no place", at.0);
        }
    }
    let order = b.order();
    must!(order.len() == b.blocks.len(), "{} blocks that nothing reaches", b.blocks.len() - order.len());
    Ok(())
}

/// What goes through `b`, whose numbers are right. `sure`: the names of the
/// program with a value.
fn flow(facts: Facts, b: &Body, sure: &dyn Fn(GlobalId) -> bool) -> Check {
    // A value is read only where it is surely computed.
    let mut defs: Defs = vec![None; b.vals.len()];
    for (at, block) in b.blocks.iter().enumerate() {
        let at = Block(at as u32);
        block.params.iter().for_each(|v| defs[v.0 as usize] = Some((at, 0)));
        block.insts.iter().enumerate().for_each(|(i, inst)| defs[inst.out.0 as usize] = Some((at, i + 1)));
    }
    let order = b.order();
    let sources = b.sources();
    let above = above(b, &order, &sources);
    for (at, block) in b.blocks.iter().enumerate() {
        let at = Block(at as u32);
        let see = |v: Val, i: usize| {
            let Some(Some((from, place))) = defs.get(v.0 as usize) else { return Err(format!("b{} reads v{}, never computed", at.0, v.0)) };
            let ok = if *from == at { *place < i } else { dominates(&above, *from, at) };
            must!(ok, "b{} reads v{} where it may not be computed", at.0, v.0);
            Ok(())
        };
        for (i, inst) in block.insts.iter().enumerate() {
            inst.op.reads().into_iter().try_for_each(|v| see(v, i + 1))?;
            guarded(b, &defs, &above, &sources, at, &inst.op, sure).map_err(|why| format!("b{}, v{}: {why}", at.0, inst.out.0))?;
            if inst.op.effect(|v| b.ty(v)) >= Effect::Fails {
                let none = Span::default();
                must!(inst.span.0 != none && inst.span.1 != none, "b{}, v{}: it can fail and has no place", at.0, inst.out.0);
            }
        }
        block.end.reads().into_iter().try_for_each(|v| see(v, usize::MAX))?;
        if let End::If(c, .., span) = &block.end {
            must!(*span != Span::default() || types::only(b.ty(*c), BOOL), "b{}: the condition v{} has no place", at.0, c.0);
        }
        kinds(b, block).map_err(|why| format!("b{}: {why}", at.0))?;
    }

    // The types say only what is certain.
    for (i, (v, t)) in b.vals.iter().zip(types::infer(facts, b)).enumerate() {
        must!(v.ty.join(&t) == v.ty, "v{i} is said to be {:?}, and may be {t:?}", v.ty);
    }
    Ok(())
}

/// What is not checked when the program runs is surely of the right kind.
fn kinds(b: &Body, block: &BlockData) -> Check {
    let is = |v: &Val, kinds, name: &str| {
        // (`Never`: this code never runs.)
        let t = b.ty(*v);
        must!(*t == Ty::Never || types::only(t, kinds), "v{} may not be {name}: {t:?}", v.0);
        Ok(())
    };
    for i in &block.insts {
        match &i.op {
            Op::Append(l, ..) | Op::Sized(l) => is(l, LIST, "a list")?,
            Op::With(r, _) | Op::Merge(r, _) => is(r, RECORD, "a record")?,
            _ => {}
        }
    }
    if let End::Next { list, at, .. } = &block.end {
        is(list, LIST, "a list")?;
        is(at, INT, "a whole number")?;
    }
    Ok(())
}

fn callee(m: &Module, b: &Body, f: &Callee, args: usize) -> Check {
    let id = match f {
        Callee::Val(_) => return Ok(()),
        Callee::Native(n) => {
            let is = |g: &hir::Global| if let hir::Is::Native(n) = g.is { Some(n) } else { None };
            let f = m.globals.iter().filter_map(is).find(|f| f.at == *n);
            let f = f.ok_or_else(|| format!("no function of the language {n}"))?;
            must!((f.min as usize..=f.max as usize).contains(&args), "calls the function of the language {n} with {args} arguments");
            return Ok(());
        }
        Callee::Sibling(id) => {
            must!(b.group.contains(id), "calls fn#{}, not in the group", id.0);
            id
        }
        Callee::Fn(id) => id,
    };
    let to = m.bodies.get(id.0 as usize).ok_or_else(|| format!("no function {}", id.0))?;
    must!(args <= to.arity() && args + to.starts.len() > to.arity(), "calls fn#{} with {args} arguments", id.0);
    must!(matches!(f, Callee::Sibling(_)) || to.captures.is_empty(), "calls fn#{} without the values it takes", id.0);
    Ok(())
}

fn ids(m: &Module, b: &Body, op: &Op) -> Check {
    match op {
        Op::Captured(i) => must!((*i as usize) < b.captures.len(), "no captured value {i}"),
        Op::Sibling(f) => must!(b.group.contains(f), "fn#{} is not in the group", f.0),
        Op::Global(g, _) | Op::Defined(g) | Op::SetGlobal(g, _) => must!((g.0 as usize) < m.globals.len(), "no global {}", g.0),
        Op::Closure(f, vs) => {
            let f = m.bodies.get(f.0 as usize).ok_or_else(|| format!("no function {}", f.0))?;
            must!(f.captures.len() == vs.len(), "a closure that takes {} values instead of {}", vs.len(), f.captures.len());
        }
        Op::Binary(op, ..) => must!(!matches!(op, BinOp::And | BinOp::Or), "`{}` is a jump", op.symbol()),
        Op::Record(fs) => {
            must!(fs.iter().enumerate().all(|(i, f)| fs[..i].iter().all(|g| f.0 != g.0)), "a record with a field twice");
        }
        Op::Call(f, args) => callee(m, b, f, args.len())?,
        Op::Change { path, op, .. } => {
            must!(!path.is_empty(), "a change of no part");
            must!(!matches!(op, Some((BinOp::And | BinOp::Or, _))), "a change with `and` or `or`");
        }
        _ => {}
    }
    Ok(())
}

/// For each block, the last other one that every way to it goes through; none
/// for a start, or a block that several starts reach on their own ways.
fn above(b: &Body, order: &[Block], sources: &Sources) -> Vec<Option<Block>> {
    let mut rank = vec![0; b.blocks.len()];
    order.iter().enumerate().for_each(|(i, b)| rank[b.0 as usize] = i);
    // (`None`: not known yet; `Some(None)`: nothing above.)
    let mut above: Vec<Option<Option<Block>>> = vec![None; b.blocks.len()];
    let mut changed = true;
    while changed {
        changed = false;
        for &at in order {
            let mut new: Option<Option<Block>> = b.starts.contains(&at).then_some(None);
            for (from, _) in &sources[at.0 as usize] {
                if above[from.0 as usize].is_none() {
                    continue;
                }
                new = Some(match new {
                    None => Some(*from),
                    Some(old) => meet(&above, &rank, old, *from),
                });
            }
            if new.is_some() && above[at.0 as usize] != new {
                above[at.0 as usize] = new;
                changed = true;
            }
        }
    }
    above.into_iter().map(Option::flatten).collect()
}

/// The last block above both (each block is above itself).
fn meet(above: &[Option<Option<Block>>], rank: &[usize], a: Option<Block>, b: Block) -> Option<Block> {
    let up = |x: Block| above[x.0 as usize].flatten();
    let (mut a, mut b) = (a?, b);
    while a != b {
        if rank[a.0 as usize] > rank[b.0 as usize] {
            a = up(a)?;
        } else {
            b = up(b)?;
        }
    }
    Some(a)
}

fn dominates(above: &[Option<Block>], a: Block, mut b: Block) -> bool {
    while a != b {
        match above[b.0 as usize] {
            Some(up) => b = up,
            None => return false,
        }
    }
    true
}

/// A part of a value is read only after a test that says it exists; and a
/// name of the program said to have a value has one.
fn guarded(
    b: &Body,
    defs: &Defs,
    above: &[Option<Block>],
    sources: &Sources,
    at: Block,
    op: &Op,
    sure: &dyn Fn(GlobalId) -> bool,
) -> Check {
    let missing = match op {
        Op::Part(v, i) | Op::Rest(v, i) => format!("v{} has a part {i}", v.0),
        Op::Field(v, k) => format!("v{} has a part {k}", v.0),
        Op::Global(g, true) if !sure(*g) => format!("the global {} has a value", g.0),
        _ => return Ok(()),
    };
    let enough = |question: &Op| match (op, question) {
        (Op::Part(v, i), Op::Test(x, Test::Ctor(_, n) | Test::List { n, .. })) => v == x && i < n,
        (Op::Part(v, i), Op::Test(x, Test::Good)) => v == x && *i == 0,
        (Op::Rest(v, i), Op::Test(x, Test::List { n, .. })) => v == x && i <= n,
        (Op::Rest(v, i), Op::Test(x, Test::Starts(t))) => v == x && t.is_char_boundary(*i as usize),
        (Op::Field(v, k), Op::Test(x, Test::Key(f) | Test::Field(f))) => v == x && k == f,
        (Op::Global(g, _), Op::Defined(f)) => g == f,
        _ => false,
    };
    // Going up: the block on the `yes` side of this question.
    let mut to = at;
    loop {
        let Some(up) = above[to.0 as usize] else { return Err(format!("nothing says that {missing}")) };
        if let End::If(c, yes, no, _) = &b.block(up).end {
            let asked = defs[c.0 as usize].and_then(|(from, i)| b.block(from).insts.get(i.checked_sub(1)?));
            let only = sources[to.0 as usize].len() == 1;
            if yes.to == to && no.to != to && only && asked.is_some_and(|i| enough(&i.op)) {
                return Ok(());
            }
        }
        to = up;
    }
}

// ----- a pass ---------------------------------------------------------------

/// What a pass never does to `before`: lose, change or move what can fail or
/// act. An operation that can fail either stays as it is, with its place, or
/// is replaced by the constant that it always gives. The values still have
/// their numbers: `Body::tidy` comes after.
pub fn kept(before: &Body, after: &Body) -> Check {
    let risky = |b: &Body, op: &Op| op.effect(|v| b.ty(v)) >= Effect::Fails;
    let mut places: HashMap<Val, (usize, usize)> = HashMap::new();
    for (at, block) in after.blocks.iter().enumerate() {
        places.extend(block.insts.iter().enumerate().map(|(i, inst)| (inst.out, (at, i))));
    }
    let mut seen = HashSet::new();
    for block in &before.blocks {
        let mut last = None;
        for old in block.insts.iter().filter(|i| risky(before, &i.op)) {
            let v = old.out.0;
            let Some(&(at, i)) = places.get(&old.out) else { return Err(format!("v{v} can fail or act, and is gone")) };
            let new = &after.blocks[at].insts[i];
            seen.insert(old.out);
            if matches!(new.op, Op::Const(_)) && !matches!(old.op, Op::Const(_)) {
                must!(old.op.effect(|v| before.ty(v)) < Effect::Acts, "v{v} acts, and became a constant");
                continue;
            }
            must!(discriminant(&new.op) == discriminant(&old.op), "v{v} can fail or act, and is something else");
            must!(new.span == old.span, "v{v} can fail or act, and has another place");
            must!(last.is_none_or(|(b, n)| b == at && n < i), "v{v} can fail or act, and moved");
            last = Some((at, i));
        }
    }
    for i in after.blocks.iter().flat_map(|b| &b.insts).filter(|i| risky(after, &i.op)) {
        must!(seen.contains(&i.out), "v{} can fail or act, and is new", i.out.0);
    }
    must!(ways_out(before) == ways_out(after), "a way out of the function is lost, or new");

    // A condition that may not be true or false is still asked. (Its value may
    // have become another one, which surely is: `copies`.)
    let conditions = |b: &Body| -> Vec<(Val, Span)> {
        b.blocks.iter().filter_map(|b| if let End::If(c, .., span) = b.end { Some((c, span)) } else { None }).collect()
    };
    let asked = conditions(after);
    for (c, span) in conditions(before).into_iter().filter(|(c, _)| !types::only(before.ty(*c), BOOL)) {
        must!(asked.iter().any(|a| a.1 == span), "the condition v{} may fail, and is gone", c.0);
    }
    Ok(())
}

/// The ends of the blocks where the function ends, with the places of their errors.
fn ways_out(b: &Body) -> Vec<(u8, Span)> {
    let of = |b: &BlockData| match &b.end {
        End::Return(_) => Some((0, Span::default())),
        End::TailCall { span, .. } => Some((1, *span)),
        End::Fail(.., span) => Some((2, *span)),
        End::Goto(_) | End::If(..) | End::Next { .. } => None,
    };
    let mut out: Vec<(u8, Span)> = b.blocks.iter().filter_map(of).collect();
    out.sort_by_key(|(n, s)| (*n, s.file, s.start, s.end));
    out
}
