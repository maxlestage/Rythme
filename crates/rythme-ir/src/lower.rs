//! HIR → MIR. A name is the last value it got: where two ways meet, the
//! names that one of them changed come as parameters of the block.

use crate::hir::{self, Arm, Const, Expr, Item, Kind, LocalId, Name, Pat, Step, Taken};
use crate::mir::*;
use crate::syntax::{BinOp, Span, Ty, UnOp};
use crate::types::{self, Facts};

pub fn module(m: &hir::Module) -> Module {
    let arities: Vec<(u32, u32)> = m.fns.iter().map(|f| f.arities()).collect();
    let facts = Facts { globals: &m.globals, arities: &arities };
    Module {
        bodies: m.fns.iter().map(|f| function(m, facts, f)).collect(),
        globals: m.globals.clone(),
        defs: m.defs.clone(),
        top: m.top.iter().map(|c| code(m, facts, c, Place::Line(c.span))).collect(),
        types: m.types.clone(),
        tests: m.tests.iter().map(|(name, c)| (name.clone(), code(m, facts, c, Place::Test))).collect(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Function,
    /// A line of the file: `?` has nowhere to go (its place in the text).
    Line(Span),
    Test,
}

struct Lower<'a> {
    m: &'a hir::Module,
    b: Body,
    /// The block being written.
    at: Block,
    /// The value of each local name now.
    now: Vec<Option<Val>>,
    locals: &'a [hir::Local],
    place: Place,
    loops: Vec<Loop>,
    /// With an `ensures`: where the result goes to be checked.
    finish: Option<Block>,
}

/// Where two ways meet: `names` come as parameters, then the result.
struct Join {
    to: Block,
    names: Vec<LocalId>,
    before: Vec<Option<Val>>,
}

/// Where a pattern that does not match goes: `names` come as parameters.
struct Miss {
    to: Block,
    names: Vec<LocalId>,
}

/// A loop being written: what `break` and `continue` need.
struct Loop {
    head: Block,
    done: Block,
    /// The names that change in the loop: parameters of `head`, and of `done`
    /// if there is a `break`.
    names: Vec<LocalId>,
    /// The next position of a `for`.
    next: Option<Val>,
    span: Span,
}

fn function(m: &hir::Module, facts: Facts, f: &hir::Function) -> Body {
    let mut l = Lower::new(m, &f.locals, Place::Function);
    l.b.def = Some(f.def.clone());
    l.b.group = f.group.clone();
    l.b.captures = f.captures.iter().map(|c| f.locals[c.1 .0 as usize].ty.clone()).collect();
    l.start(f, 0);
    for clause in &f.clauses {
        let miss = l.miss(clause.guard.as_ref());
        for (i, p) in clause.params.iter().enumerate() {
            l.pat(p, l.now[i].expect("a parameter"), &miss, f.span);
        }
        let before = l.now.clone();
        if let Some(g) = &clause.guard {
            l.guard(g, &miss);
        }
        l.tail(&clause.body);
        l.take_up(miss, before);
    }
    l.no_clause(f, 0);
    // A call with fewer arguments computes the others, then goes on as if
    // they were given.
    for less in 1..=f.defaults.len() {
        l.now.fill(None);
        let start = l.start(f, less);
        l.b.starts.push(start);
        let miss = l.miss(None);
        let given = f.arity as usize - less;
        for p in f.clauses.iter().flat_map(|c| c.params[..given].iter().enumerate()) {
            l.pat(p.1, l.now[p.0].expect("a parameter"), &miss, f.span);
        }
        for (i, value) in f.defaults[f.defaults.len() - less..].iter().enumerate() {
            let v = l.expr(value);
            l.set(LocalId((given + i) as u32), v);
        }
        let args = (0..f.arity as usize).map(|i| l.now[i].expect("a parameter")).collect();
        l.end(End::Goto(Goto { to: Block(0), args }));
        l.at = miss.to;
        l.no_clause(f, less);
    }
    l.finish(facts)
}

fn code(m: &hir::Module, facts: Facts, c: &hir::Code, place: Place) -> Body {
    let mut l = Lower::new(m, &c.locals, place);
    l.block(vec![]);
    l.tail(&c.body);
    l.finish(facts)
}

fn go(to: Block) -> Goto {
    Goto { to, args: vec![] }
}

/// Is there a `break` of the loop whose body is `e`?
fn breaks(e: &Expr) -> bool {
    match &e.kind {
        Kind::Break => true,
        // (Inside, only the body belongs to the other loop.)
        Kind::For { items: x, .. } | Kind::While(x, ..) => breaks(x),
        _ => {
            let mut found = false;
            e.each(&mut |x| found |= breaks(x));
            found
        }
    }
}

/// Does running `e` give a new value to a local name?
fn sets(e: &Expr) -> bool {
    let mut found = false;
    e.each_set(&mut |_| found = true);
    found
}

/// The text of a value of this type is short.
fn short(t: &Ty) -> bool {
    types::only(t, crate::syntax::BOOL | crate::syntax::FLOAT | crate::syntax::UNIT)
}

impl<'a> Lower<'a> {
    fn new(m: &'a hir::Module, locals: &'a [hir::Local], place: Place) -> Lower<'a> {
        let b = Body { def: None, group: vec![], captures: vec![], starts: vec![Block(0)], blocks: vec![], vals: vec![] };
        Lower { m, b, at: Block(0), now: vec![None; locals.len()], locals, place, loops: vec![], finish: None }
    }

    fn finish(mut self, facts: Facts) -> Body {
        self.b.tidy();
        types::body(facts, &mut self.b);
        self.b
    }

    /// The start of a call with `less` arguments less.
    fn start(&mut self, f: &hir::Function, less: usize) -> Block {
        let ids = (0..f.arity as usize - less).map(|i| LocalId(i as u32));
        let params: Vec<Val> = ids.clone().map(|l| self.param(l)).collect();
        self.at = self.block(params.clone());
        ids.zip(params).for_each(|(l, v)| self.set(l, v));
        for (i, c) in f.captures.iter().enumerate() {
            let v = self.op(Op::Captured(i as u32), f.span);
            self.set(c.1, v);
        }
        self.at
    }

    fn no_clause(&mut self, f: &hir::Function, less: usize) {
        let args = self.now[..f.arity as usize - less].iter().map(|v| v.expect("a parameter")).collect();
        let args = self.op(Op::List(args), f.span);
        self.end(End::Fail(Why::NoClause, args, f.span));
    }

    // ----- values and blocks -------------------------------------------------

    fn val(&mut self) -> Val {
        self.b.vals.push(ValData { ty: Ty::Never, name: None });
        Val(self.b.vals.len() as u32 - 1)
    }

    /// A new value for the name `l`.
    fn param(&mut self, l: LocalId) -> Val {
        let v = self.val();
        self.b.vals[v.0 as usize].name = self.locals[l.0 as usize].name;
        v
    }

    fn get(&self, l: LocalId) -> Val {
        self.now[l.0 as usize].expect("a name has a value before it is read")
    }

    fn set(&mut self, l: LocalId, v: Val) {
        let name = &mut self.b.vals[v.0 as usize].name;
        *name = name.or(self.locals[l.0 as usize].name);
        self.now[l.0 as usize] = Some(v);
    }

    fn values(&self, names: &[LocalId]) -> Vec<Val> {
        names.iter().map(|l| self.get(*l)).collect()
    }

    fn block(&mut self, params: Vec<Val>) -> Block {
        // (Each block gets its end before the body is done.)
        self.b.blocks.push(BlockData { params, insts: vec![], end: End::Goto(go(Block(u32::MAX))) });
        Block(self.b.blocks.len() as u32 - 1)
    }

    fn end(&mut self, end: End) {
        self.b.blocks[self.at.0 as usize].end = end;
    }

    fn op2(&mut self, op: Op, span: Span, extra: Span) -> Val {
        let out = self.val();
        self.b.blocks[self.at.0 as usize].insts.push(Inst { out, op, span: (span, extra) });
        out
    }

    fn op(&mut self, op: Op, span: Span) -> Val {
        self.op2(op, span, span)
    }

    fn konst(&mut self, c: Const, span: Span) -> Val {
        self.op(Op::Const(c), span)
    }

    /// Two new blocks, for when `c` is true and when it is not.
    fn branch(&mut self, c: Val, span: Span) -> (Block, Block) {
        let (yes, no) = (self.block(vec![]), self.block(vec![]));
        self.end(End::If(c, go(yes), go(no), span));
        (yes, no)
    }

    /// The names with a value now that running one of `es` may change.
    fn changed<'e>(&self, es: impl IntoIterator<Item = &'e Expr>) -> Vec<LocalId> {
        let mut out = Vec::new();
        es.into_iter().for_each(|e| e.each_set(&mut |l| out.push(l)));
        out.sort();
        out.dedup();
        out.retain(|l| self.now[l.0 as usize].is_some());
        out
    }

    fn params(&mut self, names: &[LocalId]) -> Vec<Val> {
        names.iter().map(|l| self.param(*l)).collect()
    }

    /// Where the ways that run `es` will meet.
    fn join<'e>(&mut self, es: impl IntoIterator<Item = &'e Expr>) -> Join {
        let names = self.changed(es);
        let mut params = self.params(&names);
        params.push(self.val());
        Join { to: self.block(params), names, before: self.now.clone() }
    }

    fn leave(&mut self, j: &Join, v: Val) {
        let mut args = self.values(&j.names);
        args.push(v);
        self.end(End::Goto(Goto { to: j.to, args }));
    }

    fn enter(&mut self, j: Join) -> Val {
        self.at = j.to;
        self.now = j.before;
        let params = self.b.block(j.to).params.clone();
        j.names.iter().zip(&params).for_each(|(l, v)| self.now[l.0 as usize] = Some(*v));
        params[j.names.len()]
    }

    /// The code that follows never runs.
    fn dead(&mut self, span: Span) -> Val {
        self.at = self.block(vec![]);
        self.konst(Const::Unit, span)
    }

    // ----- patterns ------------------------------------------------------------

    fn miss(&mut self, guard: Option<&Expr>) -> Miss {
        let names = self.changed(guard);
        let params = self.params(&names);
        Miss { to: self.block(params), names }
    }

    /// Goes on where `miss` leads; the names had the values `before`.
    fn take_up(&mut self, miss: Miss, before: Vec<Option<Val>>) {
        self.at = miss.to;
        self.now = before;
        let params = self.b.block(miss.to).params.clone();
        miss.names.iter().zip(&params).for_each(|(l, v)| self.now[l.0 as usize] = Some(*v));
    }

    fn missed(&self, miss: &Miss) -> Goto {
        Goto { to: miss.to, args: self.values(&miss.names) }
    }

    fn check(&mut self, v: Val, test: Test, miss: &Miss, span: Span) {
        let c = self.op(Op::Test(v, test), span);
        let yes = self.block(vec![]);
        self.end(End::If(c, go(yes), self.missed(miss), span));
        self.at = yes;
    }

    fn guard(&mut self, g: &Expr, miss: &Miss) {
        if !sets(g) {
            let yes = self.block(vec![]);
            // (The names of `miss` are those that the guard changes: none.)
            self.cond(g, yes, miss.to);
            self.at = yes;
            return;
        }
        let c = self.expr(g);
        let yes = self.block(vec![]);
        self.end(End::If(c, go(yes), self.missed(miss), g.span));
        self.at = yes;
    }

    /// Goes on with the names of the pattern when `v` matches.
    fn pat(&mut self, p: &Pat, v: Val, miss: &Miss, span: Span) {
        match p {
            Pat::Any => {}
            Pat::Bind(l) => self.set(*l, v),
            Pat::Const(c) => self.check(v, Test::Same(c.clone()), miss, span),
            Pat::Range(lo, hi) => self.check(v, Test::Between(*lo, *hi), miss, span),
            Pat::Prefix(t, rest) => {
                self.check(v, Test::Starts(t.clone()), miss, span);
                if !matches!(**rest, Pat::Any) {
                    let x = self.op(Op::Rest(v, t.len() as u32), span);
                    self.pat(rest, x, miss, span);
                }
            }
            Pat::Ctor(c, ps) => {
                self.check(v, Test::Ctor(*c, ps.len() as u32), miss, span);
                self.parts(ps, v, miss, span);
            }
            Pat::List(ps, rest) => {
                self.check(v, Test::List { n: ps.len() as u32, more: rest.is_some() }, miss, span);
                self.parts(ps, v, miss, span);
                if let Some(Some(l)) = rest {
                    let x = self.op(Op::Rest(v, ps.len() as u32), span);
                    self.set(*l, x);
                }
            }
            Pat::Record(fields) => {
                self.check(v, Test::Record, miss, span);
                for (k, p) in fields {
                    self.check(v, Test::Key(*k), miss, span);
                    let x = self.op(Op::Field(v, *k), span);
                    self.pat(p, x, miss, span);
                }
            }
            Pat::Or(ps) => {
                let ok = self.block(vec![]);
                for p in ps {
                    let next = Miss { to: self.block(vec![]), names: vec![] };
                    self.pat(p, v, &next, span);
                    self.end(End::Goto(go(ok)));
                    self.at = next.to;
                }
                self.end(End::Goto(self.missed(miss)));
                self.at = ok;
            }
        }
    }

    fn parts(&mut self, ps: &[Pat], v: Val, miss: &Miss, span: Span) {
        for (i, p) in ps.iter().enumerate() {
            if !matches!(p, Pat::Any) {
                let x = self.op(Op::Part(v, i as u32), span);
                self.pat(p, x, miss, span);
            }
        }
    }

    /// `match x ...`: the result to `j`, or it is the one of the function.
    fn arms(&mut self, x: &Expr, arms: &[Arm], j: Option<&Join>, v: Val) {
        for a in arms {
            let miss = self.miss(a.guard.as_ref());
            let before = self.now.clone();
            self.pat(&a.pat, v, &miss, x.span);
            if let Some(g) = &a.guard {
                self.guard(g, &miss);
            }
            match j {
                Some(j) => {
                    let r = self.expr(&a.body);
                    self.leave(j, r);
                }
                None => self.tail(&a.body),
            }
            self.take_up(miss, before);
        }
        self.end(End::Fail(Why::NoCase, v, x.span));
    }

    // ----- calls -----------------------------------------------------------------

    fn exprs(&mut self, es: &[Expr]) -> Vec<Val> {
        es.iter().map(|e| self.expr(e)).collect()
    }

    /// The function `f`, for a call with `n` arguments.
    fn callee(&mut self, f: &Expr, n: usize) -> Callee {
        match f.kind {
            Kind::Sibling(id) if self.m.fns[id.0 as usize].takes(n) => return Callee::Sibling(id),
            Kind::Global(g, _) => match self.m.globals[g.0 as usize].is {
                hir::Is::Fn(id) if self.m.fns[id.0 as usize].takes(n) => return Callee::Fn(id),
                hir::Is::Native(native) if (native.min as usize..=native.max as usize).contains(&n) => return Callee::Native(native.at),
                _ => {}
            },
            _ => {}
        }
        Callee::Val(self.expr(f))
    }

    /// `tail`: it is the result of the function, a Bool or an error if `test`.
    fn call(&mut self, f: Callee, args: Vec<Val>, tail: Option<bool>, span: Span) -> Option<Val> {
        match tail {
            Some(test) => {
                self.end(End::TailCall { f, args, test, span });
                None
            }
            None => Some(self.op(Op::Call(f, args), span)),
        }
    }

    /// `e` is a call or a method call.
    fn calls(&mut self, e: &Expr, tail: Option<bool>) -> Option<Val> {
        match &e.kind {
            Kind::Call(f, args) => {
                let f = self.callee(f, args.len());
                let args = self.exprs(args);
                self.call(f, args, tail, e.span)
            }
            Kind::Method(x, name, args) => self.method(x, name, args, tail, e.span),
            _ => unreachable!("a call"),
        }
    }

    /// Stops the program when nothing is named like this function.
    fn defined(&mut self, func: &Expr, why: Why, x: Val, span: Span) {
        if let Kind::Global(g, false) = func.kind {
            let c = self.op(Op::Defined(g), span);
            let (yes, no) = self.branch(c, span);
            self.at = no;
            self.end(End::Fail(why, x, span));
            self.at = yes;
        }
    }

    /// The function of `x.f`, which surely has a value now.
    fn member(&mut self, func: &Expr, n: usize) -> Callee {
        match func.kind {
            Kind::Global(g, false) => Callee::Val(self.op(Op::Global(g, true), func.span)),
            _ => self.callee(func, n),
        }
    }

    /// `x.f(args)`: the function in the field `f` of a record, or `f(x args)`.
    /// The function is found before the arguments run.
    fn method(&mut self, x: &Expr, name: &Name, args: &[Expr], tail: Option<bool>, span: Span) -> Option<Val> {
        let x = self.expr(x);
        let has = self.op(Op::Test(x, Test::Key(name.field)), name.span);
        let (field, func) = self.branch(has, name.span);
        self.at = func;
        self.defined(&name.func, Why::NoMethod(name.field), x, name.span);
        let g = self.member(&name.func, args.len() + 1);
        let func = self.at;
        self.at = field;
        let f = self.op(Op::Field(x, name.field), name.span);
        let mut ways = [(field, Callee::Val(f), false), (func, g, true)];
        let mut values = Vec::new();
        if !args.is_empty() {
            let both = self.val();
            let meet = self.block(vec![both]);
            for (at, f, _) in &mut ways {
                self.at = *at;
                // (A function known by its number is not a value: `()` stands
                // for it, and the call does not read it.)
                let v = match *f {
                    Callee::Val(v) => v,
                    _ => self.konst(Const::Unit, name.span),
                };
                self.end(End::Goto(Goto { to: meet, args: vec![v] }));
                if let Callee::Val(v) = f {
                    *v = both;
                }
            }
            self.at = meet;
            values = self.exprs(args);
            let (field, func) = self.branch(has, name.span);
            ways[0].0 = field;
            ways[1].0 = func;
        }
        let j = tail.is_none().then(|| self.join([]));
        for (at, f, with) in ways {
            self.at = at;
            let args = with.then_some(x).into_iter().chain(values.iter().copied()).collect();
            if let (Some(v), Some(j)) = (self.call(f, args, tail, span), &j) {
                self.leave(j, v);
            }
        }
        j.map(|j| self.enter(j))
    }

    /// `x.f`: the field of a record or of a variant, or `f(x)`.
    fn field(&mut self, x: &Expr, name: &Name, span: Span) -> Val {
        let x = self.expr(x);
        let has = self.op(Op::Test(x, Test::Field(name.field)), name.span);
        let (field, func) = self.branch(has, name.span);
        let j = self.join([]);
        self.at = field;
        let v = self.op(Op::Field(x, name.field), name.span);
        self.leave(&j, v);
        self.at = func;
        let why = Why::NoField(name.field);
        self.defined(&name.func, why, x, name.span);
        let f = self.member(&name.func, 1);
        if let Callee::Val(f) = f {
            let c = self.op(Op::Test(f, Test::Callable), name.span);
            let (yes, no) = self.branch(c, name.span);
            self.at = no;
            self.end(End::Fail(why, x, name.span));
            self.at = yes;
        }
        let v = self.op(Op::Call(f, vec![x]), span);
        self.leave(&j, v);
        self.enter(j)
    }

    // ----- expressions -------------------------------------------------------------

    /// The function gives this value.
    fn give(&mut self, v: Val) {
        self.end(match self.finish {
            Some(to) => End::Goto(Goto { to, args: vec![v] }),
            None => End::Return(v),
        });
    }

    /// The body of a function with an `ensures`: nothing in it is a tail call.
    fn ensured(&mut self, e: &hir::Ensured) {
        let before = self.now.clone();
        let r = self.param(e.result);
        let to = self.block(vec![r]);
        self.finish = Some(to);
        self.tail(&e.body);
        self.finish = None;
        self.at = to;
        self.now = before;
        self.set(e.result, r);
        self.exprs(&e.checks);
        self.end(End::Return(r));
    }

    /// `requires n > 0`: goes on when the condition is true.
    fn promise(&mut self, p: &hir::Promise, span: Span) -> Val {
        let (yes, no) = self.condition(&p.cond);
        self.at = no;
        let mut names = self.op(Op::List(vec![]), span);
        for (name, x) in &p.shown {
            let is = if let Kind::Global(g, _) = x.kind { self.m.globals[g.0 as usize].is } else { hir::Is::Value };
            if is != hir::Is::Value {
                continue;
            }
            let mut after = None;
            let v = match x.kind {
                Kind::Global(g, false) => {
                    let c = self.op(Op::Defined(g), span);
                    let list = self.val();
                    let meet = self.block(vec![list]);
                    let yes = self.block(vec![]);
                    self.end(End::If(c, go(yes), Goto { to: meet, args: vec![names] }, span));
                    self.at = yes;
                    after = Some((meet, list));
                    self.op(Op::Global(g, true), span)
                }
                _ => self.expr(x),
            };
            let name = self.konst(Const::Text(name.name()), span);
            let pair = self.op(Op::List(vec![name, v]), span);
            names = self.op(Op::Append(names, pair, Spread::One), span);
            if let Some((meet, list)) = after {
                self.end(End::Goto(Goto { to: meet, args: vec![names] }));
                self.at = meet;
                names = list;
            }
        }
        self.end(End::Fail(Why::Broken(p.kind), names, span));
        self.at = yes;
        self.konst(Const::Unit, span)
    }

    /// `e` is the result of the function.
    fn tail(&mut self, e: &Expr) {
        match &e.kind {
            Kind::Ensured(x) => return self.ensured(x),
            Kind::Return(x) => return self.tail(x),
            Kind::If(c, a, b) => {
                let (yes, no) = self.condition(c);
                let before = self.now.clone();
                for (at, x) in [(yes, a), (no, b)] {
                    self.at = at;
                    self.now.clone_from(&before);
                    self.tail(x);
                }
                return;
            }
            Kind::Match(x, arms) => {
                let v = self.expr(x);
                return self.arms(x, arms, None, v);
            }
            Kind::Block(es) => {
                if let Some((last, es)) = es.split_last() {
                    self.exprs(es);
                    return self.tail(last);
                }
            }
            // A call outside of any function is not a tail call.
            // (Nor is one whose result is checked.)
            _ if self.place != Place::Function || self.finish.is_some() => {}
            Kind::Call(..) | Kind::Method(..) => {
                self.calls(e, Some(false));
                return;
            }
            Kind::Binary(op @ (BinOp::And | BinOp::Or), a, b, _) if matches!(b.kind, Kind::Call(..) | Kind::Method(..)) => {
                let (yes, no) = self.condition(a);
                let or = *op == BinOp::Or;
                let (more, decided) = if or { (no, yes) } else { (yes, no) };
                self.at = decided;
                let r = self.konst(Const::Bool(or), e.span);
                self.end(End::Return(r));
                self.at = more;
                self.calls(b, Some(true));
                return;
            }
            _ => {}
        }
        let v = self.expr(e);
        self.give(v);
    }

    /// Two new blocks, for when the condition `c` is true and when it is not.
    fn condition(&mut self, c: &Expr) -> (Block, Block) {
        if sets(c) {
            let v = self.expr(c);
            return self.branch(v, c.span);
        }
        let (yes, no) = (self.block(vec![]), self.block(vec![]));
        self.cond(c, yes, no);
        (yes, no)
    }

    /// Jumps to `yes` or `no`. The condition `c` changes no name.
    fn cond(&mut self, c: &Expr, yes: Block, no: Block) {
        match &c.kind {
            Kind::Binary(op @ (BinOp::And | BinOp::Or), a, b, _) => {
                let more = self.block(vec![]);
                if *op == BinOp::And {
                    self.cond(a, more, no);
                } else {
                    self.cond(a, yes, more);
                }
                self.at = more;
                self.cond(b, yes, no);
            }
            Kind::Unary(UnOp::Not, x) => self.cond(x, no, yes),
            _ => {
                let v = self.expr(c);
                self.end(End::If(v, go(yes), go(no), c.span));
            }
        }
    }

    fn expr(&mut self, e: &Expr) -> Val {
        let s = e.span;
        match &e.kind {
            Kind::Const(c) => self.konst(c.clone(), s),
            Kind::Local(l) => self.get(*l),
            Kind::Sibling(f) => self.op(Op::Sibling(*f), s),
            Kind::Global(g, known) => self.op(Op::Global(*g, *known), s),
            Kind::Closure(f) => {
                let m = self.m;
                let taken = m.fns[f.0 as usize].captures.iter().map(|c| match c.0 {
                    Taken::Local(l) => self.get(l),
                    Taken::Sibling(g) => self.op(Op::Sibling(g), s),
                });
                let taken = taken.collect();
                self.op(Op::Closure(*f, taken), s)
            }
            Kind::Unary(op, x) => {
                let v = self.expr(x);
                self.op2(Op::Unary(*op, v), s, x.span)
            }
            Kind::Binary(op @ (BinOp::And | BinOp::Or), a, b, _) => {
                // True or false, the right side only when needed.
                let (yes, no) = self.condition(a);
                let or = *op == BinOp::Or;
                let j = self.join([&**b]);
                let (more, decided) = if or { (no, yes) } else { (yes, no) };
                self.at = decided;
                let r = self.konst(Const::Bool(or), s);
                self.leave(&j, r);
                self.at = more;
                let (yes, no) = self.condition(b);
                for (at, r) in [(yes, true), (no, false)] {
                    self.at = at;
                    let r = self.konst(Const::Bool(r), s);
                    self.leave(&j, r);
                }
                self.enter(j)
            }
            Kind::Binary(op, a, b, at) => {
                let (a, b) = (self.expr(a), self.expr(b));
                self.op(Op::Binary(*op, a, b), *at)
            }
            Kind::Range(a, b) => {
                let (a, b) = (self.expr(a), self.expr(b));
                self.op(Op::Range(a, b), s)
            }
            Kind::Index(a, b) => {
                let (x, i) = (self.expr(a), self.expr(b));
                self.op2(Op::Index(x, i), s, b.span)
            }
            Kind::Call(..) | Kind::Method(..) => self.calls(e, None).expect("a value"),
            Kind::Field(x, name) => self.field(x, name, s),
            Kind::List(items) => self.list(items, s),
            Kind::Record(fields) => self.record(fields, s),
            Kind::Text(parts) => self.text(parts, s),
            Kind::If(c, a, b) => {
                let (yes, no) = self.condition(c);
                let j = self.join([&**a, &**b]);
                for (at, x) in [(yes, a), (no, b)] {
                    self.at = at;
                    self.now.clone_from(&j.before);
                    let v = self.expr(x);
                    self.leave(&j, v);
                }
                self.enter(j)
            }
            Kind::Match(x, arms) => {
                let v = self.expr(x);
                let j = self.join(arms.iter().flat_map(|a| a.guard.iter().chain([&a.body])));
                self.arms(x, arms, Some(&j), v);
                self.enter(j)
            }
            Kind::Block(es) => match es.split_last() {
                Some((last, es)) => {
                    self.exprs(es);
                    self.expr(last)
                }
                None => self.konst(Const::Unit, s),
            },
            Kind::New(l, x) | Kind::Set(l, x) => {
                let v = self.expr(x);
                self.set(*l, v);
                self.konst(Const::Unit, s)
            }
            Kind::SetGlobal(g, x) => {
                let v = self.expr(x);
                self.op(Op::SetGlobal(*g, v), s)
            }
            Kind::Take(p, x, at) => {
                let v = self.expr(x);
                self.take(p, v, *at);
                self.konst(Const::Unit, s)
            }
            Kind::For { pats, items, body, after, head } => {
                let v = self.expr(items);
                let names = u8::try_from(pats.len()).unwrap_or(u8::MAX);
                let list = self.op2(Op::Items(v, names), items.span, *head);
                let zero = self.konst(Const::Int(0), s);
                let at = self.val();
                let l = self.enter_loop([&**body], Some((at, zero)), breaks(body), s);
                let (x, next) = (self.val(), self.val());
                let inside = self.block(vec![x, next]);
                if after.is_empty() {
                    let done = self.left(&l);
                    self.end(End::Next { list, at, body: go(inside), done });
                } else {
                    let over = self.block(vec![]);
                    self.end(End::Next { list, at, body: go(inside), done: go(over) });
                    self.at = over;
                    self.exprs(after);
                    let done = self.left(&l);
                    self.end(End::Goto(done));
                }
                self.at = inside;
                match &pats[..] {
                    [p] => self.take(p, x, *head),
                    ps => self.take_parts(ps, x, *head),
                }
                self.loops.push(Loop { next: Some(next), ..l });
                self.expr(body);
                self.leave_loop(s)
            }
            Kind::While(c, body, after) => {
                let l = self.enter_loop([&**c, &**body], None, breaks(body), s);
                let (yes, no) = self.condition(c);
                self.at = no;
                self.exprs(after);
                let done = self.left(&l);
                self.end(End::Goto(done));
                // Without a `break`, the names have the values of the last check.
                let plain = self.b.block(l.done).params.is_empty();
                let after = self.now.clone();
                self.loops.push(l);
                self.at = yes;
                self.expr(body);
                let v = self.leave_loop(s);
                if plain {
                    self.now = after;
                }
                v
            }
            Kind::Promise(p) => self.promise(p, s),
            Kind::Ensured(_) => unreachable!("only the body of a function"),
            Kind::Try(x) => {
                let v = self.expr(x);
                let c = self.op(Op::Test(v, Test::Good), s);
                let (good, no) = self.branch(c, s);
                self.at = no;
                let c = self.op(Op::Test(v, Test::Bad), s);
                let (bad, other) = self.branch(c, s);
                self.at = bad;
                match self.place {
                    Place::Line(line) => self.end(End::Fail(Why::Outside, v, line)),
                    _ => self.give(v),
                }
                self.at = other;
                self.end(End::Fail(Why::NotWrapped, v, s));
                self.at = good;
                self.op(Op::Part(v, 0), s)
            }
            Kind::Return(x) => {
                // (The names keep their values for the code after it.)
                let now = self.now.clone();
                self.tail(x);
                self.now = now;
                self.dead(s)
            }
            Kind::Break => {
                let done = self.left(self.loops.last().expect("a loop around"));
                self.end(End::Goto(done));
                self.dead(s)
            }
            Kind::Continue => {
                self.again();
                self.dead(s)
            }
            Kind::Change { from, path, op, value } => {
                let v = self.expr(from);
                let path = path
                    .iter()
                    .map(|step| match step {
                        Step::Field(k, at) => Step::Field(*k, *at),
                        Step::Index(i, at, whole) => Step::Index(self.expr(i), *at, *whole),
                    })
                    .collect();
                let value = self.expr(value);
                self.op2(Op::Change { from: v, path, op: *op, value }, s, from.span)
            }
        }
    }

    /// `pattern = value`, or E006.
    fn take(&mut self, p: &Pat, v: Val, span: Span) {
        if matches!(p, Pat::Any | Pat::Bind(_)) {
            return self.pat(p, v, &Miss { to: self.at, names: vec![] }, span);
        }
        let miss = self.miss(None);
        self.pat(p, v, &miss, span);
        self.no_match(v, miss, span);
    }

    /// The names of a `for` that take each element apart.
    fn take_parts(&mut self, ps: &[Pat], v: Val, span: Span) {
        let miss = self.miss(None);
        self.check(v, Test::List { n: ps.len() as u32, more: false }, &miss, span);
        self.parts(ps, v, &miss, span);
        self.no_match(v, miss, span);
    }

    fn no_match(&mut self, v: Val, miss: Miss, span: Span) {
        let ok = std::mem::replace(&mut self.at, miss.to);
        self.end(End::Fail(Why::NoMatch, v, span));
        self.at = ok;
    }

    // ----- loops ---------------------------------------------------------------------

    /// Goes to the start of a loop that runs `es`; `at` receives the position
    /// of a `for`, first `zero`.
    fn enter_loop<'e>(&mut self, es: impl IntoIterator<Item = &'e Expr>, at: Option<(Val, Val)>, breaks: bool, span: Span) -> Loop {
        let names = self.changed(es);
        let mut args = self.values(&names);
        let mut params = self.params(&names);
        let after = if breaks { self.params(&names) } else { vec![] };
        names.iter().zip(&params).for_each(|(l, v)| self.now[l.0 as usize] = Some(*v));
        if let Some((at, zero)) = at {
            params.push(at);
            args.push(zero);
        }
        let head = self.block(params);
        self.end(End::Goto(Goto { to: head, args }));
        self.at = head;
        Loop { head, done: self.block(after), names, next: None, span }
    }

    /// The jump out of the loop.
    fn left(&self, l: &Loop) -> Goto {
        let args = if self.b.block(l.done).params.is_empty() { vec![] } else { self.values(&l.names) };
        Goto { to: l.done, args }
    }

    /// The next turn.
    fn again(&mut self) {
        let l = self.loops.last().expect("a loop around");
        let (to, span) = (l.head, l.span);
        let args = self.values(&l.names).into_iter().chain(l.next).collect();
        self.op(Op::Turn, span);
        self.end(End::Goto(Goto { to, args }));
    }

    /// The end of the body, then what follows the loop: it gives `()`.
    fn leave_loop(&mut self, span: Span) -> Val {
        self.again();
        let l = self.loops.pop().expect("the loop");
        let mut after = self.b.block(l.done).params.clone();
        if after.is_empty() {
            after = self.b.block(l.head).params.clone();
        }
        l.names.iter().zip(&after).for_each(|(l, v)| self.now[l.0 as usize] = Some(*v));
        self.at = l.done;
        self.konst(Const::Unit, span)
    }

    // ----- lists, records, texts --------------------------------------------------------

    fn list(&mut self, items: &[Item], span: Span) -> Val {
        // Those before the first `..xs`.
        let first = items.iter().take_while(|i| matches!(i, Item::One(_))).count();
        let values = items[..first]
            .iter()
            .map(|i| match i {
                Item::One(x) | Item::Spread(x) => self.expr(x),
            })
            .collect();
        let mut l = self.op(Op::List(values), span);
        for i in &items[first..] {
            let (x, how) = match i {
                Item::One(x) => (x, Spread::One),
                Item::Spread(x) => (x, Spread::All),
            };
            let v = self.expr(x);
            l = self.op2(Op::Append(l, v, how), span, x.span);
        }
        // `[..xs x]` checks how long it is at the end.
        if first == 0 && items.len() > 1 {
            l = self.op(Op::Sized(l), span);
        }
        l
    }

    fn record(&mut self, fields: &[(Option<crate::syntax::Sym>, Expr)], span: Span) -> Val {
        let mut r = None;
        let mut new: Vec<(crate::syntax::Sym, Val)> = Vec::new();
        for (k, x) in fields {
            let v = self.expr(x);
            match k {
                Some(k) => new.push((*k, v)),
                None => {
                    let from = self.with(r, std::mem::take(&mut new), span);
                    r = Some(self.op(Op::Merge(from, v), x.span));
                }
            }
        }
        match r {
            Some(r) if new.is_empty() => r,
            r => self.with(r, new, span),
        }
    }

    /// `r`, or `{}`, with these fields.
    fn with(&mut self, r: Option<Val>, fields: Vec<(crate::syntax::Sym, Val)>, span: Span) -> Val {
        let twice = fields.iter().enumerate().any(|(i, f)| fields[..i].iter().any(|g| f.0 == g.0));
        match r {
            None if !twice => self.op(Op::Record(fields), span),
            Some(r) if fields.is_empty() => r,
            r => {
                let r = r.unwrap_or_else(|| self.op(Op::Record(vec![]), span));
                self.op(Op::With(r, fields), span)
            }
        }
    }

    /// `"... {x} ..."`. A text too large is an error before what follows runs.
    fn text(&mut self, parts: &[Expr], span: Span) -> Val {
        let mut values = Vec::new();
        let mut long = false;
        for p in parts {
            let quiet = matches!(p.kind, Kind::Const(_) | Kind::Local(_) | Kind::Sibling(_) | Kind::Global(_, true));
            if long && !quiet {
                values = vec![self.op(Op::Text(values), span)];
                long = false;
            }
            values.push(self.expr(p));
            long |= !matches!(p.kind, Kind::Const(_)) && !short(&p.ty);
        }
        match (&values[..], parts) {
            ([], _) => self.konst(Const::Text("".into()), span),
            ([v], [p]) if matches!(p.kind, Kind::Const(Const::Text(_))) => *v,
            _ => self.op(Op::Text(values), span),
        }
    }
}
