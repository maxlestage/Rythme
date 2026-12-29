//! AST → HIR: each name becomes a number, and `name = value` says whether
//! the name is new. The rules are those of `crates/rythme-vm/src/compile.rs`, which the
//! virtual machine runs today; the tests compare what both give.

use std::collections::HashMap;
use std::rc::Rc;

use crate::hir::*;
use crate::syntax::ast::{self, ExprKind, ListItem, PatKind, Pattern, RecordItem, Stmt, TemplatePart};
use crate::syntax::{body_name, used_names, FnDef, PromiseKind, Span, Sym, SymMap, Ty, NOT_GIVEN, SPAWN_NAME};
use crate::Unsupported;

type Res<T> = Result<T, Unsupported>;

/// What the rest of the program says about the names of a file.
pub struct Env<'a> {
    /// How the top-level names of the file are stored, when not under the
    /// name written (`compile::Names`).
    pub names: &'a SymMap<Sym>,
    /// What a stored name is before the first line of the file runs.
    pub before: &'a dyn Fn(Sym) -> Before,
    /// Only this file may give a value to this stored name.
    pub own: &'a dyn Fn(Sym) -> bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Before {
    Nothing,
    /// It has a value.
    Value,
    /// It is this function of the language, and nothing in the program gives
    /// it another value.
    Native(Native),
}

/// The HIR of a file that the checker accepted.
pub fn file(items: &[ast::Item], env: &Env) -> Res<Module> {
    let mut r = Resolver {
        m: Module::default(),
        env,
        fns: Vec::new(),
        funs: Vec::new(),
        globals: HashMap::new(),
        start: SymMap::default(),
        known: SymMap::default(),
        values: SymMap::default(),
        line: false,
        giving: Giving::New,
        given: Vec::new(),
        half: None,
    };
    r.file(items)?;
    r.m.fns = r.fns.into_iter().map(|f| f.expect("each function is prepared")).collect();
    Ok(r.m)
}

/// The function being prepared, or the line outside of any function.
#[derive(Default)]
struct Fun {
    locals: Vec<Local>,
    /// The names visible now, innermost last.
    names: Vec<(Sym, LocalId)>,
    /// The functions of its group, seen behind its own names.
    group: Vec<(Sym, FnId)>,
    captures: Vec<(Taken, LocalId)>,
}

#[derive(Clone, Copy)]
enum Found {
    Local(LocalId),
    Sibling(FnId),
}

/// What the names of a pattern do.
#[derive(Clone, Copy, PartialEq)]
enum Giving {
    /// New names (`match`, `for`, the parameters).
    New,
    /// `[a b] = value` in a block: those that have a value change.
    Change,
    /// The same as a line of the file: names of the program.
    Program,
}

/// What `name = value` does.
enum Target {
    Local(LocalId),
    Global(GlobalId),
    New,
}

struct Resolver<'a> {
    m: Module,
    env: &'a Env<'a>,
    fns: Vec<Option<Function>>,
    funs: Vec<Fun>,
    globals: HashMap<Sym, GlobalId>,
    /// The constructors and the functions of the file: they exist before its
    /// first line runs.
    start: SymMap<()>,
    /// The stored names that surely have a value now, besides `env.before`.
    known: SymMap<()>,
    /// Those that a line of the file gave a value to: a block changes them.
    values: SymMap<()>,
    /// A line of the file is being prepared, not a test.
    line: bool,
    giving: Giving,
    /// The names of the program that a pattern gives, with where it leaves
    /// their value.
    given: Vec<(Sym, LocalId, Span)>,
    /// The function to prepare is one of the two of an `async fn`.
    half: Option<Half>,
}

/// The functions of an `async fn` with a `requires`: the one that a call runs,
/// which checks it and starts the task (with the function of this name), and
/// the one the task runs. (Without a `requires`: `ast::async_starter`.)
#[derive(Clone, Copy)]
enum Half {
    Call(Sym),
    Task,
}

impl Resolver<'_> {
    fn file(&mut self, items: &[ast::Item]) -> Res<()> {
        // The types and the functions exist before the first line runs.
        let mut times: SymMap<u32> = SymMap::default();
        let mut rules = Vec::new();
        for item in items {
            match item {
                ast::Item::Type(t) => {
                    let rule = t.rule.as_ref().map(|def| (self.new_fn(), def));
                    rules.extend(rule);
                    let rule = rule.map(|r| r.0);
                    let variants: Vec<_> = t.variants.iter().map(|v| (self.stored(v.name), v.fields.clone())).collect();
                    self.known.extend(variants.iter().map(|v| (v.0, ())));
                    self.m.types.push(TypeDef { name: self.stored(t.name), variants, rule });
                }
                ast::Item::Stmt(Stmt::Fn(def)) => {
                    let name = self.stored(def.name.ok_or(Unsupported("a function without a name", def.span))?);
                    self.known.insert(name, ());
                    *times.entry(name).or_default() += 1;
                }
                ast::Item::Stmt(Stmt::Let(p, _)) => {
                    let mut names = Vec::new();
                    p.bindings(&mut names);
                    names.iter().for_each(|(s, _)| *times.entry(self.stored(*s)).or_default() += 1);
                }
                _ => {}
            }
        }
        self.start = self.known.clone();
        let mut defs = Vec::new();
        for item in items {
            if let ast::Item::Stmt(Stmt::Fn(def)) = item {
                let name = self.stored(def.name.expect("seen above"));
                let sure = times[&name] == 1 && (self.env.own)(name);
                if !def.is_async {
                    defs.push(self.define(name, sure, def.clone(), None));
                    continue;
                }
                let task = body_name(name);
                self.start.insert(task, ());
                self.known.insert(task, ());
                if ast::promises(&def.clauses[0].body).any(|p| p.kind == PromiseKind::Requires) {
                    defs.push(self.define(task, sure, def.clone(), Some(Half::Task)));
                    defs.push(self.define(name, sure, def.clone(), Some(Half::Call(task))));
                } else {
                    defs.push(self.define(task, sure, def.clone(), None));
                    let names = (Sym::new(SPAWN_NAME), Sym::new(NOT_GIVEN));
                    defs.push(self.define(name, sure, ast::async_starter(def, task, names, true), None));
                }
            }
        }
        for (id, def) in rules {
            self.func(def, id, Vec::new(), &[])?;
        }
        for (id, def, half) in defs {
            self.half = half;
            self.func(&def, id, Vec::new(), &[])?;
        }
        self.line = true;
        for item in items {
            match item {
                ast::Item::Stmt(Stmt::Expr(e)) => {
                    let line = self.code(e.span, |r| r.expr(e))?;
                    self.m.top.push(line);
                }
                ast::Item::Stmt(Stmt::Let(p, e)) => {
                    let line = self.code(e.span, |r| {
                        let value = r.expr(e)?;
                        r.program_names(p, value)
                    })?;
                    self.m.top.push(line);
                    let mut names = Vec::new();
                    p.bindings(&mut names);
                    for (s, _) in names {
                        let s = self.stored(s);
                        self.known.insert(s, ());
                        self.values.insert(s, ());
                    }
                }
                _ => {}
            }
        }
        self.line = false;
        for item in items {
            if let ast::Item::Test(name, body, _) = item {
                let code = self.code(body.span, |r| r.expr(body))?;
                self.m.tests.push((name.clone(), code));
            }
        }
        Ok(())
    }

    /// A function of the file, to prepare. `sure`: nothing replaces it.
    fn define(&mut self, name: Sym, sure: bool, def: Rc<FnDef>, half: Option<Half>) -> (FnId, Rc<FnDef>, Option<Half>) {
        let (id, g) = (self.new_fn(), self.global(name));
        if sure {
            self.m.globals[g.0 as usize].is = Is::Fn(id);
        }
        self.m.defs.push((g, id));
        (id, def, half)
    }

    fn code(&mut self, span: Span, body: impl FnOnce(&mut Self) -> Res<Expr>) -> Res<Code> {
        self.funs.push(Fun::default());
        let body = body(self)?;
        let f = self.funs.pop().expect("the line");
        Ok(Code { locals: f.locals, body, span })
    }

    /// `pattern = value` as a line of the file.
    fn program_names(&mut self, p: &Pattern, value: Expr) -> Res<Expr> {
        if let PatKind::Bind(s) = p.kind {
            let g = self.global(self.stored(s));
            return Ok(at(Kind::SetGlobal(g, Box::new(value)), p.span));
        }
        let mut out = Vec::new();
        self.take(p, value, Giving::Program, &mut out)?;
        Ok(at(Kind::Block(out), p.span))
    }

    /// `pattern = value`, then the names of the program that it gives.
    fn take(&mut self, p: &Pattern, value: Expr, giving: Giving, out: &mut Vec<Expr>) -> Res<()> {
        self.giving = giving;
        let pat = self.pat(p)?;
        self.giving = Giving::New;
        out.push(at(Kind::Take(pat, Box::new(value), p.span), p.span));
        for (name, l, span) in std::mem::take(&mut self.given) {
            let g = self.global(self.stored(name));
            out.push(at(Kind::SetGlobal(g, Box::new(at(Kind::Local(l), span))), p.span));
        }
        Ok(())
    }

    // ----- names -----------------------------------------------------------

    fn stored(&self, s: Sym) -> Sym {
        self.env.names.get(&s).copied().unwrap_or(s)
    }

    /// The number of a name of the program, by its stored name.
    fn global(&mut self, stored: Sym) -> GlobalId {
        if let Some(g) = self.globals.get(&stored) {
            return *g;
        }
        let before = (self.env.before)(stored);
        let is = match before {
            Before::Native(n) => Is::Native(n),
            _ => Is::Value,
        };
        let before = before != Before::Nothing || self.start.contains_key(&stored);
        self.m.globals.push(Global { stored, is, before });
        let g = GlobalId(number(self.m.globals.len() - 1));
        self.globals.insert(stored, g);
        g
    }

    fn f(&mut self) -> &mut Fun {
        self.funs.last_mut().expect("a function being prepared")
    }

    fn new_fn(&mut self) -> FnId {
        self.fns.push(None);
        FnId(number(self.fns.len() - 1))
    }

    fn new_local(&mut self, name: Option<Sym>, span: Span) -> LocalId {
        let f = self.f();
        f.locals.push(Local { name, ty: Ty::Never, span });
        LocalId(number(f.locals.len() - 1))
    }

    fn bind(&mut self, s: Sym, l: LocalId) {
        self.f().names.push((s, l));
    }

    /// Finds a local name in the function at `level`, taking it from those
    /// around if needed.
    fn look(&mut self, level: usize, s: Sym, span: Span) -> Option<Found> {
        let f = &self.funs[level];
        if let Some(&(_, l)) = f.names.iter().rev().find(|n| n.0 == s) {
            return Some(Found::Local(l));
        }
        if let Some(&(_, id)) = f.group.iter().rev().find(|n| n.0 == s) {
            return Some(Found::Sibling(id));
        }
        if level == 0 {
            return None;
        }
        let taken = match self.look(level - 1, s, span)? {
            Found::Local(l) => Taken::Local(l),
            Found::Sibling(id) => Taken::Sibling(id),
        };
        Some(Found::Local(capture(&mut self.funs[level], taken, Some(s), span)))
    }

    fn name(&mut self, s: Sym, span: Span) -> Expr {
        let kind = match self.look(self.funs.len() - 1, s, span) {
            Some(Found::Local(l)) => Kind::Local(l),
            Some(Found::Sibling(id)) => Kind::Sibling(id),
            None => {
                let stored = self.stored(s);
                let known = self.known.contains_key(&stored) || (self.env.before)(stored) != Before::Nothing;
                Kind::Global(self.global(stored), known)
            }
        };
        at(kind, span)
    }

    /// A line of the file changes a name of the program; a function or a test
    /// makes a name of its own, and so does a function for what it took.
    fn target(&mut self, s: Sym) -> Target {
        if let Some(&(_, l)) = self.f().names.iter().rev().find(|n| n.0 == s) {
            return Target::Local(l);
        }
        let stored = self.stored(s);
        if self.line && self.funs.len() == 1 && self.values.contains_key(&stored) {
            return Target::Global(self.global(stored));
        }
        Target::New
    }

    // ----- patterns ----------------------------------------------------------

    fn pat_name(&mut self, s: Sym, span: Span) -> LocalId {
        let program = match self.giving {
            Giving::New => false,
            Giving::Program => true,
            Giving::Change => match self.target(s) {
                Target::Local(l) => return l,
                Target::Global(_) => true,
                Target::New => false,
            },
        };
        let l = self.new_local(Some(s), span);
        if program {
            self.given.push((s, l, span));
        } else {
            self.bind(s, l);
        }
        l
    }

    fn pats(&mut self, ps: &[Pattern]) -> Res<Vec<Pat>> {
        ps.iter().map(|p| self.pat(p)).collect()
    }

    fn pat(&mut self, p: &Pattern) -> Res<Pat> {
        Ok(match &p.kind {
            PatKind::Wildcard => Pat::Any,
            PatKind::Bind(s) => Pat::Bind(self.pat_name(*s, p.span)),
            PatKind::Unit => Pat::Const(Const::Unit),
            PatKind::Bool(b) => Pat::Const(Const::Bool(*b)),
            PatKind::Int(n) => Pat::Const(Const::Int(*n)),
            PatKind::Big(n) => Pat::Const(Const::Big(n.clone())),
            PatKind::Float(x) => Pat::Const(Const::Float(*x)),
            PatKind::Text(t) => Pat::Const(Const::Text(t.clone())),
            PatKind::Symbol(s) => Pat::Const(Const::Symbol(*s)),
            PatKind::Range(lo, hi) => Pat::Range(*lo, *hi),
            PatKind::Prefix(t, rest) => Pat::Prefix(t.clone(), Box::new(self.pat(rest)?)),
            PatKind::Ctor(s, ps) => Pat::Ctor(self.stored(*s), self.pats(ps)?),
            PatKind::List(ps, rest) => {
                let ps = self.pats(ps)?;
                Pat::List(ps, rest.map(|r| r.map(|(s, span)| self.pat_name(s, span))))
            }
            PatKind::Record(fs) => Pat::Record(fs.iter().map(|(k, p)| Ok((Sym::new(k), self.pat(p)?))).collect::<Res<_>>()?),
            PatKind::Or(ps) => {
                let pat = Pat::Or(self.pats(ps)?);
                let mut names = false;
                pat.each_name(&mut |_| names = true);
                if names {
                    return Err(Unsupported("a name in a pattern with `|`", p.span));
                }
                pat
            }
        })
    }

    // ----- functions -----------------------------------------------------------

    /// Prepares the function `id`, which takes at least `start`; gives all it takes.
    fn func(
        &mut self,
        def: &Rc<FnDef>,
        id: FnId,
        group: Vec<(Sym, FnId)>,
        start: &[(Taken, Option<Sym>)],
    ) -> Res<Vec<(Taken, Option<Sym>)>> {
        let members = group.iter().map(|g| g.1).collect();
        let half = self.half.take();
        self.funs.push(Fun { group, ..Fun::default() });
        for _ in 0..def.arity {
            self.new_local(None, def.span);
        }
        for &(taken, name) in start {
            capture(self.f(), taken, name, def.span);
        }
        let mut clauses = Vec::with_capacity(def.clauses.len());
        let mut defaults = Vec::with_capacity(def.defaults().len());
        for c in &def.clauses {
            self.f().names.clear();
            let mut params = Vec::with_capacity(c.params.len());
            for (i, p) in c.params.iter().enumerate() {
                // A default value sees the parameters before its own.
                if let Some(value) = def.default_of(i) {
                    defaults.push(self.expr(value)?);
                }
                params.push(match p.kind {
                    PatKind::Bind(s) => {
                        let l = &mut self.f().locals[i];
                        l.name = l.name.or(Some(s));
                        l.span = p.span;
                        self.bind(s, LocalId(number(i)));
                        Pat::Bind(LocalId(number(i)))
                    }
                    _ => self.pat(p)?,
                });
            }
            let guard = c.guard.as_ref().map(|g| self.expr(g)).transpose()?;
            clauses.push(Clause { params, guard, body: self.body(def, c, half)? });
        }
        let f = self.funs.pop().expect("the function");
        let taken = f.captures.iter().map(|&(t, l)| (t, f.locals[l.0 as usize].name)).collect();
        self.fns[id.0 as usize] = Some(Function {
            name: def.name,
            arity: number(def.arity),
            locals: f.locals,
            captures: f.captures,
            group: members,
            defaults,
            clauses,
            span: def.span,
            def: def.clone(),
        });
        Ok(taken)
    }

    /// The body of a definition of `def`: with an `ensures`, its result is checked.
    fn body(&mut self, def: &FnDef, clause: &ast::Clause, half: Option<Half>) -> Res<Expr> {
        let body = &clause.body;
        if let Some(Half::Call(task)) = half {
            let requires = ast::promises(body).filter(|p| p.kind == PromiseKind::Requires);
            let mut out = requires.map(|p| self.promise(p)).collect::<Res<Vec<_>>>()?;
            let args = (0..def.arity).map(|i| Item::One(at(Kind::Local(LocalId(number(i))), clause.span))).collect();
            let name = at(Kind::Const(Const::Text(Rc::from(&*task.name()))), clause.span);
            let args = vec![name, at(Kind::List(args), clause.span), self.name(task, clause.span)];
            let start = self.name(Sym::new(SPAWN_NAME), clause.span);
            out.push(at(Kind::Call(Box::new(start), args), clause.span));
            return Ok(at(Kind::Block(out), clause.span));
        }
        // (The call has checked what it `requires`.)
        let first = match (&body.kind, half) {
            (ExprKind::Block(stmts), Some(Half::Task)) => stmts.iter().take_while(|s| requires(s)).count(),
            _ => 0,
        };
        let ensures: Vec<&ast::Promise> = ast::promises(body).filter(|p| p.kind == PromiseKind::Ensures).collect();
        if ensures.is_empty() {
            return self.after(body, first);
        }
        let mark = self.f().names.len();
        let name = Sym::new("result");
        let result = self.new_local(Some(name), body.span);
        self.bind(name, result);
        let checks = ensures.into_iter().map(|p| self.promise(p)).collect::<Res<_>>()?;
        self.f().names.truncate(mark);
        let inside = self.after(body, first)?;
        Ok(at(Kind::Ensured(Box::new(Ensured { body: inside, result, checks })), body.span))
    }

    /// The body, without its `first` statements when it is a block.
    fn after(&mut self, body: &ast::Expr, first: usize) -> Res<Expr> {
        let ExprKind::Block(stmts) = &body.kind else { return self.expr(body) };
        let mark = self.f().names.len();
        let block = self.block(&stmts[first..])?;
        self.f().names.truncate(mark);
        Ok(at(block, body.span))
    }

    fn promise(&mut self, p: &ast::Promise) -> Res<Expr> {
        let cond = self.expr(p.written())?;
        let mut names = Vec::new();
        used_names(p.written(), &mut names);
        let shown = names.into_iter().map(|s| (s, self.name(s, p.at)));
        let shown = shown.filter(|(_, x)| !matches!(x.kind, Kind::Sibling(_))).collect();
        Ok(at(Kind::Promise(Box::new(Promise { kind: p.kind, cond, shown })), p.at))
    }

    /// The `invariant`s of the body of a loop, for its end.
    fn invariants(&mut self, body: &ast::Expr) -> Res<Vec<Expr>> {
        ast::promises(body).filter(|p| p.kind == PromiseKind::Invariant).map(|p| self.promise(p)).collect()
    }

    /// Functions written one after the other in a block: each one sees the
    /// others, and they all take the same values, so that each one can make
    /// the others.
    fn group(&mut self, defs: &[(Sym, &Rc<FnDef>, Span)], out: &mut Vec<Expr>) -> Res<()> {
        let group: Vec<(Sym, FnId)> = defs.iter().map(|d| (d.0, self.new_fn())).collect();
        let mut taken = Vec::new();
        for (d, g) in defs.iter().zip(&group) {
            taken = self.func(d.1, g.1, group.clone(), &taken)?;
        }
        for (_, id) in &group {
            let f = self.fns[id.0 as usize].as_mut().expect("prepared above");
            for &(t, name) in &taken[f.captures.len()..] {
                f.locals.push(Local { name, ty: Ty::Never, span: f.span });
                f.captures.push((t, LocalId(number(f.locals.len() - 1))));
            }
        }
        for (&(name, _, span), (_, id)) in defs.iter().zip(&group) {
            let l = self.new_local(Some(name), span);
            self.bind(name, l);
            out.push(at(Kind::New(l, Box::new(at(Kind::Closure(*id), span))), span));
        }
        Ok(())
    }

    // ----- expressions -----------------------------------------------------------

    fn boxed(&mut self, e: &ast::Expr) -> Res<Box<Expr>> {
        Ok(Box::new(self.expr(e)?))
    }

    fn exprs(&mut self, es: &[ast::Expr]) -> Res<Vec<Expr>> {
        es.iter().map(|e| self.expr(e)).collect()
    }

    fn member(&mut self, field: Sym, span: Span) -> Name {
        Name { field, span, func: Box::new(self.name(field, span)) }
    }

    fn expr(&mut self, e: &ast::Expr) -> Res<Expr> {
        let kind = match &e.kind {
            ExprKind::Unit => Kind::Const(Const::Unit),
            ExprKind::Bool(b) => Kind::Const(Const::Bool(*b)),
            ExprKind::Int(n) => Kind::Const(Const::Int(*n)),
            ExprKind::Big(n) => Kind::Const(Const::Big(n.clone())),
            ExprKind::Float(x) => Kind::Const(Const::Float(*x)),
            ExprKind::Text(t) => Kind::Const(Const::Text(t.clone())),
            ExprKind::Symbol(s) => Kind::Const(Const::Symbol(*s)),
            ExprKind::Template(parts) => Kind::Text(
                parts
                    .iter()
                    .map(|p| match p {
                        TemplatePart::Lit(t) => Ok(at(Kind::Const(Const::Text(t.clone())), e.span)),
                        TemplatePart::Expr(x) => self.expr(x),
                    })
                    .collect::<Res<_>>()?,
            ),
            ExprKind::Var(s) | ExprKind::Ctor(s) => return Ok(self.name(*s, e.span)),
            ExprKind::List(items) => Kind::List(
                items
                    .iter()
                    .map(|it| {
                        Ok(match it {
                            ListItem::One(x) => Item::One(self.expr(x)?),
                            ListItem::Spread(x) => Item::Spread(self.expr(x)?),
                        })
                    })
                    .collect::<Res<_>>()?,
            ),
            ExprKind::Record(items) => Kind::Record(
                items
                    .iter()
                    .map(|it| {
                        Ok(match it {
                            RecordItem::Field(k, _, x) => (Some(Sym::new(k)), self.expr(x)?),
                            RecordItem::Spread(x) => (None, self.expr(x)?),
                        })
                    })
                    .collect::<Res<_>>()?,
            ),
            ExprKind::Lambda(def) => {
                let id = self.new_fn();
                self.func(def, id, Vec::new(), &[])?;
                Kind::Closure(id)
            }
            ExprKind::Call(f, args) => Kind::Call(self.boxed(f)?, self.exprs(args)?),
            ExprKind::Method(x, name, args, span) => {
                let x = self.boxed(x)?;
                let name = self.member(*name, *span);
                Kind::Method(x, name, self.exprs(args)?)
            }
            ExprKind::Field(x, name, span) => Kind::Field(self.boxed(x)?, self.member(Sym::new(name), *span)),
            ExprKind::Index(x, i) => Kind::Index(self.boxed(x)?, self.boxed(i)?),
            ExprKind::Unary(op, x) => Kind::Unary(*op, self.boxed(x)?),
            ExprKind::Binary(op, a, b, span) => Kind::Binary(*op, self.boxed(a)?, self.boxed(b)?, *span),
            ExprKind::Range(a, b) => Kind::Range(self.boxed(a)?, self.boxed(b)?),
            ExprKind::If(c, a, b) => Kind::If(self.boxed(c)?, self.boxed(a)?, self.boxed(b)?),
            ExprKind::Match(x, arms) => {
                let x = self.boxed(x)?;
                let mut out = Vec::with_capacity(arms.len());
                for a in arms {
                    let mark = self.f().names.len();
                    let pat = self.pat(&a.pat)?;
                    let guard = a.guard.as_ref().map(|g| self.expr(g)).transpose()?;
                    let body = self.expr(&a.body)?;
                    self.f().names.truncate(mark);
                    out.push(Arm { pat, guard, body });
                }
                Kind::Match(x, out)
            }
            ExprKind::For(items, body) => {
                let ExprKind::Lambda(def) = &body.kind else {
                    return Err(Unsupported("a `for` without its body", e.span));
                };
                let clause = &def.clauses[0];
                let items = self.boxed(items)?;
                let mark = self.f().names.len();
                let pats = self.pats(&clause.params)?;
                let body = self.boxed(&clause.body)?;
                self.f().names.truncate(mark);
                let after = self.invariants(&clause.body)?;
                Kind::For { pats, items, body, after, head: clause.span }
            }
            ExprKind::While(c, body) => Kind::While(self.boxed(c)?, self.boxed(body)?, self.invariants(body)?),
            ExprKind::Promise(p) => return self.promise(p),
            ExprKind::Return(x) => Kind::Return(self.boxed(x)?),
            // (Outside of a loop, the checker refuses them.)
            ExprKind::Break => Kind::Break,
            ExprKind::Continue => Kind::Continue,
            ExprKind::Change(c) => {
                let from = self.boxed(&c.from)?;
                let path = c.path.iter().map(|s| {
                    Ok(match s {
                        ast::Step::Field(k, at) => Step::Field(Sym::new(k), *at),
                        ast::Step::Index(i, at) => Step::Index(self.expr(i)?, i.span, *at),
                    })
                });
                let path = path.collect::<Res<_>>()?;
                Kind::Change { from, path, op: c.op, value: self.boxed(&c.value)? }
            }
            ExprKind::Try(x) => Kind::Try(self.boxed(x)?),
            ExprKind::Block(stmts) => {
                let mark = self.f().names.len();
                let block = self.block(stmts)?;
                self.f().names.truncate(mark);
                block
            }
        };
        Ok(at(kind, e.span))
    }

    fn block(&mut self, stmts: &[Stmt]) -> Res<Kind> {
        let mut out = Vec::with_capacity(stmts.len());
        let mut i = 0;
        while i < stmts.len() {
            match &stmts[i] {
                Stmt::Fn(_) => {
                    let mut defs = Vec::new();
                    while let Some(Stmt::Fn(def)) = stmts.get(i + defs.len()) {
                        defs.push((def.name.ok_or(Unsupported("a function without a name", def.span))?, def, def.span));
                    }
                    self.group(&defs, &mut out)?;
                    i += defs.len() - 1;
                }
                // (Checked at the end: see `body`.)
                Stmt::Expr(ast::Expr { kind: ExprKind::Promise(p), .. }) if p.kind == PromiseKind::Ensures => {}
                Stmt::Expr(x) => out.push(self.expr(x)?),
                Stmt::Let(p, x) => match (&p.kind, &x.kind) {
                    (PatKind::Bind(s), kind) => {
                        let target = self.target(*s);
                        if let (Target::New, ExprKind::Lambda(def)) = (&target, kind) {
                            // `name = fn(...) = ...` can call itself by its name.
                            self.group(&[(*s, def, p.span)], &mut out)?;
                        } else {
                            let value = self.boxed(x)?;
                            let kind = match target {
                                Target::Local(l) => Kind::Set(l, value),
                                Target::Global(g) => Kind::SetGlobal(g, value),
                                Target::New => {
                                    let l = self.new_local(Some(*s), p.span);
                                    self.bind(*s, l);
                                    Kind::New(l, value)
                                }
                            };
                            out.push(at(kind, p.span));
                        }
                    }
                    _ => {
                        let value = self.expr(x)?;
                        self.take(p, value, Giving::Change, &mut out)?;
                    }
                },
            }
            i += 1;
        }
        // A block that does not end with a value gives `()`.
        Ok(Kind::Block(out))
    }
}

/// Is this statement a `requires`?
fn requires(s: &Stmt) -> bool {
    matches!(s, Stmt::Expr(ast::Expr { kind: ExprKind::Promise(p), .. }) if p.kind == PromiseKind::Requires)
}

fn at(kind: Kind, span: Span) -> Expr {
    Expr { kind, ty: Ty::Never, span }
}

fn number(n: usize) -> u32 {
    u32::try_from(n).expect("fewer than 4 billion of them")
}

/// The name of `taken` in `f`, which takes it if it did not yet.
fn capture(f: &mut Fun, taken: Taken, name: Option<Sym>, span: Span) -> LocalId {
    if let Some(&(_, l)) = f.captures.iter().find(|c| c.0 == taken) {
        return l;
    }
    f.locals.push(Local { name, ty: Ty::Never, span });
    let l = LocalId(number(f.locals.len() - 1));
    f.captures.push((taken, l));
    l
}
