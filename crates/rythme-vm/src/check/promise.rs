//! What functions, loops and types promise: `requires n > 0`, `ensures`,
//! `invariant` and `where`.
//!
//! A condition is checked each time the program goes through it: it only
//! computes a value, so that a program does the same thing with and without
//! its promises. It calls functions of the language alone: what a function of
//! the program does is not always known.

use super::types::BOOL;
use super::*;

/// Where a condition is written.
#[derive(Clone, Copy)]
enum Place<'a> {
    Of(PromiseKind),
    /// `where`, in the type with this name.
    Type(&'a TypeDef),
}

impl Place<'_> {
    fn word(self) -> &'static str {
        match self {
            Place::Of(kind) => kind.word(),
            Place::Type(_) => "where",
        }
    }
}

impl Checker<'_> {
    pub(super) fn promise(&mut self, p: &Promise) -> Ty {
        let cond = p.written();
        self.only_computed(cond, Place::Of(p.kind), &mut Vec::new());
        self.scopes.push(Vec::new());
        if let ExprKind::Lambda(def) = &p.cond.kind {
            if p.kind == PromiseKind::Ensures {
                // `result`: what the function gives, with the type written for it.
                let place = def.clauses[0].params[0].span;
                let t = self.written_result.clone().unwrap_or(Ty::Any);
                self.scopes.last_mut().expect("scope").push(Local {
                    sym: Sym::new("result"),
                    span: place,
                    used: true,
                    warn: false,
                    info: None,
                    ty: t,
                    def: None,
                    param: None,
                });
            }
        }
        let t = self.expr(cond);
        let ok = self.condition(cond, &t);
        self.require(cond, BOOL);
        self.pop_scope();
        self.may_fail = true;
        if t == Ty::Never || !ok {
            Ty::Never
        } else {
            Ty::Unit
        }
    }

    /// The names that a loop gives (`x` in `for x in xs`) have no value when
    /// it ends: its invariant cannot speak of them.
    pub(super) fn invariant_names(&mut self, params: &[Pattern], body: &Expr) {
        let mut names = Vec::new();
        params.iter().for_each(|p| p.bindings(&mut names));
        for p in promises(body).filter(|p| p.kind == PromiseKind::Invariant) {
            let Some((s, at)) = name_in(p.written(), &names) else { continue };
            let d = Diagnostic::error(
                "E001",
                t!(
                    "an `invariant` is also checked when the loop ends, where `{s}` has no value",
                    "un `invariant` est vérifié aussi quand la boucle finit, où `{s}` n'a pas de valeur"
                ),
            )
            .at(at)
            .help(t!(
                "speak of what the loop changes: a total, a list being built...",
                "parlez de ce que la boucle change : un total, une liste qui se construit..."
            ));
            self.diags.push(d);
        }
    }

    /// `where value >= 0`, in a type.
    pub(super) fn type_rule(&mut self, t: &TypeDef) {
        let Some(rule) = &t.rule else { return };
        let clause = &rule.clauses[0];
        self.only_computed(&clause.body, Place::Type(t), &mut Vec::new());
        self.scopes.push(Vec::new());
        self.fn_depth += 1;
        for p in &clause.params {
            let PatKind::Bind(s) = p.kind else { continue };
            let ty = p.ty.as_ref().map_or(Ty::Any, |ty| self.written(ty, &annot::Vars::new(), None));
            self.declare_local(s, p.span, false, ty);
        }
        let found = self.expr(&clause.body);
        self.condition(&clause.body, &found);
        self.fn_depth -= 1;
        self.pop_scope();
    }

    /// Reports what a condition cannot contain: anything but a computation
    /// with the functions of the language. `own`: the names of the functions
    /// written in it (`fn(x) = x > 0`).
    fn only_computed(&mut self, e: &Expr, place: Place, own: &mut Vec<Sym>) {
        let refused = |at: Span| {
            Diagnostic::error(
                "E001",
                t!(
                    "the condition of `{}` only computes a value: this cannot be in it",
                    "la condition de `{}` ne fait que calculer une valeur : ceci ne peut pas y être",
                    place.word()
                ),
            )
            .at(at)
        };
        match &e.kind {
            ExprKind::For(..)
            | ExprKind::While(..)
            | ExprKind::Return(_)
            | ExprKind::Break
            | ExprKind::Continue
            | ExprKind::Try(_)
            | ExprKind::Change(_)
            | ExprKind::Promise(_) => {
                self.diags.push(refused(e.span).help(t!(
                    "compute the value in the function, and write here a simple condition: `n > 0`, `len(xs) > 0`",
                    "calculez la valeur dans la fonction, et écrivez ici une condition simple : `n > 0`, `len(xs) > 0`"
                )));
                return;
            }
            ExprKind::Block(stmts) if stmts.iter().any(|s| !matches!(s, Stmt::Expr(_))) || stmts.len() > 1 => {
                self.diags.push(refused(e.span).help(t!(
                    "a condition gives no name a value: `if` and `match` are enough",
                    "une condition ne donne pas de valeur à un nom : `if` et `match` suffisent"
                )));
                return;
            }
            ExprKind::Lambda(def) => {
                let before = own.len();
                let mut names = Vec::new();
                def.clauses.iter().flat_map(|c| &c.params).for_each(|p| p.bindings(&mut names));
                own.extend(names.iter().map(|(s, _)| *s));
                def.clauses.iter().for_each(|c| {
                    c.defaults.iter().chain(&c.guard).chain([&c.body]).for_each(|x| self.only_computed(x, place, own));
                });
                own.truncate(before);
                return;
            }
            ExprKind::Match(subject, arms) => {
                self.only_computed(subject, place, own);
                for arm in arms {
                    let before = own.len();
                    let mut names = Vec::new();
                    arm.pat.bindings(&mut names);
                    own.extend(names.iter().map(|(s, _)| *s));
                    arm.guard.iter().chain([&arm.body]).for_each(|x| self.only_computed(x, place, own));
                    own.truncate(before);
                }
                return;
            }
            ExprKind::Call(f, args) => {
                match &f.kind {
                    ExprKind::Var(s) => self.computing_name(*s, f.span, true, place, own),
                    _ => self.only_computed(f, place, own),
                }
                args.iter().for_each(|a| self.only_computed(a, place, own));
                return;
            }
            ExprKind::Method(recv, name, args, at) => {
                self.computing_name(*name, *at, true, place, own);
                self.only_computed(recv, place, own);
                args.iter().for_each(|a| self.only_computed(a, place, own));
                return;
            }
            // `p.age` where the program has a function `age`: the field.
            ExprKind::Field(_, name, at) if !self.may_be_field(Sym::new(name)) => {
                self.computing_name(Sym::new(name), *at, true, place, own);
            }
            ExprKind::Var(s) => return self.computing_name(*s, e.span, false, place, own),
            ExprKind::Ctor(s) => {
                if let Place::Type(t) = place {
                    if t.variants.iter().any(|v| v.name == *s) {
                        self.diags.push(refused(e.span).help(t!(
                            "`{s}` checks this condition itself: speak of its fields",
                            "`{s}` vérifie lui-même cette condition : parlez de ses champs"
                        )));
                    }
                }
                return;
            }
            _ => {}
        }
        each_inner(e, &mut |x| self.only_computed(x, place, own));
    }

    /// The name `s` in a condition: a value, or a function of the language
    /// that only computes. `called`: `s(...)`.
    fn computing_name(&mut self, s: Sym, at: Span, called: bool, place: Place, own: &[Sym]) {
        let word = place.word();
        let local = own.contains(&s) || self.scopes.iter().flatten().any(|l| l.sym == s);
        let global = || self.own.get(&s).or_else(|| self.know.globals.get(&s));
        let fields = match place {
            Place::Type(t) => t.variants.iter().any(|v| v.fields.contains(&s)),
            Place::Of(kind) => kind == PromiseKind::Ensures && &*s.name() == "result",
        };
        let d = match global().filter(|_| !local && !fields).map(|g| g.kind) {
            // (A function given to this one, or a value of the program.)
            None if !called || !(local || fields) => return,
            Some(GKind::Value) if !called => match place {
                Place::Of(_) => return,
                Place::Type(_) => Diagnostic::error(
                    "E001",
                    t!(
                        "the condition of a type only speaks of its fields, not of `{s}`",
                        "la condition d'un type ne parle que de ses champs, pas de `{s}`"
                    ),
                )
                .at(at)
                .help(t!("write the value itself in the condition", "écrivez la valeur elle-même dans la condition")),
            },
            Some(GKind::Ctor | GKind::CtorValue) => return,
            Some(GKind::Builtin) => {
                let name = s.name();
                if self.know.globals.get(&s).filter(|g| g.kind == GKind::Builtin).and_then(builtin_name).is_some_and(lost::computes_only) {
                    return;
                }
                Diagnostic::error(
                    "E001",
                    t!(
                        "the condition of `{word}` only computes a value: `{name}` does something else",
                        "la condition de `{word}` ne fait que calculer une valeur : `{name}` fait autre chose"
                    ),
                )
                .at(at)
                .help(t!(
                    "a program does the same thing with and without its promises",
                    "un programme fait la même chose avec et sans ses promesses"
                ))
            }
            _ => Diagnostic::error(
                "E001",
                t!(
                    "the condition of `{word}` only calls functions of the language: `{s}` is not one",
                    "la condition de `{word}` n'appelle que des fonctions du langage : `{s}` n'en est pas une"
                ),
            )
            .at(at)
            .help(t!(
                "write the condition itself here, with `and`, `or`, `len`, `all`...",
                "écrivez ici la condition elle-même, avec `and`, `or`, `len`, `all`..."
            )),
        };
        self.diags.push(d);
    }
}

/// The first of `names` that `e` reads, and where.
fn name_in(e: &Expr, names: &[(Sym, Span)]) -> Option<(Sym, Span)> {
    match &e.kind {
        ExprKind::Var(s) => names.iter().any(|(n, _)| n == s).then_some((*s, e.span)),
        ExprKind::Lambda(def) => {
            let clause = &def.clauses[0];
            let mut own = Vec::new();
            clause.params.iter().for_each(|p| p.bindings(&mut own));
            let rest: Vec<(Sym, Span)> = names.iter().filter(|(n, _)| !own.iter().any(|(o, _)| o == n)).copied().collect();
            name_in(&clause.body, &rest)
        }
        _ => {
            let mut found = None;
            each_inner(e, &mut |x| found = found.or_else(|| name_in(x, names)));
            found
        }
    }
}
