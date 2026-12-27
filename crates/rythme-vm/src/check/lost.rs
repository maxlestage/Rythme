//! What a program loses without a word: the result of a call that changes
//! nothing, an error, a task, the new value of a name that ends with its
//! function, a `return` that leaves less than its author thinks, a function
//! that is never called, a loop that never runs.
//!
//! These are warnings about programs that run: each one is given only when
//! the code surely does less than it says.

use std::collections::HashSet;
use std::rc::Rc;

use super::kept::Name;
use super::{builtin_name, each_inner, literal, may_be_equal, Checker, GKind, WITHOUT_EFFECT};
use crate::ast::*;
use crate::builtins::Category;
use crate::diagnostic::{Diagnostic, Fix};
use crate::source::Span;
use crate::suggest::by_index;
use crate::symbol::Sym;
use crate::types::{self, Outcome, Ty, DATA, DICT, LIST, OPTION, RECORD, RESULT, SET, UNIT};

/// Like [`WITHOUT_EFFECT`], but they may stop the program on a bad value: a
/// line that calls one of them on a name (`sort(notes)`) was meant to change it.
const MEANT_TO_CHANGE: &[&str] =
    &["sort", "set_at", "insert_at", "remove_at", "take", "drop", "flatten", "replace", "replace_first", "union"];

/// The same, for those that call a function: only when it has no effect.
const MEANT_TO_CHANGE_WITH: &[&str] = &["map", "filter", "reject", "sort_by", "sort_by_desc"];

/// How a function ends, for the calls that lose a part of what it gives.
pub(super) struct Ends {
    /// It uses `?` but its last line gives a plain value: the constructor
    /// that is missing (`Some`), the place of that value, and its type.
    plain: Option<(&'static str, Span, Ty)>,
    /// Where it may leave with an `Err(...)`, when its last line gives something else.
    fails: Option<Span>,
}

/// Every name that a file defines, anywhere.
pub(super) fn bound_names(items: &[Item]) -> HashSet<Sym> {
    fn pattern(p: &Pattern, out: &mut HashSet<Sym>) {
        let mut names = Vec::new();
        p.bindings(&mut names);
        out.extend(names.into_iter().map(|(s, _)| s));
    }
    fn stmt(s: &Stmt, out: &mut HashSet<Sym>) {
        match s {
            Stmt::Let(p, e) => {
                pattern(p, out);
                expr(e, out);
            }
            Stmt::Expr(e) => expr(e, out),
            Stmt::Fn(def) => func(def, out),
        }
    }
    fn func(def: &FnDef, out: &mut HashSet<Sym>) {
        out.extend(def.name);
        for c in &def.clauses {
            c.params.iter().for_each(|p| pattern(p, out));
            c.defaults.iter().chain(&c.guard).for_each(|g| expr(g, out));
            expr(&c.body, out);
        }
    }
    fn expr(e: &Expr, out: &mut HashSet<Sym>) {
        match &e.kind {
            ExprKind::Block(stmts) => stmts.iter().for_each(|s| stmt(s, out)),
            ExprKind::Lambda(def) => func(def, out),
            _ => {
                if let ExprKind::Match(_, arms) = &e.kind {
                    arms.iter().for_each(|a| pattern(&a.pat, out));
                }
                each_inner(e, &mut |x| expr(x, out));
            }
        }
    }
    let mut out = HashSet::new();
    for item in items {
        match item {
            Item::Stmt(s) => stmt(s, &mut out),
            Item::Test(_, body, _) => expr(body, &mut out),
            Item::Type(_) | Item::Use(_) => {}
        }
    }
    out
}

/// Surely a Result, which may be an `Err(...)`.
pub(super) fn may_be_err(t: &Ty) -> bool {
    matches!(t, Ty::Data(d) if d.kind() == RESULT && d.ctors.as_ref().is_none_or(|cs| cs.iter().any(|(c, _)| &*c.name() == "Err")))
}

/// May this be a `Some(...)` or an `Ok(...)`?
fn may_be_wrapped(t: &Ty) -> bool {
    match t {
        Ty::Data(d) if matches!(d.kind(), OPTION | RESULT) => {
            d.ctors.as_ref().is_none_or(|cs| cs.iter().any(|(c, _)| matches!(&*c.name(), "Some" | "Ok")))
        }
        t => t.kinds() & (OPTION | RESULT) != 0,
    }
}

/// `None`, `false`, `:ok`: a function written to do nothing, or not written yet.
fn does_nothing(def: &FnDef) -> bool {
    def.clauses.iter().all(|c| {
        let mut e = &c.body;
        while let ExprKind::Block(stmts) = &e.kind {
            let [Stmt::Expr(only)] = stmts.as_slice() else { return false };
            e = only;
        }
        if let ExprKind::Call(f, args) = &e.kind {
            // `Ok(())`.
            return matches!(f.kind, ExprKind::Ctor(_)) && args.iter().all(|a| matches!(a.kind, ExprKind::Unit));
        }
        matches!(e.kind, ExprKind::Unit | ExprKind::Bool(_) | ExprKind::Symbol(_) | ExprKind::Ctor(_))
    })
}

/// Is what a function gives a new version of its argument (`xs = add(xs 2)`),
/// a value of the same kind that holds others? Two numbers prove nothing: `area(w h)`.
fn new_version(argument: &Ty, gives: &Ty) -> bool {
    let same = |a: &Ty, b: &Ty| {
        let known = |t: &Ty| t.is_known() && *t != Ty::Never;
        !(known(a) && known(b)) || a.kinds() & b.kinds() != 0
    };
    argument.is_known()
        && match (argument, gives) {
            (Ty::List(a), Ty::List(b)) | (Ty::Set(a), Ty::Set(b)) => same(a, b),
            (Ty::Data(a), Ty::Data(b)) => a.name == b.name,
            (Ty::Record(a), Ty::Record(b)) => a.fields.iter().all(|(k, _)| b.get(k).is_some()),
            _ => argument.kinds() & gives.kinds() & (LIST | DICT | SET | RECORD) != 0,
        }
}

/// The code of `span`, when it is short and on one line.
pub(super) fn written(span: Span) -> Option<String> {
    let file = crate::source::get(span.file)?;
    let text = file.text.get(span.start as usize..span.end as usize)?;
    (text.len() <= 60 && !text.contains('\n')).then(|| text.to_string())
}

/// The last expression of a body: what the body gives.
fn last_expr(mut e: &Expr) -> Option<&Expr> {
    while let ExprKind::Block(stmts) = &e.kind {
        let Some(Stmt::Expr(last)) = stmts.last() else { return None };
        e = last;
    }
    Some(e)
}

/// `x.a?.b`, as in other languages: how to read `a` then `b`, which may be missing.
pub(super) fn path_help(e: &Expr, x: &Expr, t: &Ty) -> Option<String> {
    if !t.is_known() || !t.never(OPTION | RESULT) {
        return None;
    }
    let mut path: Vec<String> = Vec::new();
    let mut root = x;
    while let ExprKind::Field(inner, name, _) = &root.kind {
        path.insert(0, name.to_string());
        root = inner;
    }
    let ExprKind::Var(root) = root.kind else { return None };
    let file = crate::source::get(e.span.file)?;
    let mut rest = file.text.get(e.span.end as usize..)?;
    let before = path.len();
    while let Some(after) = rest.strip_prefix('.') {
        let end = after.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(after.len());
        if end == 0 || after[end..].starts_with('(') {
            break;
        }
        path.push(after[..end].to_string());
        rest = after[end..].strip_prefix('?').unwrap_or(&after[end..]);
    }
    if path.len() == before {
        return None;
    }
    let path = path.iter().map(|p| format!("\"{p}\"")).collect::<Vec<_>>().join(" ");
    Some(t!(
        "to read a path that may be missing, write `dig({root} [{path}])`: it gives `Some(value)` or `None`",
        "pour lire un chemin qui peut manquer, écrivez `dig({root} [{path}])` : cela donne `Some(valeur)` ou `None`"
    ))
}

/// A program that only defines things, one of them a function `main` that
/// nothing calls: it does nothing at all. `None` for any other.
pub fn main_never_called(items: &[Item]) -> Option<Diagnostic> {
    fn uses(e: &Expr, s: Sym) -> bool {
        let mut found = matches!(&e.kind, ExprKind::Var(n) | ExprKind::Method(_, n, _, _) if *n == s)
            || matches!(&e.kind, ExprKind::Field(_, n, _) if **n == *s.name());
        each_inner(e, &mut |x| found = found || uses(x, s));
        found
    }
    let main = Sym::new("main");
    let mut found: Option<&FnDef> = None;
    for item in items {
        match item {
            Item::Stmt(Stmt::Fn(def)) => {
                if def.clauses.iter().any(|c| uses(&c.body, main) || c.defaults.iter().chain(&c.guard).any(|g| uses(g, main))) {
                    return None;
                }
                if def.name == Some(main) && def.min_arity() == 0 {
                    found = Some(def);
                }
            }
            // A value written in the code, or made of them.
            Item::Stmt(Stmt::Let(_, e)) if literal(e).is_some() => {}
            Item::Type(_) | Item::Use(_) => {}
            _ => return None,
        }
    }
    let def = found?;
    let call = if def.is_async { "await main()" } else { "main()" };
    Some(Diagnostic::warning("W001", t!("`main` is never called", "`main` n'est jamais appelée")).at(def.span).help(t!(
        "a program runs its lines from top to bottom, and does not call `main` by itself: add a last line\n  {call}",
        "un programme exécute ses lignes de haut en bas, et n'appelle pas `main` tout seul : ajoutez une dernière ligne\n  {call}"
    )))
}

impl Checker<'_> {
    /// The built-in function that `s` surely means, everywhere in the file.
    pub(super) fn surely_builtin(&self, s: Sym) -> Option<&'static str> {
        if self.bound.contains(&s) {
            return None;
        }
        self.know.globals.get(&s).filter(|g| g.kind == GKind::Builtin).and_then(builtin_name)
    }

    /// May `value.name` be a field of a record, or of a value of a type?
    pub(super) fn may_be_field(&self, name: Sym) -> bool {
        self.record_fields.contains(&*name.name()) || self.ctors.values().any(|c| c.fields.contains(&name))
    }

    fn push_once(&mut self, d: Diagnostic) {
        if !self.diags.iter().any(|o| o.code == d.code && o.span == d.span) {
            self.diags.push(d);
        }
    }

    // ----- names that get new values --------------------------------------

    fn name_of(&self, e: &Expr) -> Option<Name> {
        let ExprKind::Var(s) = e.kind else { return None };
        if let Some(l) = self.scopes.iter().flatten().rev().find(|l| l.sym == s) {
            return Some(Name::Local(l.span));
        }
        (self.own.get(&s).is_some_and(|g| g.kind == GKind::Value) && !self.know.globals.contains_key(&s)).then_some(Name::Global(s))
    }

    /// The type of `e`; for a name that gets new values, the kind they all have.
    pub(super) fn kept_kind(&self, e: &Expr, t: &Ty) -> Ty {
        if *t != Ty::Any {
            return t.clone();
        }
        self.name_of(e).and_then(|n| self.kept.kinds.get(&n)).cloned().unwrap_or(Ty::Any)
    }

    /// `tries = 0`, then `tries = input("? ")`: none of these values is ever
    /// equal to `other` (4). What gives one of another kind, and where.
    pub(super) fn never_given(&self, e: &Expr, t: &Ty, other: &Expr, ot: &Ty) -> Option<(Ty, Span)> {
        if *t != Ty::Any || !ot.is_known() {
            return None;
        }
        let values = self.kept.mixed.get(&self.name_of(e)?)?;
        let mut found = None;
        for v in values {
            if !may_be_equal(&v.ty, ot) {
                found.get_or_insert((v.ty.clone(), v.at));
            } else if !matches!((&v.literal, literal(other)), (Some(a), Some(b)) if !a.equals(&b)) {
                return None;
            }
        }
        found
    }

    /// `names.push(x)` for a `names` that gets new values, all lists: surely
    /// the function `push`, not a field of a record.
    pub(super) fn lost_on_kept(&mut self, recv: &Expr, name: Sym, args: &[Expr], span: Span) {
        let t = self.kept_kind(recv, &Ty::Any);
        if self.in_test() || !t.is_known() || !t.never(RECORD | DATA) {
            return;
        }
        let Some(b) = self.surely_builtin(name) else { return };
        let exprs: Vec<&Expr> = std::iter::once(recv).chain(args).collect();
        if !(WITHOUT_EFFECT.contains(&b) || self.changes_nothing(b, &exprs)) {
            return;
        }
        let Some(f) = crate::builtins::lookup(b).filter(|f| (f.min..=f.max).contains(&exprs.len())) else { return };
        let mut tys = vec![Ty::Any; exprs.len()];
        tys[0] = t.clone();
        if let Some(Outcome::Gives(gives)) = types::builtin_call(f.name, &tys) {
            self.pure_calls.insert(span, (b, gives.kinds() & t.kinds() != 0));
        }
    }

    // ----- code that only computes ----------------------------------------

    /// Is this call to a built-in function, on a name, one that people write
    /// to change that name (`sort(notes)`, `notes.filter(fn(n) = n > 9)`)?
    pub(super) fn changes_nothing(&self, b: &'static str, exprs: &[&Expr]) -> bool {
        fn on_a_name(e: &Expr) -> bool {
            match &e.kind {
                ExprKind::Var(_) => true,
                ExprKind::Field(x, ..) | ExprKind::Index(x, _) => on_a_name(x),
                _ => false,
            }
        }
        !self.in_test()
            && exprs.first().is_some_and(|e| on_a_name(e))
            && (MEANT_TO_CHANGE.contains(&b)
                || MEANT_TO_CHANGE_WITH.contains(&b) && exprs.get(1).is_some_and(|f| self.computing_function(f, false)))
    }

    /// In a test, a call alone may be there to check that it does not stop
    /// the program, or that it changes nothing; an error is seen by what follows.
    fn in_test(&self) -> bool {
        self.running.iter().any(|f| f.test)
    }

    /// Does this function, given to another one, surely only compute a value?
    fn computing_function(&self, f: &Expr, strict: bool) -> bool {
        match &f.kind {
            ExprKind::Lambda(def) => self.computing_def(def, strict),
            ExprKind::Var(s) => self.surely_builtin(*s).is_some_and(|b| only_computes(b, strict)),
            ExprKind::Ctor(_) => true,
            _ => false,
        }
    }

    fn computing_def(&self, def: &FnDef, strict: bool) -> bool {
        !def.is_async && def.clauses.iter().all(|c| c.defaults.iter().chain(&c.guard).chain([&c.body]).all(|e| self.computes(e, strict)))
    }

    /// Does this code surely only compute a value, with no effect? `strict`:
    /// nor may it be there to stop the program on a bad value.
    fn computes(&self, e: &Expr, strict: bool) -> bool {
        let inner = |e: &Expr| {
            let mut all = true;
            each_inner(e, &mut |x| all = all && self.computes(x, strict));
            all
        };
        let call = |f: Sym, args: &[&Expr]| {
            let Some(b) = self.surely_builtin(f).filter(|b| only_computes(b, strict)) else { return false };
            args.iter().enumerate().all(|(i, a)| match types::callback(b, i, &[]) {
                Some(_) => self.computing_function(a, strict),
                None => self.computes(a, strict),
            })
        };
        match &e.kind {
            ExprKind::Lambda(_) => true,
            ExprKind::Try(_) | ExprKind::Return(_) | ExprKind::While(..) | ExprKind::Break | ExprKind::Continue | ExprKind::Promise(_) => {
                false
            }
            ExprKind::Index(..) => !strict && inner(e),
            ExprKind::For(list, body) => {
                self.computes(list, strict) && matches!(&body.kind, ExprKind::Lambda(def) if self.computing_def(def, strict))
            }
            ExprKind::Block(stmts) => stmts.iter().all(|s| match s {
                Stmt::Let(_, x) | Stmt::Expr(x) => self.computes(x, strict),
                Stmt::Fn(_) => true,
            }),
            ExprKind::Call(f, args) => match &f.kind {
                ExprKind::Var(f) => call(*f, &args.iter().collect::<Vec<_>>()),
                ExprKind::Ctor(_) => args.iter().all(|a| self.computes(a, strict)),
                _ => false,
            },
            ExprKind::Method(x, f, args, _) => !self.may_be_field(*f) && call(*f, &std::iter::once(&**x).chain(args).collect::<Vec<_>>()),
            ExprKind::Field(x, name, _) => {
                let name = Sym::new(name);
                if self.may_be_field(name) || !self.may_call(&name.name()) {
                    !self.bound.contains(&name) && self.computes(x, strict)
                } else {
                    call(name, &[x])
                }
            }
            _ => inner(e),
        }
    }

    // ----- calls whose result is lost -------------------------------------

    /// The function of the program that a call of `s` runs here, and what it gives.
    fn function_of(&self, s: Sym) -> Option<(Rc<FnDef>, Ty)> {
        if let Some(l) = self.scopes.iter().flatten().rev().find(|l| l.sym == s) {
            return l.def.clone().map(|def| (def, l.ty.ret()));
        }
        self.own.get(&s).filter(|g| g.kind == GKind::Func)?;
        Some((self.fn_defs.get(&s)?.clone(), self.gtypes.get(&s)?.ret()))
    }

    /// The last line of a file: its value is not shown, but it was perhaps
    /// written for nothing else; only what it hides is said.
    pub(super) fn lost_failure(&mut self, e: &Expr) {
        self.last_line = true;
        self.lost_result(e);
        self.last_line = false;
    }

    /// A call, alone on its line, that is not one of a built-in function
    /// without effect: its error, its task, or all that it does may be lost.
    pub(super) fn lost_call(&mut self, e: &Expr, hidden: &[(Sym, Span)]) {
        if self.know.all_is_shown || self.in_test() {
            return;
        }
        let (s, args): (Sym, Vec<&Expr>) = match &e.kind {
            ExprKind::Call(f, args) => match f.kind {
                ExprKind::Var(f) => (f, args.iter().collect()),
                _ => return,
            },
            ExprKind::Method(x, f, args, _) if !self.may_be_field(*f) => (*f, std::iter::once(&**x).chain(args).collect()),
            ExprKind::Field(x, f, _) if !self.may_be_field(Sym::new(f)) => (Sym::new(f), vec![x]),
            _ => return,
        };
        let call = written(e.span).unwrap_or_else(|| format!("{s}(...)"));
        if let Some(b) = self.surely_builtin(s) {
            // (`delete_file` often fails only because there is nothing to delete.)
            let made = match b {
                "write_file" | "append_file" | "create_folder" | "write_bytes" => args.first(),
                "copy_file" | "move_file" => args.get(1),
                "run" => None,
                _ => return,
            };
            if !made.is_some_and(|p| self.used_below(e.span, p)) {
                self.lost_error(e.span, s, &call, None);
            }
            return;
        }
        let Some((def, ret)) = self.function_of(s) else { return };
        if def.is_async {
            self.lost_task(e, s, &call);
        } else if may_be_err(&ret) {
            let deletes = |c: &Rc<Clause>| {
                matches!(last_expr(&c.body).map(|e| &e.kind), Some(ExprKind::Call(f, _))
                    if matches!(f.kind, ExprKind::Var(f) if self.surely_builtin(f) == Some("delete_file")))
            };
            if !def.clauses.iter().all(deletes) && !self.says_why(&def) {
                self.lost_error(e.span, s, &call, None);
            }
        } else if let Some(at) = self.ends.get(&def.span).and_then(|x| x.fails) {
            if !self.says_why(&def) {
                self.lost_error(e.span, s, &call, Some(at));
            }
        } else if !self.last_line && def.takes(args.len()) && !does_nothing(&def) && self.computing_def(&def, true) {
            // What it gives for these arguments.
            let tys: Vec<Ty> = args.iter().map(|a| self.type_of_argument(a)).collect();
            let (ret, error) = self.check_again(&def, &args, &tys);
            if error.is_some() || !ret.is_known() || !ret.never(UNIT) {
                return;
            }
            let changed = args.iter().zip(&tys).find_map(|(a, t)| {
                let ExprKind::Var(n) = a.kind else { return None };
                (new_version(t, &ret) && self.can_change(n) && !hidden.iter().any(|(h, _)| *h == n)).then_some(n)
            });
            let d = super::result_lost(&s.shown().to_string(), &def.signature(), changed.map(|n| (n, call)));
            self.diags.push(d.at(e.span));
        }
    }

    /// The type of a name, or of a value written in the code.
    fn type_of_argument(&self, e: &Expr) -> Ty {
        let ExprKind::Var(s) = e.kind else { return literal(e).map_or(Ty::Any, |v| Ty::of_value(&v)) };
        let t = match self.scopes.iter().flatten().rev().find(|l| l.sym == s) {
            Some(l) => l.ty.clone(),
            None => self.gtypes.get(&s).cloned().unwrap_or(Ty::Any),
        };
        self.kept_kind(e, &t)
    }

    /// `through`: where the function leaves with an error, while its last
    /// line does not give a Result.
    fn lost_error(&mut self, span: Span, s: Sym, call: &str, through: Option<Span>) {
        let mut d = Diagnostic::warning("W008", t!("if `{s}` fails, nothing says so", "si `{s}` échoue, rien ne le dit"))
            .at(span)
            .label(t!("this may give an `Err(...)`, which is lost", "ceci peut donner un `Err(...)`, qui est perdu"));
        d = match through {
            Some(at) => d.secondary(at, t!("the error may come from here", "l'erreur peut venir d'ici")).help(t!(
                "to stop the program with the reason, make the last line of `{s}` an `Ok(...)` (`Ok(())` if it has nothing to give), then write:\n  unwrap({call})",
                "pour arrêter le programme en disant pourquoi, faites de la dernière ligne de `{s}` un `Ok(...)` (`Ok(())` si elle n'a rien à donner), puis écrivez :\n  unwrap({call})"
            )),
            None => d.help(t!(
                "to stop the program with the reason, write:\n  unwrap({call})\nTo go on, handle both cases with `match`; to ignore an error on purpose: `_ = {call}`",
                "pour arrêter le programme en disant pourquoi, écrivez :\n  unwrap({call})\nPour continuer, traitez les deux cas avec `match` ; pour ignorer une erreur exprès : `_ = {call}`"
            )),
        };
        self.diags.push(d);
    }

    /// Only for the lines of the top level, and for a task that ends: one
    /// that works beside a program that goes on (a server, a window, an
    /// endless loop) is left alone.
    fn lost_task(&mut self, e: &Expr, s: Sym, call: &str) {
        if self.repl || !self.running.is_empty() || e.span.start < self.reach.goes_on {
            return;
        }
        // One that sends in a channel is waited for there.
        let inner: Vec<&Expr> = match &e.kind {
            ExprKind::Call(_, args) => args.iter().collect(),
            ExprKind::Method(x, _, args, _) => std::iter::once(&**x).chain(args).collect(),
            _ => Vec::new(),
        };
        if inner.iter().any(|x| self.type_of_argument(x).sent().is_some()) {
            return;
        }
        let call = if matches!(e.kind, ExprKind::Call(..)) { format!("await {call}") } else { format!("await({call})") };
        self.diags.push(
            Diagnostic::warning("W008", t!("the task of `{s}` is never awaited", "la tâche de `{s}` n'est jamais attendue"))
                .at(e.span)
                .label(t!(
                    "stopped if the program ends first, and its error is lost",
                    "arrêtée si le programme finit avant elle, et son erreur est perdue"
                ))
                .help(t!(
                    "to wait until it is done, write:\n  {call}\nTo leave it alone on purpose: `_ = ...`",
                    "pour attendre qu'elle ait fini, écrivez :\n  {call}\nPour la laisser seule exprès : `_ = ...`"
                )),
        );
    }

    // ----- functions that are not called ----------------------------------

    /// `jouer`, alone: when it is a function, how to call it.
    pub(super) fn function_help(&self, e: &Expr) -> Option<String> {
        let ExprKind::Var(s) = e.kind else { return None };
        let arity = |t: &Ty| match t {
            Ty::Func(f) => f.arity,
            _ => None,
        };
        let (min, _) = if let Some(l) = self.scopes.iter().flatten().rev().find(|l| l.sym == s) {
            l.info.as_ref().and_then(|g| g.arity).or(arity(&l.ty))
        } else if let Some(g) = self.own.get(&s) {
            match g.kind {
                GKind::Func => g.arity,
                GKind::Value => arity(self.gtypes.get(&s)?),
                _ => None,
            }
        } else {
            self.know.globals.get(&s).filter(|g| matches!(g.kind, GKind::Func | GKind::Builtin))?.arity
        }?;
        let call = if min == 0 { format!("{s}()") } else { format!("{s}(...)") };
        Some(t!("`{s}` is a function: to call it, write `{call}`", "`{s}` est une fonction : pour l'appeler, écrivez `{call}`"))
    }

    /// The last line of a file, when it is only the name of a function.
    pub(super) fn not_called(&mut self, e: &Expr) {
        let (ExprKind::Var(s), Some(help)) = (&e.kind, self.function_help(e)) else { return };
        self.diags.push(
            Diagnostic::warning("W008", t!("`{s}` is not called", "`{s}` n'est pas appelée"))
                .at(e.span)
                .label(t!("this line does nothing", "cette ligne ne fait rien"))
                .help(help),
        );
    }

    // ----- names and functions --------------------------------------------

    /// The `s` defined outside of the function being checked, if any: the
    /// function cannot change it.
    pub(super) fn outside(&self, s: Sym) -> Option<Span> {
        let f = self.running.last().filter(|f| !f.test)?;
        match self.scopes[..f.scope].iter().flatten().rev().find(|l| l.sym == s) {
            Some(l) => l.info.is_none().then_some(l.span),
            None => self.own.get(&s).filter(|g| g.kind == GKind::Value)?.span,
        }
    }

    /// How the running function can change the `s` of outside.
    pub(super) fn give_back_help(&self, s: Sym) -> Option<String> {
        let f = self.running.last()?.name;
        let Some((f, (def, _))) = f.and_then(|f| Some((f, self.function_of(f)?))) else {
            return Some(t!(
                "a function gives the new value back, and the code that calls it keeps it:\n  {s} = f({s})\nA loop (`for`, `while`) does change the names of the code it is in.",
                "une fonction renvoie la nouvelle valeur, et le code qui l'appelle la garde :\n  {s} = f({s})\nUne boucle (`for`, `while`), elle, change les noms du code où elle se trouve."
            ));
        };
        Some(super::assign::give_back(s, f, def.arity))
    }

    /// `done = true` in a function, for a `done` of outside: a new name,
    /// that nothing uses.
    pub(super) fn name_of_outside(&self, s: Sym, at: Span) -> Option<Diagnostic> {
        let outside = self.outside(s).filter(|_| self.plain_names.contains(&at))?;
        Some(
            Diagnostic::warning(
                "W001",
                t!(
                    "this `{s}` is a new name of the function, and nothing uses it",
                    "ce `{s}` est un nouveau nom, propre à la fonction, et rien ne l'utilise"
                ),
            )
            .at(at)
            .secondary(outside, t!("this `{s}` stays as it is", "ce `{s}` reste comme il est"))
            .help(self.give_back_help(s)?),
        )
    }

    /// Functions whose last line gives a new value to one of their names,
    /// which nothing uses: `list = set_at(list i 0)`, in the loop that ends
    /// the function, changes nothing for the code that calls it.
    pub(super) fn lost_values(&mut self, items: &[Item]) {
        let mut found = Vec::new();
        for item in items {
            match item {
                Item::Stmt(Stmt::Let(_, e) | Stmt::Expr(e)) => self.functions_in(e, &mut found),
                Item::Stmt(Stmt::Fn(def)) => self.ends_of(def, &mut found),
                Item::Test(_, body, _) => self.functions_in(body, &mut found),
                Item::Type(_) | Item::Use(_) => {}
            }
        }
        let mut turns = Vec::new();
        for item in items {
            match item {
                Item::Stmt(Stmt::Let(_, e) | Stmt::Expr(e)) => self.lost_turns(e, None, &mut turns),
                Item::Test(_, body, _) => self.lost_turns(body, None, &mut turns),
                Item::Stmt(Stmt::Fn(def)) => def.clauses.iter().for_each(|c| self.lost_turns(&c.body, Some(c), &mut turns)),
                Item::Type(_) | Item::Use(_) => {}
            }
        }
        turns.into_iter().for_each(|d| self.push_once(d));
        for (s, at) in found {
            self.push_once(
                Diagnostic::warning(
                    "W001",
                    t!(
                        "the new value of `{s}` is lost when the function ends",
                        "la nouvelle valeur de `{s}` est perdue à la fin de la fonction"
                    ),
                )
                .at(at)
                .help(t!(
                    "to give it back, add a last line to the function, just before its `end`:\n  {s}",
                    "pour la renvoyer, ajoutez une dernière ligne à la fonction, juste avant son `end` :\n  {s}"
                )),
            );
        }
    }

    /// `for e in enemies do e.hp -= 1`: a name of the loop gets a new value,
    /// which the next turn forgets, and the list stays as it is. `inside`:
    /// the function around the loop, if any.
    fn lost_turns(&self, e: &Expr, inside: Option<&Clause>, out: &mut Vec<Diagnostic>) {
        let (list, body) = match &e.kind {
            ExprKind::For(list, body) => (list, body),
            ExprKind::Lambda(def) => return def.clauses.iter().for_each(|c| self.lost_turns(&c.body, Some(c), out)),
            ExprKind::Block(stmts) => {
                return stmts.iter().for_each(|s| match s {
                    Stmt::Let(_, x) | Stmt::Expr(x) => self.lost_turns(x, inside, out),
                    Stmt::Fn(def) => def.clauses.iter().for_each(|c| self.lost_turns(&c.body, Some(c), out)),
                })
            }
            _ => return each_inner(e, &mut |x| self.lost_turns(x, inside, out)),
        };
        self.lost_turns(list, inside, out);
        let ExprKind::Lambda(def) = &body.kind else { return };
        let turn = &def.clauses[0];
        self.lost_turns(&turn.body, inside, out);
        let mut names = Vec::new();
        turn.params.iter().for_each(|p| p.bindings(&mut names));
        let mut given = Vec::new();
        self.given_in(&turn.body, &mut given);
        for (s, first) in names {
            let own = |at: &Span| self.assigned.first.get(at) == Some(&first);
            let Some((_, at, x)) = given.iter().rev().find(|(n, at, _)| *n == s && own(at)) else { continue };
            let ExprKind::Change(change) = &x.kind else { continue };
            let values: Vec<&Expr> = given.iter().filter(|(n, ..)| *n == s).map(|(_, _, x)| *x).collect();
            if read_after(&turn.body, s, x, &values) {
                continue;
            }
            // `.hp -= 1`, to write after the element of the list.
            let part = crate::kinds::written(x.span).and_then(|t| Some(t.strip_prefix(&*s.name())?.to_string()));
            let code = part.as_ref().and_then(|part| in_list(list, &turn.params, s, part, |xs| self.changes_here(xs, inside)));
            let part = crate::kinds::written(Span { start: change.from.span.end, ..change.target() }).unwrap_or_else(|| ".x".into());
            out.push(
                Diagnostic::warning(
                    "W001",
                    t!(
                        "the new value of `{s}` is lost at the next turn of the loop",
                        "la nouvelle valeur de `{s}` est perdue au tour suivant de la boucle"
                    ),
                )
                .at(*at)
                .help(match code {
                    Some((xs, code)) => t!(
                        "`{s}` is a name of its own; to change `{xs}` itself, write:\n  {code}",
                        "`{s}` est un nom à part ; pour changer `{xs}`, écrivez :\n  {code}"
                    ),
                    None => t!(
                        "`{s}` is a name of its own: what the loop goes through stays as it is. Change it by its index, like `xs[i]{part}`, or build a new list with `map`",
                        "`{s}` est un nom à part : ce que la boucle parcourt reste comme il est. Changez-le par son indice, comme `xs[i]{part}`, ou construisez une nouvelle liste avec `map`"
                    ),
                }),
            );
        }
    }

    /// Whether the code of the function `inside` (or of the top level) can
    /// give a new value to `xs`.
    fn changes_here(&self, xs: Sym, inside: Option<&Clause>) -> bool {
        let Some(c) = inside else { return self.own.get(&xs).is_some_and(|g| g.kind == GKind::Value) };
        let mut own = Vec::new();
        c.params.iter().for_each(|p| p.bindings(&mut own));
        if let ExprKind::Block(stmts) = &c.body.kind {
            stmts.iter().for_each(|s| {
                if let Stmt::Let(p, _) = s {
                    p.bindings(&mut own);
                }
            });
        }
        own.iter().any(|(s, _)| *s == xs)
    }

    fn functions_in(&self, e: &Expr, out: &mut Vec<(Sym, Span)>) {
        match &e.kind {
            ExprKind::Lambda(def) => self.ends_of(def, out),
            ExprKind::Block(stmts) => {
                for s in stmts {
                    match s {
                        Stmt::Let(_, x) | Stmt::Expr(x) => self.functions_in(x, out),
                        Stmt::Fn(def) => self.ends_of(def, out),
                    }
                }
            }
            // The body of a loop is written as a function, but is not one.
            ExprKind::For(list, body) => {
                self.functions_in(list, out);
                if let ExprKind::Lambda(def) = &body.kind {
                    def.clauses.iter().for_each(|c| self.functions_in(&c.body, out));
                }
            }
            _ => each_inner(e, &mut |x| self.functions_in(x, out)),
        }
    }

    fn ends_of(&self, def: &FnDef, out: &mut Vec<(Sym, Span)>) {
        for c in &def.clauses {
            c.defaults.iter().chain(&c.guard).for_each(|g| self.functions_in(g, out));
            self.functions_in(&c.body, out);
            let ExprKind::Block(stmts) = &c.body.kind else { continue };
            let Some(last) = stmts.last() else { continue };
            // The names of the function that its last line can still give.
            let mut params = Vec::new();
            c.params.iter().for_each(|p| p.bindings(&mut params));
            let mut own = Vec::new();
            for s in stmts {
                if let Stmt::Let(p, _) = s {
                    p.bindings(&mut own);
                }
            }
            let mut lost = Vec::new();
            self.lost_at_end(last, &mut lost);
            // (Said once, for the first name.)
            out.extend(lost.into_iter().find(|(s, at)| {
                let Some(first) = self.assigned.first.get(at) else { return false };
                // Never read at all: said as an unused name.
                params.iter().any(|(_, p)| p == first) || own.iter().any(|(_, p)| p == first) && reads(&c.body, *s, &[]) > 0
            }));
        }
    }

    /// The names that get a new value in the last statement of a function, for nothing.
    fn lost_at_end(&self, last: &Stmt, out: &mut Vec<(Sym, Span)>) {
        let e = match last {
            Stmt::Let(p, e) => {
                if let PatKind::Bind(s) = p.kind {
                    if self.assigned.sites.contains(&p.span) && self.computes(e, false) {
                        out.push((s, p.span));
                    }
                }
                return;
            }
            Stmt::Expr(e) => e,
            Stmt::Fn(_) => return,
        };
        self.lost_at_end_of(e, out);
    }

    fn lost_at_end_of(&self, e: &Expr, out: &mut Vec<(Sym, Span)>) {
        let (region, body) = match &e.kind {
            ExprKind::Block(stmts) => {
                if let Some(last) = stmts.last() {
                    self.lost_at_end(last, out);
                }
                return;
            }
            ExprKind::If(_, a, b) => {
                self.lost_at_end_of(a, out);
                return self.lost_at_end_of(b, out);
            }
            ExprKind::Match(_, arms) => return arms.iter().for_each(|a| self.lost_at_end_of(&a.body, out)),
            // The list is read once, before the first round.
            ExprKind::For(_, body) => match &body.kind {
                ExprKind::Lambda(def) => (&def.clauses[0].body, &def.clauses[0].body),
                _ => return,
            },
            // Nothing comes after `while true`.
            ExprKind::While(cond, _) if matches!(cond.kind, ExprKind::Bool(true)) => return,
            ExprKind::While(_, body) => (e, &**body),
            _ => return,
        };
        let mut given = Vec::new();
        self.given_in(body, &mut given);
        let mut seen = HashSet::new();
        for (s, at, _) in &given {
            if !seen.insert(*s) {
                continue;
            }
            let values: Vec<&Expr> = given.iter().filter(|(n, ..)| n == s).map(|(_, _, e)| *e).collect();
            if reads(region, *s, &values) == 0 && values.iter().all(|e| self.computes(e, false)) {
                out.push((*s, *at));
            }
        }
    }

    /// The new values given to names in `e`, not in a function written there.
    fn given_in<'e>(&self, e: &'e Expr, out: &mut Vec<(Sym, Span, &'e Expr)>) {
        match &e.kind {
            ExprKind::Lambda(_) => {}
            ExprKind::For(_, body) => {
                if let ExprKind::Lambda(def) = &body.kind {
                    self.given_in(&def.clauses[0].body, out);
                }
            }
            ExprKind::Block(stmts) => {
                for s in stmts {
                    match s {
                        Stmt::Let(p, x) => {
                            self.given_in(x, out);
                            if let PatKind::Bind(s) = p.kind {
                                if self.assigned.sites.contains(&p.span) {
                                    out.push((s, p.span, x));
                                }
                            }
                        }
                        Stmt::Expr(x) => self.given_in(x, out),
                        Stmt::Fn(_) => {}
                    }
                }
            }
            _ => {
                let mut inner = Vec::new();
                each_inner(e, &mut |x| inner.push(x));
                inner.into_iter().for_each(|x| self.given_in(x, out));
            }
        }
    }

    // ----- `?` and `return` -----------------------------------------------

    /// Notes how a function ends (see [`Ends`]): `body`, what its last line gives.
    pub(super) fn note_ends(&mut self, def: &FnDef, body: &Ty, tries: &Ty, returns: &[(Span, Ty)], fails: Option<Span>) {
        self.returned = returns.to_vec();
        if self.needs.specializing > 0 {
            return;
        }
        let wrap = match tries {
            Ty::Data(d) if d.kind() == OPTION => Some("Some"),
            Ty::Data(d) if d.kind() == RESULT => Some("Ok"),
            _ => None,
        };
        let plain = wrap.filter(|_| body.is_known() && body.never(OPTION | RESULT) && !returns.iter().any(|(_, t)| may_be_wrapped(t)));
        let plain = plain.and_then(|w| {
            let [c] = def.clauses.as_slice() else { return None };
            Some((w, last_expr(&c.body)?.span, body.clone()))
        });
        self.ends.insert(def.span, Ends { plain, fails });
    }

    /// `unwrap_or(name_of(1) "?")`: a value looked at as an Option or a Result.
    pub(super) fn wrapped_value(&mut self, b: &str, exprs: &[&Expr]) {
        if matches!(
            b,
            "unwrap"
                | "unwrap_or"
                | "unwrap_or_else"
                | "expect"
                | "is_some"
                | "is_none"
                | "is_ok"
                | "is_err"
                | "ok_or"
                | "map_err"
                | "and_then"
        ) {
            if let Some(e) = exprs.first() {
                self.never_wrapped(e);
            }
        }
    }

    /// The call `e` is used as an Option or a Result, but when all goes well
    /// the function gives its value alone.
    pub(super) fn never_wrapped(&mut self, e: &Expr) {
        let s = match &e.kind {
            ExprKind::Call(f, _) => match f.kind {
                ExprKind::Var(f) => f,
                _ => return,
            },
            ExprKind::Method(_, f, ..) if !self.may_be_field(*f) => *f,
            _ => return,
        };
        let Some((def, _)) = self.function_of(s).filter(|(def, _)| !def.is_async) else { return };
        let Some((wrap, at, t)) = self.ends.get(&def.span).and_then(|x| x.plain.clone()) else { return };
        let ty = t.name();
        let last = written(at).unwrap_or_else(|| "...".into());
        self.push_once(
            Diagnostic::warning("W004", t!("`{s}` never gives `{wrap}(...)`", "`{s}` ne donne jamais `{wrap}(...)`"))
                .at(at)
                .label(t!("this gives the value alone: {ty}", "ceci donne la valeur seule : {ty}"))
                .secondary(e.span, t!("`{wrap}(...)` is expected here", "`{wrap}(...)` est attendu ici"))
                .help(t!(
                    "a function that uses `?` gives its own value in `{wrap}(...)`:\n  {wrap}({last})",
                    "une fonction qui utilise `?` donne sa propre valeur dans `{wrap}(...)` :\n  {wrap}({last})"
                )),
        );
    }

    /// `each(list fn(x) ... return true ... end)`: this `return` only goes to
    /// the next element. (The function has just been checked.)
    pub(super) fn return_in_each(&mut self, def: &FnDef, list: &Expr) {
        fn returns<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
            match &e.kind {
                ExprKind::Lambda(_) => {}
                ExprKind::For(_, body) => {
                    if let ExprKind::Lambda(def) = &body.kind {
                        returns(&def.clauses[0].body, out);
                    }
                }
                _ => {
                    if let ExprKind::Return(x) = &e.kind {
                        out.push(x);
                    }
                    let mut inner = Vec::new();
                    each_inner(e, &mut |x| inner.push(x));
                    inner.into_iter().for_each(|x| returns(x, out));
                }
            }
        }
        let mut found = Vec::new();
        def.clauses.iter().for_each(|c| returns(&c.body, &mut found));
        let types = std::mem::take(&mut self.returned);
        let lost = found.into_iter().find(|x| match types.iter().find(|(at, _)| *at == x.span) {
            Some((_, Ty::Unit | Ty::Never)) | None => false,
            // `return show(x)`: perhaps only a way to go on to the next element.
            Some(_) if matches!(x.kind, ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::Field(..)) => false,
            Some((_, t)) => t.is_known() || matches!(x.kind, ExprKind::Var(_)),
        });
        let Some(x) = lost else { return };
        let mut d = Diagnostic::warning(
            "W008",
            t!(
                "this `return` leaves only this `fn`, and `each` ignores its value",
                "ce `return` ne quitte que cette `fn`, et `each` ignore sa valeur"
            ),
        )
        .at(x.span)
        .label(t!("this value is lost", "cette valeur est perdue"));
        d = if self.running.last().is_some_and(|f| !f.test) {
            let list = written(list.span).unwrap_or_else(|| "...".into());
            let name = def.clauses[0].params.first().and_then(|p| written(p.span)).unwrap_or_else(|| "x".into());
            d.help(t!(
                "in a loop, `return` leaves the whole function: `for {name} in {list} do ... end`",
                "dans une boucle, `return` quitte toute la fonction : `for {name} in {list} do ... end`"
            ))
        } else {
            d.help(t!("to go on to the next element, write `return` alone", "pour passer à l'élément suivant, écrivez `return` seul"))
        };
        self.push_once(d);
    }

    // ----- loops and texts ------------------------------------------------

    /// `for i in 5..1 do`: a range that goes down is empty.
    pub(super) fn empty_range(&mut self, list: &Expr, names: &[Pattern]) {
        let ExprKind::Range(a, b) = &list.kind else { return };
        let (ExprKind::Int(a), ExprKind::Int(b)) = (&a.kind, &b.kind) else { return };
        if a <= b {
            return;
        }
        let name = names.first().and_then(|p| written(p.span)).unwrap_or_else(|| "i".into());
        self.push_once(
            Diagnostic::warning(
                "W004",
                t!("`{a}..{b}` is empty: this loop never runs", "`{a}..{b}` est vide : cette boucle ne tourne jamais"),
            )
            .at(list.span)
            .label(t!("{a} is more than {b}", "{a} est plus grand que {b}"))
            .help(t!(
                "to count down, write `for {name} in reverse({b}..{a}) do`",
                "pour compter à rebours, écrivez `for {name} in reverse({b}..{a}) do`"
            )),
        );
    }

    /// `matches(t "[0-9]{4}")`: in a text, `{4}` is the value 4.
    pub(super) fn regex_braces(&mut self, name: &str, exprs: &[&Expr]) {
        if !super::TAKE_A_REGEX.contains(&name) {
            return;
        }
        let Some(ExprKind::Template(parts)) = exprs.get(1).map(|e| &e.kind) else { return };
        for w in parts.windows(2) {
            let [TemplatePart::Lit(before), TemplatePart::Expr(x)] = w else { continue };
            let ExprKind::Int(n) = x.kind else { continue };
            // Something that can be repeated.
            if n < 0 || !before.chars().next_back().is_some_and(|c| c.is_alphanumeric() || matches!(c, ']' | ')' | '.')) {
                continue;
            }
            let span = Span::new(x.span.file, (x.span.start as usize).saturating_sub(1), x.span.end as usize + 1);
            if written(span) != Some(format!("{{{n}}}")) {
                continue;
            }
            self.push_once(
                Diagnostic::warning(
                    "E026",
                    t!("in a text, `{{{n}}}` inserts the value {n}", "dans un texte, `{{{n}}}` insère la valeur {n}"),
                )
                .at(span)
                .label(t!("the regex gets `{n}`", "la regex reçoit `{n}`"))
                .help(t!(
                    "to repeat {n} times in a regex, write `\\{{{n}\\}}`",
                    "pour répéter {n} fois dans une regex, écrivez `\\{{{n}\\}}`"
                ))
                .fix(Fix::replace(span, format!("\\{{{n}\\}}"), true)),
            );
        }
    }
}

/// May the condition of a promise call this built-in function?
pub(super) fn computes_only(b: &'static str) -> bool {
    only_computes(b, false) || matches!(b, "unwrap" | "type_of" | "is_nan")
}

/// A built-in function that computes its result and does nothing else.
/// `strict`: nor does anyone call it only to stop on a bad value.
fn only_computes(b: &'static str, strict: bool) -> bool {
    if WITHOUT_EFFECT.contains(&b) || MEANT_TO_CHANGE.contains(&b) || MEANT_TO_CHANGE_WITH.contains(&b) {
        return true;
    }
    // (`random` and `shuffle` change what the next one gives.)
    !strict
        && !matches!(b, "each" | "shuffle" | "unwrap" | "expect" | "unwrap_or_else")
        && crate::builtins::lookup(b).is_some_and(|f| {
            matches!(f.cat, Category::Numbers | Category::Text | Category::Lists | Category::Records | Category::Dicts | Category::Options)
        })
}

/// The code that changes the element of a list, instead of the name `s` that
/// a loop gives it: the list, and `for [i e] in enumerate(xs) do xs[i].hp -= 1`.
/// `part`: `.hp -= 1`; `can`: whether the code there can change this list.
fn in_list(list: &Expr, params: &[Pattern], s: Sym, part: &str, can: impl Fn(Sym) -> bool) -> Option<(Sym, String)> {
    let bind = |p: &Pattern| if let PatKind::Bind(s) = p.kind { Some(s) } else { None };
    let is = |p: &Pattern| bind(p) == Some(s);
    let (xs, code) = match (&list.kind, params) {
        (ExprKind::Var(xs), [p]) if is(p) => (*xs, by_index(&xs.name(), &s.name(), part)),
        // `for name v in ages do v.x = 1`, a dict.
        (ExprKind::Var(d), [k, v]) if is(v) => (*d, format!("{d}[{}]{part}", bind(k)?)),
        (ExprKind::Call(f, args), [p]) if matches!(&f.kind, ExprKind::Var(f) if &*f.name() == "enumerate") => {
            match (args.as_slice(), &p.kind) {
                ([Expr { kind: ExprKind::Var(xs), .. }], PatKind::List(ps, None)) => match ps.as_slice() {
                    [i, e] if is(e) => (*xs, format!("{xs}[{}]{part}", bind(i)?)),
                    _ => return None,
                },
                _ => return None,
            }
        }
        _ => return None,
    };
    can(xs).then_some((xs, code))
}

/// Whether `e` may read the name `s` after the change `x` of a part of it: in
/// the code that follows, or in the next turn of a loop around the change.
fn read_after(e: &Expr, s: Sym, x: &Expr, values: &[&Expr]) -> bool {
    if std::ptr::eq(e, x) {
        return false;
    }
    let around = e.span.start <= x.span.start && x.span.end <= e.span.end;
    if matches!(e.kind, ExprKind::For(..) | ExprKind::While(..)) && around {
        return reads(e, s, values) > 0;
    }
    if matches!(&e.kind, ExprKind::Var(v) | ExprKind::Method(_, v, _, _) if *v == s) && e.span.end > x.span.end {
        return true;
    }
    let mut found = false;
    each_inner(e, &mut |inner| found |= read_after(inner, s, x, values));
    found
}

/// How many times `e` reads the name `s`, outside of the values `except`.
fn reads(e: &Expr, s: Sym, except: &[&Expr]) -> usize {
    if except.iter().any(|x| std::ptr::eq(*x, e)) {
        return 0;
    }
    let mut n = usize::from(matches!(&e.kind, ExprKind::Var(v) | ExprKind::Method(_, v, _, _) if *v == s));
    each_inner(e, &mut |x| n += reads(x, s, except));
    n
}
