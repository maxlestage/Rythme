//! What the functions of a file do through the functions they call: go on
//! without end, print something, say why they fail; and the paths given to
//! functions, to know whether a file just written is looked at later.
//!
//! Read once in the code, before the warnings of [`super::lost`]. When it is
//! not clear, the answer is the one that gives no warning.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::{each_inner, Checker, GKind};
use crate::ast::*;
use crate::builtins::Category;
use crate::source::Span;
use crate::symbol::Sym;

#[derive(Default)]
pub(super) struct Reach {
    /// The functions that print something, perhaps by calling another one.
    prints: HashSet<Sym>,
    /// The functions that print something where they fail.
    explain: HashSet<Sym>,
    /// A task started before this place of the file may work beside the
    /// program: it opens a window, serves pages, repeats a `while`, calls a
    /// function that may never end, or one of another file after the task.
    pub goes_on: u32,
    /// The paths given to functions, in order.
    paths: Vec<(u32, Given)>,
    /// Where the functions are.
    functions: Vec<Span>,
}

/// What may be the path of a file, in the arguments of a call.
enum Given {
    /// A text, or the start of one (`"out/{i}.txt"`).
    Text(Rc<str>, bool),
    Name(Sym),
    /// Any other code.
    Code(Span),
}

/// The names that a function reads, and whether it has a `while`.
fn look(e: &Expr, names: &mut Vec<Sym>, repeats: &mut bool) {
    match &e.kind {
        ExprKind::Var(s) | ExprKind::Method(_, s, _, _) => names.push(*s),
        ExprKind::Field(_, s, _) => names.push(Sym::new(s)),
        ExprKind::While(..) => *repeats = true,
        _ => {}
    }
    each_inner(e, &mut |x| look(x, names, repeats));
}

fn each_body<'e>(def: &'e FnDef, f: &mut dyn FnMut(&'e Expr)) {
    for c in &def.clauses {
        c.defaults.iter().chain(&c.guard).for_each(&mut *f);
        f(&c.body);
    }
}

/// The functions of `start`, and those that call them, in any number of steps.
fn with_callers(callers: &[Vec<usize>], start: impl Iterator<Item = usize>) -> HashSet<usize> {
    let mut found: HashSet<usize> = start.collect();
    let mut stack: Vec<usize> = found.iter().copied().collect();
    while let Some(i) = stack.pop() {
        stack.extend(callers[i].iter().copied().filter(|c| found.insert(*c)));
    }
    found
}

impl Checker<'_> {
    /// Each function is read once, whatever the number of calls to it.
    pub(super) fn find_reach(&mut self, items: &[Item]) {
        let mut defs: Vec<(Sym, &FnDef)> = Vec::new();
        for item in items {
            match item {
                Item::Stmt(Stmt::Fn(def)) => defs.extend(def.name.map(|n| (n, &**def))),
                Item::Stmt(Stmt::Let(p, e)) => {
                    if let (PatKind::Bind(s), ExprKind::Lambda(def)) = (&p.kind, &e.kind) {
                        defs.push((*s, def));
                    }
                }
                _ => {}
            }
        }
        let index: HashMap<Sym, usize> = defs.iter().enumerate().map(|(i, (s, _))| (*s, i)).collect();
        let mut callers = vec![Vec::new(); defs.len()];
        let mut calls = vec![0usize; defs.len()];
        let mut repeats = vec![false; defs.len()];
        let mut names = Vec::new();
        let mut window = false;
        // A function of another file: it may do anything.
        let of_another_file = |s: &Sym| !self.own.contains_key(s) && self.know.globals.get(s).is_some_and(|g| g.kind == GKind::Func);
        let mut elsewhere = Vec::new();
        for (i, (_, def)) in defs.iter().enumerate() {
            names.clear();
            each_body(def, &mut |e| look(e, &mut names, &mut repeats[i]));
            window = window || names.iter().any(|s| keeps_open(*s));
            elsewhere.extend(names.iter().any(of_another_file).then_some(i));
            for f in names.iter().filter_map(|s| index.get(s)) {
                callers[*f].push(i);
                calls[i] += 1;
            }
        }
        // The functions that surely end: no `while`, and all those they call surely end.
        let mut ends = vec![false; defs.len()];
        let mut stack: Vec<usize> = (0..defs.len()).filter(|i| calls[*i] == 0 && !repeats[*i]).collect();
        while let Some(i) = stack.pop() {
            ends[i] = true;
            for c in &callers[i] {
                calls[*c] -= 1;
                if calls[*c] == 0 && !repeats[*c] {
                    stack.push(*c);
                }
            }
        }

        let elsewhere = with_callers(&callers, elsewhere.into_iter());

        let mut goes_on = if window { u32::MAX } else { 0 };
        for item in items {
            let Item::Stmt(Stmt::Let(_, e) | Stmt::Expr(e)) = item else { continue };
            if matches!(e.kind, ExprKind::Lambda(_)) {
                continue;
            }
            names.clear();
            let mut endless = false;
            look(e, &mut names, &mut endless);
            endless = endless || names.iter().any(|s| keeps_open(*s) || index.get(s).is_some_and(|i| !ends[*i]));
            if endless {
                goes_on = u32::MAX;
            } else if names.iter().any(|s| of_another_file(s) || index.get(s).is_some_and(|i| elsewhere.contains(i))) {
                goes_on = goes_on.max(e.span.start);
            }
        }

        let named = |found: HashSet<usize>| found.into_iter().map(|i| defs[i].0).collect::<HashSet<Sym>>();
        let direct = |test: &dyn Fn(&Expr) -> bool| {
            let mut out = Vec::new();
            for (i, (_, def)) in defs.iter().enumerate() {
                let mut found = false;
                each_body(def, &mut |e| found = found || test(e));
                if found {
                    out.push(i);
                }
            }
            out
        };
        let mut reach = Reach { goes_on, ..Reach::default() };
        reach.prints = named(with_callers(&callers, direct(&|e| self.prints(e, &HashSet::new(), Some(&index))).into_iter()));
        reach.explain = named(with_callers(&callers, direct(&|e| self.explains(e, true, &reach.prints, &mut false)).into_iter()));
        for item in items {
            match item {
                Item::Stmt(Stmt::Let(_, e) | Stmt::Expr(e)) => self.paths_in(e, false, &mut reach),
                Item::Stmt(Stmt::Fn(def)) => self.paths_of(def, &mut reach),
                _ => {}
            }
        }
        reach.paths.sort_by_key(|(at, _)| *at);
        self.reach = reach;
    }

    /// Does the function `def`, or one that it calls, print something where
    /// it gives an `Err(...)`? The loss of that `Err` hides nothing.
    pub(super) fn says_why(&self, def: &FnDef) -> bool {
        match def.name {
            Some(s) if self.fn_defs.get(&s).is_some_and(|d| std::ptr::eq(&**d, def)) => self.reach.explain.contains(&s),
            _ => {
                let mut found = false;
                each_body(def, &mut |e| found = found || self.explains(e, true, &self.reach.prints, &mut false));
                found
            }
        }
    }

    /// Does this name, when `called`, print something? One that is neither a
    /// built-in function nor one of the file (a parameter, a function of
    /// another file) may do it.
    fn name_prints(&self, s: Sym, called: bool, prints: &HashSet<Sym>, mine: Option<&HashMap<Sym, usize>>) -> bool {
        if let Some(b) = self.surely_builtin(s) {
            return matches!(b, "print" | "debug" | "print_error" | "append_file" | "write_file" | "write_bytes" | "run" | "draw_screen");
        }
        if prints.contains(&s) {
            return true;
        }
        let of_the_file = mine.map_or_else(|| self.fn_defs.contains_key(&s), |m| m.contains_key(&s));
        called && !of_the_file
    }

    /// (`mine`: the functions of the file, whose own code is read apart.)
    fn prints(&self, e: &Expr, prints: &HashSet<Sym>, mine: Option<&HashMap<Sym, usize>>) -> bool {
        let mut found = self.prints_itself(e, prints, mine);
        each_inner(e, &mut |x| found = found || self.prints(x, prints, mine));
        found
    }

    fn prints_itself(&self, e: &Expr, prints: &HashSet<Sym>, mine: Option<&HashMap<Sym, usize>>) -> bool {
        match &e.kind {
            ExprKind::Var(s) => self.name_prints(*s, false, prints, mine),
            ExprKind::Method(_, s, _, _) => self.name_prints(*s, true, prints, mine),
            ExprKind::Field(_, s, _) => self.name_prints(Sym::new(s), false, prints, mine),
            ExprKind::Call(f, _) => matches!(f.kind, ExprKind::Var(s) if self.name_prints(s, true, prints, mine)),
            _ => false,
        }
    }

    /// Is something printed in `e` where an error is met: before an
    /// `Err(...)` that is given, in the case `Err(e)` of a `match`, under
    /// `if is_err(x)`, in the function of `map_err`? `top`: the body of the
    /// function itself. `printed`: becomes true when `e` prints anything.
    fn explains(&self, e: &Expr, top: bool, prints: &HashSet<Sym>, printed: &mut bool) -> bool {
        let mut found = false;
        // What is printed in `x` alone.
        let mut part = |x: &Expr, top: bool| {
            let mut p = false;
            found |= self.explains(x, top, prints, &mut p);
            *printed |= p;
            p
        };
        match &e.kind {
            ExprKind::Block(stmts) => {
                let mut before = false;
                for (i, s) in stmts.iter().enumerate() {
                    let last = i + 1 == stmts.len();
                    let p = match s {
                        Stmt::Let(_, x) => part(x, false),
                        Stmt::Expr(x) => {
                            let p = part(x, top && last);
                            if before && self.gives_error(x, last && !top) {
                                return true;
                            }
                            p
                        }
                        Stmt::Fn(def) => {
                            each_body(def, &mut |x| {
                                part(x, true);
                            });
                            false
                        }
                    };
                    before |= p;
                }
            }
            ExprKind::If(cond, yes, no) => {
                part(cond, false);
                let p = part(yes, false) | part(no, false);
                found |= p && self.asks_for_error(cond);
            }
            ExprKind::Match(subject, arms) => {
                part(subject, false);
                let is = |p: &Pattern, names: &[&str]| matches!(&p.kind, PatKind::Ctor(c, _) if names.contains(&&*c.name()));
                let result = arms.iter().any(|a| is(&a.pat, &["Ok", "Err"]));
                for a in arms {
                    a.guard.iter().for_each(|g| {
                        part(g, false);
                    });
                    let p = part(&a.body, false);
                    if p && result && !is(&a.pat, &["Ok"]) {
                        return true;
                    }
                }
            }
            ExprKind::Call(f, args) => {
                part(f, false);
                let p = args.iter().fold(false, |p, a| part(a, false) | p);
                found |= p && matches!(f.kind, ExprKind::Var(s) if self.handles_error(s));
                found |= matches!(f.kind, ExprKind::Var(s) if self.shows_it(s));
            }
            ExprKind::Method(x, s, args, _) => {
                part(x, false);
                let p = args.iter().fold(false, |p, a| part(a, false) | p);
                found |= p && self.handles_error(*s) || self.shows_it(*s);
            }
            _ => each_inner(e, &mut |x| {
                part(x, false);
            }),
        }
        *printed |= self.prints_itself(e, prints, None);
        found
    }

    /// `read_file(p) |> debug` shows its value, an error too.
    fn shows_it(&self, s: Sym) -> bool {
        self.surely_builtin(s) == Some("debug")
    }

    fn handles_error(&self, s: Sym) -> bool {
        matches!(self.surely_builtin(s), Some("map_err" | "unwrap_or_else"))
    }

    /// Does this statement give an `Err(...)`, or what may be one: a name, a
    /// call of a function of the program? `last`: the last one of a branch.
    fn gives_error(&self, e: &Expr, last: bool) -> bool {
        match &e.kind {
            ExprKind::Return(x) | ExprKind::Try(x) => self.gives_error(x, true),
            ExprKind::Call(f, _) => match f.kind {
                ExprKind::Ctor(c) => &*c.name() == "Err",
                ExprKind::Var(s) => last && self.surely_builtin(s).is_none(),
                _ => false,
            },
            ExprKind::Var(_) => last,
            _ => false,
        }
    }

    /// `is_err(x)`, `not is_ok(x)`...
    fn asks_for_error(&self, cond: &Expr) -> bool {
        let mut names = Vec::new();
        look(cond, &mut names, &mut false);
        names.iter().any(|s| matches!(self.surely_builtin(*s), Some("is_err" | "is_ok")))
    }

    // ----- paths ------------------------------------------------------------

    fn paths_of(&self, def: &FnDef, out: &mut Reach) {
        out.functions.extend(def.clauses.iter().map(|c| c.body.span));
        each_body(def, &mut |e| self.paths_in(e, false, out));
    }

    /// `given`: in the arguments of a function of files, or of one of the
    /// program, which may be the path of a file.
    fn paths_in(&self, e: &Expr, given: bool, out: &mut Reach) {
        let takes = |s: Sym| match self.surely_builtin(s) {
            Some(b) => crate::builtins::lookup(b).is_some_and(|f| matches!(f.cat, Category::Files)),
            None => true,
        };
        if given {
            let path = match &e.kind {
                ExprKind::Text(t) => Some(Given::Text(t.clone(), true)),
                ExprKind::Var(s) => Some(Given::Name(*s)),
                ExprKind::Template(parts) => {
                    if let Some(TemplatePart::Lit(t)) = parts.first() {
                        out.paths.push((e.span.start, Given::Text(t.clone(), false)));
                    }
                    Some(Given::Code(e.span))
                }
                ExprKind::Binary(..) | ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::Field(..) => Some(Given::Code(e.span)),
                _ => None,
            };
            out.paths.extend(path.map(|p| (e.span.start, p)));
        }
        match &e.kind {
            ExprKind::Call(f, args) => {
                let given = given || !matches!(f.kind, ExprKind::Var(s) if !takes(s)) && !matches!(f.kind, ExprKind::Ctor(_));
                if !matches!(f.kind, ExprKind::Var(_)) {
                    self.paths_in(f, false, out);
                }
                args.iter().for_each(|a| self.paths_in(a, given, out));
            }
            ExprKind::Method(x, s, args, _) => {
                let given = given || takes(*s);
                self.paths_in(x, given, out);
                args.iter().for_each(|a| self.paths_in(a, given, out));
            }
            ExprKind::Field(x, s, _) => {
                self.paths_in(x, given || self.surely_builtin(Sym::new(s)).is_some_and(|b| takes(Sym::new(b))), out)
            }
            ExprKind::Lambda(def) => self.paths_of(def, out),
            // The body of a loop is written as a function, but is not one.
            ExprKind::For(list, body) => {
                self.paths_in(list, given, out);
                if let ExprKind::Lambda(def) = &body.kind {
                    each_body(def, &mut |x| self.paths_in(x, false, out));
                }
            }
            ExprKind::Block(stmts) => {
                for s in stmts {
                    match s {
                        Stmt::Let(_, x) | Stmt::Expr(x) => self.paths_in(x, false, out),
                        Stmt::Fn(def) => self.paths_of(def, out),
                    }
                }
            }
            _ => each_inner(e, &mut |x| self.paths_in(x, given, out)),
        }
    }

    /// Is the file (or the folder) that this call makes used again below, in
    /// the same function? A failure is seen there.
    pub(super) fn used_below(&self, call: Span, path: &Expr) -> bool {
        let inside = |f: &&Span| f.file == call.file && f.start <= call.start && call.end <= f.end;
        let end = self.reach.functions.iter().filter(inside).map(|f| f.end).min().unwrap_or(u32::MAX);
        let from = self.reach.paths.partition_point(|(at, _)| *at < call.end);
        let code = (!matches!(path.kind, ExprKind::Text(_) | ExprKind::Var(_))).then(|| super::lost::written(path.span)).flatten();
        let mut later = self.reach.paths[from..].iter().take_while(|(at, _)| *at < end);
        let found = later.by_ref().take(1000).any(|(_, later)| match (&path.kind, later) {
            (ExprKind::Text(a), Given::Text(b, whole)) => same_path(a, true, b, *whole),
            (ExprKind::Var(a), Given::Name(b)) => a == b,
            (ExprKind::Template(parts), Given::Text(b, true)) => {
                matches!(parts.first(), Some(TemplatePart::Lit(a)) if same_path(a, false, b, true))
            }
            (_, Given::Code(b)) => code.is_some() && super::lost::written(*b) == code,
            _ => false,
        });
        // (A very long file is not read to its end for each of its lines: nothing is sure.)
        found || later.next().is_some()
    }
}

/// The program lasts as long as the window, or the server.
fn keeps_open(s: Sym) -> bool {
    matches!(&*s.name(), "serve" | "play" | "app")
}

/// Two paths of the same file, or one of a folder that holds the other.
/// Not `whole`: only the start of a path.
fn same_path(a: &str, a_whole: bool, b: &str, b_whole: bool) -> bool {
    let (a, b) = (a.strip_prefix("./").unwrap_or(a), b.strip_prefix("./").unwrap_or(b));
    let holds = |x: &str, x_whole: bool, y: &str| match x_whole {
        true => y.strip_prefix(x.trim_end_matches('/')).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')),
        false => !x.is_empty() && y.starts_with(x),
    };
    b == "." && b_whole || holds(a, a_whole, b) || holds(b, b_whole, a)
}
