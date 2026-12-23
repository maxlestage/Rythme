//! Which `name = value` give a new value to a name that already has one,
//! found before the types are inferred: what is known of such a name (its
//! type, the function it holds, the parameter it stands for) is only known
//! where it is given a value, so the checker knows nothing of it.
//!
//! The rules are those of `compile`: `name = value` changes a name of the
//! function it is in (a parameter, a name of an enclosing block), or, in
//! the code of the top level, a value of the file defined above. A loop is
//! not a function: its body changes the names around it. A function, named
//! or not, never changes a name defined outside of it.

use std::collections::{HashMap, HashSet};

use super::each_inner;
use crate::ast::{Expr, ExprKind, FnDef, Item, PatKind, Pattern, Stmt};
use crate::diagnostic::Diagnostic;
use crate::source::Span;
use crate::symbol::Sym;

#[derive(Default)]
pub(super) struct Assigned {
    /// The names, in `pattern = value`, that get a new value there, not
    /// their first one (the place of the name in the pattern).
    pub sites: HashSet<Span>,
    /// For those that are local names: where each got its first value.
    pub first: HashMap<Span, Span>,
    /// Where the local names that get a new value later got their first one.
    pub locals: HashSet<Span>,
    /// The values of the top level that get a new value later.
    pub globals: HashSet<Sym>,
    /// The names that a function may not change (E011): what is said of
    /// them is enough.
    pub refused: HashSet<Span>,
    pub diags: Vec<Diagnostic>,
}

struct Name {
    sym: Sym,
    span: Span,
    /// Defined with `fn name(...)`: it keeps its value.
    function: bool,
}

struct Walk<'a> {
    out: Assigned,
    /// The local names visible now, one list per block, innermost last.
    scopes: Vec<Vec<Name>>,
    /// Where the blocks of each function being read start in `scopes`
    /// (none: the code of the top level).
    funcs: Vec<usize>,
    /// The function being read, with its name and its number of parameters
    /// (none for one without a name).
    named: Option<(Sym, usize)>,
    /// The values of the top level of the file, and where they are defined.
    values: HashMap<Sym, Span>,
    /// Those that have a value at this point of the file.
    defined: HashSet<Sym>,
    /// A value defined outside of the file (in a file it uses; in the
    /// interactive mode, by an earlier line), and whether the code of the
    /// top level may change it (the interactive mode).
    outside: &'a dyn Fn(Sym) -> bool,
    repl: bool,
    /// In the body of a test.
    test: bool,
}

/// Reads the whole file. `outside`: is this name a value defined outside of
/// the file?
pub(super) fn find(items: &[Item], outside: &dyn Fn(Sym) -> bool, repl: bool) -> Assigned {
    let mut values = HashMap::new();
    for item in items {
        if let Item::Stmt(Stmt::Let(p, _)) = item {
            for (s, sp) in bindings(p) {
                values.entry(s).or_insert(sp);
            }
        }
    }
    let mut w = Walk {
        out: Assigned::default(),
        scopes: Vec::new(),
        funcs: Vec::new(),
        named: None,
        values,
        defined: HashSet::new(),
        outside,
        repl,
        test: false,
    };
    for item in items {
        match item {
            Item::Stmt(Stmt::Fn(def)) => w.func(def),
            Item::Stmt(Stmt::Let(p, e)) => {
                w.expr(e);
                for (s, _) in bindings(p) {
                    if !w.defined.insert(s) || repl && outside(s) {
                        w.out.globals.insert(s);
                    }
                }
            }
            Item::Stmt(Stmt::Expr(e)) => w.expr(e),
            // Like the body of a function.
            Item::Test(_, body, _) => {
                w.funcs.push(w.scopes.len());
                w.scopes.push(Vec::new());
                w.test = true;
                w.body(body);
                w.test = false;
                w.scopes.pop();
                w.funcs.pop();
            }
            Item::Type(_) | Item::Use(_) => {}
        }
    }
    w.out
}

fn bindings(p: &Pattern) -> Vec<(Sym, Span)> {
    let mut b = Vec::new();
    p.bindings(&mut b);
    b
}

impl Walk<'_> {
    fn declare(&mut self, p: &Pattern) {
        let scope = self.scopes.last_mut().expect("a block");
        scope.extend(bindings(p).into_iter().map(|(sym, span)| Name { sym, span, function: false }));
    }

    fn func(&mut self, def: &FnDef) {
        let around = std::mem::replace(&mut self.named, def.name.map(|n| (n, def.arity)));
        self.funcs.push(self.scopes.len());
        for clause in &def.clauses {
            self.scopes.push(Vec::new());
            clause.params.iter().for_each(|p| self.declare(p));
            if let Some(g) = &clause.guard {
                self.expr(g);
            }
            self.body(&clause.body);
            self.scopes.pop();
        }
        self.funcs.pop();
        self.named = around;
    }

    /// A body whose lines share the block of the names before it (the
    /// parameters of a function, the names of a loop).
    fn body(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Block(stmts) => self.stmts(stmts),
            _ => self.expr(e),
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Block(stmts) => {
                self.scopes.push(Vec::new());
                self.stmts(stmts);
                self.scopes.pop();
            }
            ExprKind::Lambda(def) => self.func(def),
            // The body of a loop is written as a function, and runs in the
            // function the loop is in.
            ExprKind::For(list, body) => {
                self.expr(list);
                let ExprKind::Lambda(def) = &body.kind else { return };
                let clause = &def.clauses[0];
                self.scopes.push(Vec::new());
                clause.params.iter().for_each(|p| self.declare(p));
                self.body(&clause.body);
                self.scopes.pop();
            }
            ExprKind::Match(subject, arms) => {
                self.expr(subject);
                for arm in arms {
                    self.scopes.push(Vec::new());
                    self.declare(&arm.pat);
                    if let Some(g) = &arm.guard {
                        self.expr(g);
                    }
                    self.expr(&arm.body);
                    self.scopes.pop();
                }
            }
            _ => each_inner(e, &mut |x| self.expr(x)),
        }
    }

    fn stmts(&mut self, stmts: &[Stmt]) {
        for s in stmts {
            match s {
                Stmt::Let(p, e) => {
                    self.expr(e);
                    // In `f = fn(x) = ... f(...)`, a new `f` is the function itself.
                    let itself = matches!((&p.kind, &e.kind), (PatKind::Bind(_), ExprKind::Lambda(_)));
                    for (s, sp) in bindings(p) {
                        self.give(s, sp, !itself && reads(e, s));
                    }
                }
                Stmt::Expr(e) => self.expr(e),
                Stmt::Fn(def) => {
                    if let Some(sym) = def.name {
                        self.scopes.last_mut().expect("a block").push(Name { sym, span: def.span, function: true });
                    }
                    self.func(def);
                }
            }
        }
    }

    /// `s = value`, at `at`: a new value for a name, or a new name. `read`:
    /// does the value read a `s` defined around it?
    fn give(&mut self, s: Sym, at: Span, read: bool) {
        let start = self.funcs.last().copied().unwrap_or(0);
        if let Some(n) = self.scopes[start..].iter().flatten().rev().find(|n| n.sym == s) {
            if n.function {
                self.out.diags.push(
                    Diagnostic::error(
                        "E011",
                        t!("`{s}` is a function: it keeps its value", "`{s}` est une fonction : elle garde sa valeur"),
                    )
                    .at(at)
                    .label(t!("given another value here", "reçoit une autre valeur ici"))
                    .secondary(n.span, t!("defined as a function here", "définie comme fonction ici"))
                    .help(t!("choose another name for this value", "choisissez un autre nom pour cette valeur")),
                );
            }
            self.out.locals.insert(n.span);
            self.out.sites.insert(at);
            self.out.first.insert(at, n.span);
            return;
        }
        if self.funcs.is_empty() {
            // The code of the top level, in a block: it changes the values
            // of the file defined above.
            if self.defined.contains(&s) || self.repl && (self.outside)(s) {
                self.out.globals.insert(s);
                self.out.sites.insert(at);
                return;
            }
        } else {
            // `count = count + 1` in a function, for a `count` of outside:
            // without this error, it would make a new name, and the one of
            // outside would silently stay as it is.
            let around = self.scopes[..start].iter().flatten().rev().find(|n| n.sym == s).map(|n| n.span);
            let known = around.or(self.values.get(&s).copied());
            if (known.is_some() || (self.outside)(s)) && read {
                // (A function written in a test is a function.)
                let message = if self.test && self.funcs.len() == 1 {
                    t!(
                        "`{s}` is defined outside of this test, which cannot change it",
                        "`{s}` est défini en dehors de ce test, qui ne peut pas le changer"
                    )
                } else {
                    t!(
                        "`{s}` is defined outside of this function, which cannot change it",
                        "`{s}` est défini en dehors de cette fonction, qui ne peut pas le changer"
                    )
                };
                self.out.refused.insert(at);
                let mut d = Diagnostic::error("E011", message).at(at).label(t!("changed here", "changé ici"));
                if let Some(def) = known {
                    d = d.secondary(def, t!("defined here", "défini ici"));
                }
                self.out.diags.push(d.help(if self.test && self.funcs.len() == 1 {
                    t!(
                        "a test has its own names, so that tests do not depend on each other: give this value another name, like\n  new_{s} = ...",
                        "un test a ses propres noms, pour que les tests ne dépendent pas les uns des autres : donnez un autre nom à cette valeur, comme\n  nouveau_{s} = ..."
                    )
                } else if let Some((f, arity)) = self.named {
                    give_back(s, f, arity)
                } else {
                    t!(
                        "a function gives the new value back, and the code that calls it keeps it:\n  {s} = f({s})\nA loop (`for`, `while`) does change the names of the code it is in.",
                        "une fonction renvoie la nouvelle valeur, et le code qui l'appelle la garde :\n  {s} = f({s})\nUne boucle (`for`, `while`), elle, change les noms du code où elle se trouve."
                    )
                }));
            }
        }
        self.scopes.last_mut().expect("a block").push(Name { sym: s, span: at, function: false });
    }
}

/// How the function `f` can change the `s` defined outside of it.
pub(super) fn give_back(s: Sym, f: Sym, arity: usize) -> String {
    let call = if arity == 0 { format!("{f}()") } else { format!("{f}(...)") };
    t!(
        "a function cannot change a `{s}` defined outside of it: make the new value the last line of `{f}`, and keep it where you call it:\n  {s} = {call}",
        "une fonction ne peut pas changer le `{s}` du dehors : faites de la nouvelle valeur la dernière ligne de `{f}`, et gardez-la là où vous l'appelez :\n  {s} = {call}"
    )
}

/// Does `e` read a name `s` defined outside of it? (Not one of its own: a
/// parameter of a function written in it, a name of a case or of a block.)
fn reads(e: &Expr, s: Sym) -> bool {
    let binds = |p: &Pattern| bindings(p).iter().any(|(n, _)| *n == s);
    let func = |def: &FnDef| {
        def.clauses.iter().any(|c| !c.params.iter().any(binds) && (c.guard.as_ref().is_some_and(|g| reads(g, s)) || reads(&c.body, s)))
    };
    match &e.kind {
        ExprKind::Var(n) => *n == s,
        ExprKind::Lambda(def) => func(def),
        ExprKind::Match(subject, arms) => {
            reads(subject, s) || arms.iter().any(|a| !binds(&a.pat) && (a.guard.as_ref().is_some_and(|g| reads(g, s)) || reads(&a.body, s)))
        }
        ExprKind::Block(stmts) => {
            for stmt in stmts {
                match stmt {
                    Stmt::Let(p, x) => {
                        let itself = matches!((&p.kind, &x.kind), (PatKind::Bind(n), ExprKind::Lambda(_)) if *n == s);
                        if !itself && reads(x, s) {
                            return true;
                        }
                        if binds(p) {
                            return false;
                        }
                    }
                    Stmt::Expr(x) if reads(x, s) => return true,
                    Stmt::Fn(def) if def.name == Some(s) => return false,
                    Stmt::Fn(def) if func(def) => return true,
                    Stmt::Expr(_) | Stmt::Fn(_) => {}
                }
            }
            false
        }
        _ => {
            // (`cart.total()` calls the field `total` of `cart`: not a reading
            // of the `total` defined around it.)
            let mut found = false;
            each_inner(e, &mut |x| found = found || reads(x, s));
            found
        }
    }
}

/// Is this function written in steps that change something: a name that
/// gets a new value, a `while`, a `return`, a `?` that leaves a loop? What
/// such code computes is not one expression that becomes simpler and
/// simpler (`rythme steps` runs it in one step).
pub fn fn_changes(def: &FnDef) -> bool {
    let none = |_: Sym| false;
    let mut w = Walk {
        out: Assigned::default(),
        scopes: Vec::new(),
        funcs: Vec::new(),
        named: None,
        values: HashMap::new(),
        defined: HashSet::new(),
        outside: &none,
        repl: false,
        test: false,
    };
    w.func(def);
    !w.out.sites.is_empty() || def.clauses.iter().any(|c| c.guard.as_ref().is_some_and(jumps) || jumps(&c.body))
}

/// The same for code of the top level (the body of a test, with `test`);
/// `value`: is this name a value of the program?
pub fn code_changes(e: &Expr, value: &dyn Fn(Sym) -> bool, test: bool) -> bool {
    let mut w = Walk {
        out: Assigned::default(),
        scopes: Vec::new(),
        funcs: Vec::new(),
        named: None,
        values: HashMap::new(),
        defined: HashSet::new(),
        outside: value,
        repl: true,
        test: false,
    };
    if test {
        w.funcs.push(0);
        w.scopes.push(Vec::new());
        w.body(e);
    } else {
        w.expr(e);
    }
    !w.out.sites.is_empty() || jumps(e)
}

/// Does this code of the top level (a loop, a branch) give a new value to a
/// name of the program? `value`: is this name a value of the program?
pub fn gives_values(e: &Expr, value: &dyn Fn(Sym) -> bool) -> bool {
    let mut w = Walk {
        out: Assigned::default(),
        scopes: Vec::new(),
        funcs: Vec::new(),
        named: None,
        values: HashMap::new(),
        defined: HashSet::new(),
        outside: value,
        repl: true,
        test: false,
    };
    w.expr(e);
    !w.out.globals.is_empty()
}

/// The names of the top level of a file that get a new value: in a line of
/// their own, a loop or a branch.
pub fn changed_values(items: &[Item]) -> HashSet<Sym> {
    find(items, &|_| false, false).globals
}

/// A `while`, a `return`, or a `?` in a loop.
fn jumps(e: &Expr) -> bool {
    fn has_try(e: &Expr) -> bool {
        let mut found = matches!(e.kind, ExprKind::Try(_));
        each_inner(e, &mut |x| found = found || has_try(x));
        found
    }
    let mut found = match &e.kind {
        ExprKind::While(..) | ExprKind::Return(_) => true,
        ExprKind::For(_, body) => has_try(body),
        _ => false,
    };
    each_inner(e, &mut |x| found = found || jumps(x));
    found
}
