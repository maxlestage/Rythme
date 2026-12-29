//! The text of both forms, to read them and to compare them in the tests.
//! `docs/architecture/COMPILER.md` explains it.

use std::fmt::Write;

use crate::hir::{self, Const, Expr, FnId, Function, GlobalId, Is, Item, Kind, Local, LocalId, Pat, Step};
use crate::mir::{Body, Callee, End, Goto, Module, Op, Spread, Test, Val, Why};
use crate::syntax::{source, BinOp, Span, Sym, UnOp};

/// Where the comment starts: the place of an instruction, then the type of
/// its value when it is known; the types of the parameters of a block.
const COLUMN: usize = 44;

fn join<T>(xs: impl IntoIterator<Item = T>, f: impl FnMut(T) -> String) -> String {
    xs.into_iter().map(f).collect::<Vec<_>>().join(" ")
}

fn name(s: Option<Sym>) -> String {
    s.map_or("_".into(), |s| s.to_string())
}

pub fn constant(c: &Const) -> String {
    match c {
        Const::Unit => "()".into(),
        Const::Bool(b) => b.to_string(),
        Const::Int(n) => n.to_string(),
        Const::Float(x) => format!("{x:?}"),
        Const::Big(n) => n.to_string(),
        Const::Text(t) => format!("{t:?}"),
        Const::Symbol(s) => format!(":{s}"),
    }
}

/// `2:11`, the line and the column.
fn place(span: Span) -> String {
    let Some(file) = source::get(span.file) else { return "?".into() };
    let (line, column) = file.line_col(span.start as usize);
    format!("{line}:{column}")
}

// ----- the HIR ------------------------------------------------------------

pub fn hir(m: &hir::Module) -> String {
    let mut s = Hir { m, locals: &[], out: String::new(), depth: 0 };
    s.module();
    s.out
}

struct Hir<'a> {
    m: &'a hir::Module,
    locals: &'a [Local],
    out: String,
    depth: usize,
}

impl<'a> Hir<'a> {
    fn line(&mut self, text: &str) {
        self.out.push_str(&"  ".repeat(self.depth));
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn inside(&mut self, f: impl FnOnce(&mut Self)) {
        self.depth += 1;
        f(self);
        self.depth -= 1;
    }

    fn module(&mut self) {
        for t in &self.m.types {
            let variants = join(&t.variants, |(c, fields)| format!("{c}({})", join(fields, |f| f.to_string())));
            let rule = t.rule.map_or(String::new(), |f| format!(" where fn#{}", f.0));
            self.line(&format!("type {} = {variants}{rule}", t.name));
        }
        for (i, f) in self.m.fns.iter().enumerate() {
            self.function(FnId(i as u32), f);
        }
        for (g, f) in &self.m.defs {
            let text = format!("def {} = fn#{}", self.global(*g), f.0);
            self.line(&text);
        }
        for c in &self.m.top {
            self.line("line");
            self.code(c);
        }
        for (name, c) in &self.m.tests {
            self.line(&format!("test {name:?}"));
            self.code(c);
        }
    }

    fn code(&mut self, c: &'a hir::Code) {
        self.locals = &c.locals;
        self.inside(|s| s.expr("", &c.body));
    }

    fn function(&mut self, id: FnId, f: &'a Function) {
        self.locals = &f.locals;
        let params = join(0..f.arity, |i| self.local(LocalId(i)));
        self.line(&format!("fn#{} {}({params})", id.0, name(f.name)));
        self.inside(|s| {
            for (i, c) in f.captures.iter().enumerate() {
                let from = match c.0 {
                    hir::Taken::Local(l) => format!("#{}", l.0),
                    hir::Taken::Sibling(f) => format!("fn#{}", f.0),
                };
                let text = format!("takes {} = {from} ({i})", s.local(c.1));
                s.line(&text);
            }
            for (i, d) in f.defaults.iter().enumerate() {
                let l = LocalId(f.arity - f.defaults.len() as u32 + i as u32);
                let head = format!("default {} = ", s.local(l));
                s.expr(&head, d);
            }
            // One definition with plain names is shown without its patterns.
            let plain = |(i, p): (usize, &Pat)| matches!(p, Pat::Bind(l) if l.0 as usize == i);
            match &f.clauses[..] {
                [c] if c.guard.is_none() && c.params.iter().enumerate().all(plain) => s.expr("", &c.body),
                cs => {
                    for c in cs {
                        s.line(&format!("case {}", join(&c.params, |p| s.pat(p))));
                        s.inside(|s| {
                            c.guard.iter().for_each(|g| s.expr("when ", g));
                            s.expr("", &c.body);
                        });
                    }
                }
            }
        });
    }

    fn local(&self, l: LocalId) -> String {
        format!("{}#{}", self.locals.get(l.0 as usize).map_or("?".into(), |l| name(l.name)), l.0)
    }

    fn global(&self, g: GlobalId) -> String {
        self.m.globals[g.0 as usize].stored.to_string()
    }

    fn pat(&self, p: &Pat) -> String {
        match p {
            Pat::Any => "_".into(),
            Pat::Bind(l) => self.local(*l),
            Pat::Const(c) => constant(c),
            Pat::Range(a, b) => format!("{a}..{b}"),
            Pat::Prefix(t, p) => format!("({t:?} + {})", self.pat(p)),
            Pat::Ctor(c, ps) => format!("{c}({})", join(ps, |p| self.pat(p))),
            Pat::List(ps, rest) => {
                let rest = rest.map(|r| format!("..{}", r.map_or(String::new(), |l| self.local(l))));
                format!("[{}]", join(ps.iter().map(|p| self.pat(p)).chain(rest), |s| s))
            }
            Pat::Record(fs) => format!("{{{}}}", join(fs, |(k, p)| format!("{k}: {}", self.pat(p)))),
            Pat::Or(ps) => ps.iter().map(|p| self.pat(p)).collect::<Vec<_>>().join(" | "),
        }
    }

    /// The text of `e` when it fits in a line, without what has lines of its own.
    fn short(&self, e: &Expr) -> Option<String> {
        let all = |xs: &[Expr]| xs.iter().map(|x| self.short(x)).collect::<Option<Vec<_>>>().map(|v| v.join(" "));
        Some(match &e.kind {
            Kind::Const(c) => constant(c),
            Kind::Local(l) => self.local(*l),
            Kind::Sibling(f) | Kind::Closure(f) => format!("fn#{}", f.0),
            Kind::Global(g, known) => format!("{}{}", self.global(*g), if *known { "" } else { "?" }),
            Kind::Unary(UnOp::Not, x) => format!("(not {})", self.short(x)?),
            Kind::Unary(UnOp::Neg, x) => format!("(-{})", self.short(x)?),
            Kind::Binary(op, a, b, _) => format!("({} {} {})", self.short(a)?, op.symbol(), self.short(b)?),
            Kind::Range(a, b) => format!("({}..{})", self.short(a)?, self.short(b)?),
            Kind::Call(f, xs) => format!("{}({})", self.short(f)?, all(xs)?),
            Kind::Method(x, n, xs) => format!("{}.{}({})", self.short(x)?, n.field, all(xs)?),
            Kind::Field(x, n) => format!("{}.{}", self.short(x)?, n.field),
            Kind::Index(x, i) => format!("{}[{}]", self.short(x)?, self.short(i)?),
            Kind::List(items) => {
                let items = items.iter().map(|i| match i {
                    Item::One(x) => self.short(x),
                    Item::Spread(x) => Some(format!("..{}", self.short(x)?)),
                });
                format!("[{}]", items.collect::<Option<Vec<_>>>()?.join(" "))
            }
            Kind::Record(fields) => {
                let fields = fields.iter().map(|(k, x)| {
                    let x = self.short(x)?;
                    Some(k.map_or(format!("..{x}"), |k| format!("{k}: {x}")))
                });
                format!("{{{}}}", fields.collect::<Option<Vec<_>>>()?.join(" "))
            }
            Kind::Text(xs) => format!("text({})", all(xs)?),
            Kind::Try(x) => format!("{}?", self.short(x)?),
            Kind::New(l, x) => format!("new {} = {}", self.local(*l), self.short(x)?),
            Kind::Set(l, x) => format!("set {} = {}", self.local(*l), self.short(x)?),
            Kind::SetGlobal(g, x) => format!("set {} = {}", self.global(*g), self.short(x)?),
            Kind::Take(p, x, _) => format!("take {} = {}", self.pat(p), self.short(x)?),
            Kind::Return(x) => format!("return {}", self.short(x)?),
            Kind::Break => "break".into(),
            Kind::Continue => "continue".into(),
            Kind::Change { from, path, op, value } => {
                let path = path.iter().map(|s| match s {
                    Step::Field(k, _) => Some(format!(".{k}")),
                    Step::Index(i, ..) => Some(format!("[{}]", self.short(i)?)),
                });
                let path = path.collect::<Option<String>>()?;
                let op = op.map_or("", |(op, _)| op.symbol());
                format!("({} with {path} {op}= {})", self.short(from)?, self.short(value)?)
            }
            Kind::If(..) | Kind::Match(..) | Kind::Block(_) | Kind::For { .. } | Kind::While(..) | Kind::Ensured(_) => return None,
            Kind::Promise(p) => format!("{} {}", p.kind.word(), self.short(&p.cond)?),
        })
    }

    /// `e` after `head`, on as many lines as needed.
    fn expr(&mut self, head: &str, e: &'a Expr) {
        if let Some(text) = self.short(e) {
            return self.line(&format!("{head}{text}"));
        }
        match &e.kind {
            Kind::New(l, x) | Kind::Set(l, x) => {
                let word = if matches!(e.kind, Kind::New(..)) { "new" } else { "set" };
                let head = format!("{head}{word} {} = ", self.local(*l));
                self.expr(&head, x);
            }
            Kind::SetGlobal(g, x) => {
                let head = format!("{head}set {} = ", self.global(*g));
                self.expr(&head, x);
            }
            Kind::If(c, a, b) => {
                self.expr(&format!("{head}if "), c);
                self.inside(|s| s.expr("", a));
                self.line("else");
                self.inside(|s| s.expr("", b));
            }
            Kind::While(c, body, _) => {
                self.expr(&format!("{head}while "), c);
                self.inside(|s| s.expr("", body));
            }
            Kind::Promise(p) => self.expr(&format!("{head}{} ", p.kind.word()), &p.cond),
            Kind::Ensured(e) => {
                self.line(&format!("{} = the result of", self.local(e.result)));
                self.inside(|s| s.expr("", &e.body));
                e.checks.iter().for_each(|x| self.expr("", x));
            }
            Kind::For { pats, items, body, .. } => {
                let head = format!("{head}for {} in ", join(pats, |p| self.pat(p)));
                self.expr(&head, items);
                self.inside(|s| s.expr("", body));
            }
            Kind::Match(x, arms) => {
                self.expr(&format!("{head}match "), x);
                self.inside(|s| {
                    for a in arms {
                        s.line(&format!("case {}", s.pat(&a.pat)));
                        s.inside(|s| {
                            a.guard.iter().for_each(|g| s.expr("when ", g));
                            s.expr("", &a.body);
                        });
                    }
                });
            }
            Kind::Block(xs) if head.is_empty() && !xs.is_empty() => xs.iter().for_each(|x| self.expr("", x)),
            Kind::Block(xs) => {
                self.line(&format!("{head}do"));
                self.inside(|s| xs.iter().for_each(|x| s.expr("", x)));
            }
            // Its parts, one under the other.
            kind => {
                let word = match kind {
                    Kind::Unary(..) => "unary",
                    Kind::Binary(op, ..) => op.symbol(),
                    Kind::Range(..) => "range",
                    Kind::Call(..) => "call",
                    Kind::Method(..) => "method",
                    Kind::Field(..) => "field",
                    Kind::Index(..) => "index",
                    Kind::List(_) => "list",
                    Kind::Record(_) => "record",
                    Kind::Text(_) => "text",
                    Kind::Take(..) => "take",
                    Kind::Try(_) => "try",
                    Kind::Return(_) => "return",
                    _ => "change",
                };
                let detail = match kind {
                    Kind::Method(_, n, _) | Kind::Field(_, n) => format!(" .{}", n.field),
                    Kind::Take(p, ..) => format!(" {}", self.pat(p)),
                    _ => String::new(),
                };
                self.line(&format!("{head}{word}{detail}"));
                self.inside(|s| e.each(&mut |x| s.expr("", x)));
            }
        }
    }
}

// ----- the MIR ------------------------------------------------------------

pub fn mir(m: &Module) -> String {
    let mut out = String::new();
    for (i, b) in m.bodies.iter().enumerate() {
        let _ = writeln!(out, "fn#{i} {}\n{}", name(b.def.as_ref().and_then(|d| d.name)), body(m, b));
    }
    for (g, f) in &m.defs {
        let _ = writeln!(out, "def {} = fn#{}", m.globals[g.0 as usize].stored, f.0);
    }
    for b in &m.top {
        let _ = writeln!(out, "line\n{}", body(m, b));
    }
    for (name, b) in &m.tests {
        let _ = writeln!(out, "test {name:?}\n{}", body(m, b));
    }
    out
}

/// The blocks of one body.
pub fn body(m: &Module, b: &Body) -> String {
    let mut out = String::new();
    let mut read = vec![false; b.vals.len()];
    let all = b.blocks.iter().flat_map(|b| b.insts.iter().flat_map(|i| i.op.reads()).chain(b.end.reads()));
    all.for_each(|v| read[v.0 as usize] = true);
    for (i, start) in b.starts.iter().enumerate().skip(1) {
        let _ = writeln!(out, "  with {i} less: b{}", start.0);
    }
    for (i, block) in b.blocks.iter().enumerate() {
        let params = format!("b{i}({})", join(&block.params, |v| val(b, *v)));
        if block.params.iter().any(|v| b.ty(*v).is_known()) {
            let types = join(&block.params, |v| if b.ty(*v).is_known() { b.ty(*v).name() } else { "?".into() });
            let _ = writeln!(out, "{params:COLUMN$} ; {types}");
        } else {
            let _ = writeln!(out, "{params}");
        }
        for inst in &block.insts {
            // (`()`, most often read by nothing.)
            let quiet = matches!(inst.op, Op::SetGlobal(..) | Op::Turn) && !read[inst.out.0 as usize];
            let text = if quiet { format!("  {}", op(m, b, &inst.op)) } else { format!("  {} = {}", val(b, inst.out), op(m, b, &inst.op)) };
            let ty = b.ty(inst.out);
            let ty = if ty.is_known() && !quiet { format!(" {}", ty.name()) } else { String::new() };
            let _ = writeln!(out, "{text:COLUMN$} ; {}{ty}", place(inst.span.0));
        }
        let end = format!("  {}", end(m, b, &block.end));
        match &block.end {
            End::If(.., span) | End::TailCall { span, .. } | End::Fail(.., span) => writeln!(out, "{end:COLUMN$} ; {}", place(*span)),
            _ => writeln!(out, "{end}"),
        }
        .expect("a text grows");
    }
    out
}

fn val(b: &Body, v: Val) -> String {
    match b.vals.get(v.0 as usize).and_then(|d| d.name) {
        Some(name) => format!("v{}:{name}", v.0),
        None => format!("v{}", v.0),
    }
}

fn callee(m: &Module, b: &Body, f: &Callee) -> String {
    let named = |id: &FnId| name(m.bodies.get(id.0 as usize).and_then(|b| b.def.as_ref()?.name));
    match f {
        Callee::Fn(id) => format!("fn#{}:{}", id.0, named(id)),
        Callee::Sibling(id) => format!("sibling#{}:{}", id.0, named(id)),
        Callee::Native(n) => {
            let is = |g: &&hir::Global| matches!(g.is, Is::Native(native) if native.at == *n);
            format!("native:{}", m.globals.iter().find(is).map_or("?".into(), |g| g.stored.to_string()))
        }
        Callee::Val(v) => val(b, *v),
    }
}

fn op(m: &Module, b: &Body, op: &Op) -> String {
    let v = |v: &Val| val(b, *v);
    let all = |vs: &[Val]| join(vs, v);
    let global = |g: &GlobalId| m.globals[g.0 as usize].stored.to_string();
    let fields = |fs: &[(Sym, Val)]| join(fs, |(k, x)| format!("{k}: {}", v(x)));
    match op {
        Op::Const(c) => format!("const {}", constant(c)),
        Op::Captured(i) => format!("captured {i}"),
        Op::Sibling(f) => format!("sibling fn#{}", f.0),
        Op::Global(g, known) => format!("global{} {}", if *known { "" } else { "?" }, global(g)),
        Op::Defined(g) => format!("defined {}", global(g)),
        Op::SetGlobal(g, x) => format!("set {} = {}", global(g), v(x)),
        Op::Closure(f, vs) => format!("closure fn#{}({})", f.0, all(vs)),
        Op::Unary(UnOp::Not, x) => format!("not {}", v(x)),
        Op::Unary(UnOp::Neg, x) => format!("- {}", v(x)),
        Op::Binary(op, x, y) => format!("{} {} {}", v(x), BinOp::symbol(*op), v(y)),
        Op::Range(x, y) => format!("range {} {}", v(x), v(y)),
        Op::Index(x, i) => format!("index {} {}", v(x), v(i)),
        Op::Test(x, t) => format!("test {} {}", v(x), test(t)),
        Op::Field(x, k) => format!("field {} {k}", v(x)),
        Op::Part(x, i) => format!("part {} {i}", v(x)),
        Op::Rest(x, i) => format!("rest {} {i}", v(x)),
        Op::List(vs) => format!("list {}", all(vs)).trim_end().into(),
        Op::Append(l, x, Spread::One) => format!("append {} {}", v(l), v(x)),
        Op::Append(l, x, Spread::All) => format!("append {} ..{}", v(l), v(x)),
        Op::Sized(l) => format!("sized {}", v(l)),
        Op::Record(fs) => format!("record {}", fields(fs)).trim_end().into(),
        Op::With(r, fs) => format!("with {} {}", v(r), fields(fs)),
        Op::Merge(r, x) => format!("merge {} {}", v(r), v(x)),
        Op::Text(vs) => format!("text {}", all(vs)),
        Op::Call(f, vs) => format!("call {}({})", callee(m, b, f), all(vs)),
        Op::Items(x, n) => format!("items {} {n}", v(x)),
        Op::Turn => "turn".into(),
        Op::Change { from, path, op, value } => {
            let path: String = path
                .iter()
                .map(|s| match s {
                    Step::Field(k, _) => format!(".{k}"),
                    Step::Index(i, ..) => format!("[{}]", v(i)),
                })
                .collect();
            let op = op.map_or("", |(op, _)| op.symbol());
            format!("change {} {path} {op}= {}", v(from), v(value))
        }
    }
}

fn test(t: &Test) -> String {
    match t {
        Test::Record => "record".into(),
        Test::Key(k) => format!("key {k}"),
        Test::Field(k) => format!("field {k}"),
        Test::Ctor(c, n) => format!("made by {c}/{n}"),
        Test::List { n, more: false } => format!("list of {n}"),
        Test::List { n, more: true } => format!("list of {n} or more"),
        Test::Same(c) => format!("same {}", constant(c)),
        Test::Between(a, b) => format!("in {a}..{b}"),
        Test::Starts(t) => format!("starts {t:?}"),
        Test::Callable => "callable".into(),
        Test::Good => "good".into(),
        Test::Bad => "bad".into(),
    }
}

fn goto(b: &Body, g: &Goto) -> String {
    format!("b{}({})", g.to.0, join(&g.args, |v| val(b, *v)))
}

fn end(m: &Module, b: &Body, e: &End) -> String {
    match e {
        End::Goto(g) => format!("goto {}", goto(b, g)),
        End::If(c, yes, no, _) => format!("if {} {} else {}", val(b, *c), goto(b, yes), goto(b, no)),
        End::Next { list, at, body, done } => {
            format!("next {} {} {} done {}", val(b, *list), val(b, *at), goto(b, body), goto(b, done))
        }
        End::Return(v) => format!("return {}", val(b, *v)),
        End::TailCall { f, args, test, .. } => {
            let word = if *test { "tail call to a bool" } else { "tail call" };
            format!("{word} {}({})", callee(m, b, f), join(args, |v| val(b, *v)))
        }
        End::Fail(why, v, _) => {
            let why = match why {
                Why::NoCase => "no case".into(),
                Why::NoMatch => "no match".into(),
                Why::NoClause => "no clause".into(),
                Why::NoField(k) => format!("no field {k}"),
                Why::NoMethod(k) => format!("no function {k}"),
                Why::NotWrapped => "not an option or a result".into(),
                Why::Outside => "? outside of a function".into(),
                Why::Rule(name) => format!("a broken condition of {name}"),
                Why::Broken(kind) => format!("a broken {}", kind.word()),
            };
            format!("fail {why}: {}", val(b, *v))
        }
    }
}
