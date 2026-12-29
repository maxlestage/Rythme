//! Runs the MIR as it says, slowly, with the values and the functions of
//! `rythme`: only to compare its results with those of the virtual machine.
//! The errors come from the virtual machine too: it runs a small expression
//! that fails in the same way, at the same place.
//!
//! A function of the MIR is a function of the program (`map(xs f)` calls it):
//! its code is `fn(a b) = #mir(taken [a b])`, and `#mir` runs its body. A last
//! argument that is not given is `:#default` there: its body computes it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rythme::ast::{self, Clause, Expr, ExprKind, FnDef, ListItem, PatKind, Pattern, RecordItem, TemplatePart, UnOp};
use rythme::builtins::{self, Builtin};
use rythme::compile::FnCode;
use rythme::diagnostic::{Diagnostic, Fallible};
use rythme::interp::{binop, broken_promise, match_pattern, too_big, truth, Interp, Wrap, MAX_LIST, MAX_TEXT};
use rythme::source::Span;
use rythme::symbol::{Sym, SymMap};
use rythme::value::{Closure, Value};
use rythme_ir::hir::{self, Const, FnId, Step};
use rythme_ir::mir::*;

/// A last argument that the caller did not give (no program can write it).
const DEFAULT: &str = "#default";
/// The code of an error that stops a run that is too long.
pub const LIMIT: &str = "LIMIT";
const STEPS: u64 = 3_000_000;
const DEPTH: u32 = 20_000;

/// How many arguments it takes, a function that makes them, its code.
type Maker = ((u32, u32), Value, Rc<FnCode>);

/// The program that runs.
pub struct World {
    pub modules: Vec<Module>,
    steps: Cell<u64>,
    depth: Cell<u32>,
    /// By the fewest and the most arguments it takes, what makes a function,
    /// and its code.
    makers: RefCell<Vec<Maker>>,
}

thread_local! {
    static WORLD: RefCell<Option<Rc<World>>> = const { RefCell::new(None) };
}

/// A body: its file, and its number in it.
type Id = (usize, FnId);

pub fn start(it: &mut Interp, modules: Vec<Module>) -> Rc<World> {
    let w = Rc::new(World { modules, steps: Cell::new(STEPS), depth: Cell::new(0), makers: RefCell::default() });
    WORLD.with(|x| *x.borrow_mut() = Some(w.clone()));
    let real = builtins::lookup("print").expect("print");
    let mir = Builtin { name: "#mir", min: 2, max: 2, func: from_outside, ..*real };
    it.globals.insert(Sym::new("#mir"), Value::Builtin(Box::leak(Box::new(mir))));
    w
}

/// `#mir(taken args)`: a function of the MIR called by one of the language.
fn from_outside(it: &mut Interp, a: &[Value], _: Span) -> Fallible<Value> {
    let w = WORLD.with(|w| w.borrow().clone()).expect("a program runs");
    let (id, taken) = unpack(&a[0]);
    let given = list(&a[1]).iter().take_while(|v| !matches!(v, Value::Symbol(s) if *s == Sym::new(DEFAULT)));
    run(it, &w, id, taken, given.cloned().collect(), Span::default())
}

fn list(v: &Value) -> &[Value] {
    match v {
        Value::List(l) => l.as_slice(),
        v => panic!("a list, not {}", v.repr()),
    }
}

fn unpack(v: &Value) -> (Id, Vec<Value>) {
    match list(v) {
        [Value::Int(m), Value::Int(f), taken @ ..] => ((*m as usize, FnId(*f as u32)), taken.to_vec()),
        _ => panic!("not a function of the MIR"),
    }
}

fn var(name: &str, span: Span) -> Expr {
    Expr::new(ExprKind::Var(Sym::new(name)), span)
}

fn lambda(name: Option<Sym>, params: Vec<Pattern>, defaults: Vec<Expr>, guard: Option<Expr>, body: Expr) -> Rc<FnDef> {
    let span = body.span;
    let arity = params.len();
    let clause = Clause { params, defaults, guard, body, span, ret: None };
    Rc::new(FnDef { name, clauses: vec![Rc::new(clause)], arity, doc: None, span, is_async: false })
}

/// The function `id` with the values it takes.
pub fn closure(it: &mut Interp, w: &World, id: Id, taken: &[Value]) -> Value {
    let body = &w.modules[id.0].bodies[id.1 .0 as usize];
    let arities = body.arities();
    let made = w.makers.borrow().iter().find(|m| m.0 == arities).map(|m| m.1.clone());
    let maker = made.clone().unwrap_or_else(|| {
        let s = Span::default();
        let names: Vec<String> = (0..arities.1).map(|i| format!("a{i}")).collect();
        let bind = |n: &str| Pattern::new(PatKind::Bind(Sym::new(n)), s);
        let args = names.iter().map(|n| ListItem::One(var(n, s))).collect();
        let call = ExprKind::Call(Box::new(var("#mir", s)), vec![var("taken", s), Expr::new(ExprKind::List(args), s)]);
        let absent = (arities.0..arities.1).map(|_| Expr::new(ExprKind::Symbol(Sym::new(DEFAULT)), s)).collect();
        let inner = lambda(None, names.iter().map(|n| bind(n)).collect(), absent, None, Expr::new(call, s));
        let outer = lambda(None, vec![bind("taken")], vec![], None, Expr::new(ExprKind::Lambda(inner), s));
        it.eval_top(&Expr::new(ExprKind::Lambda(outer), s)).expect("a function")
    });
    let mut pack = vec![Value::Int(id.0 as i64), Value::Int(id.1 .0 as i64)];
    pack.extend_from_slice(taken);
    let Ok(Value::Func(f)) = it.call(maker.clone(), vec![Value::list(pack)], Span::default()) else { panic!("no function made") };
    if made.is_none() {
        w.makers.borrow_mut().push((arities, maker, f.code.clone()));
    }
    let def = body.def.clone().expect("a function");
    Value::Func(Rc::new(Closure { def, code: f.code.clone(), captured: f.captured.clone(), siblings: None }))
}

/// Is this value a function of the MIR?
fn known(w: &World, f: &Value) -> Option<(Id, Vec<Value>)> {
    let Value::Func(f) = f else { return None };
    w.makers.borrow().iter().any(|m| Rc::ptr_eq(&m.2, &f.code)).then(|| unpack(&f.captured[0]))
}

fn stopped() -> Box<Diagnostic> {
    Diagnostic::error(LIMIT, "too long").boxed()
}

/// Runs an expression on these values, in the virtual machine: `build` gives
/// it from the names of the values and their places.
fn vm(it: &mut Interp, values: &[&Value], build: impl FnOnce(&dyn Fn(usize, Span) -> Expr) -> Expr) -> Fallible<Value> {
    let name = |i: usize| format!("#v{i}");
    for (i, v) in values.iter().enumerate() {
        it.globals.insert(Sym::new(&name(i)), (*v).clone());
    }
    it.eval_top(&build(&|i, span| var(&name(i), span)))
}

/// The error of [`vm`], which must fail.
fn error(it: &mut Interp, values: &[&Value], build: impl FnOnce(&dyn Fn(usize, Span) -> Expr) -> Expr) -> Box<Diagnostic> {
    vm(it, values, build).err().expect("an error")
}

/// What a body does at its end.
enum Exit {
    Value(Value),
    /// Another function takes its place.
    Next(Id, Vec<Value>, Vec<Value>),
}

/// Calls a function of the MIR; `span`: the call.
fn run(it: &mut Interp, w: &World, id: Id, taken: Vec<Value>, args: Vec<Value>, span: Span) -> Fallible<Value> {
    if w.depth.get() > DEPTH {
        return Err(stopped());
    }
    w.depth.set(w.depth.get() + 1);
    let mut next = (id, taken, args);
    let r = loop {
        let (id, taken, args) = next;
        match body(it, w, id.0, &w.modules[id.0].bodies[id.1 .0 as usize], &taken, args, span) {
            Ok(Exit::Next(id, taken, args)) => next = (id, taken, args),
            Ok(Exit::Value(v)) => break Ok(v),
            Err(d) => break Err(d),
        }
    };
    w.depth.set(w.depth.get() - 1);
    r
}

/// Runs a line of the file or a test.
pub fn line(it: &mut Interp, w: &World, m: usize, b: &Body) -> Fallible<Value> {
    match body(it, w, m, b, &[], vec![], Span::default())? {
        Exit::Value(v) => Ok(v),
        Exit::Next(..) => panic!("a tail call outside of a function"),
    }
}

fn step(w: &World) -> Fallible<()> {
    w.steps.set(w.steps.get().saturating_sub(1));
    if w.steps.get() == 0 {
        return Err(stopped());
    }
    Ok(())
}

/// Can this function be called with `n` arguments?
fn takes(w: &World, id: Id, n: usize) -> bool {
    let (min, max) = w.modules[id.0].bodies[id.1 .0 as usize].arities();
    (min as usize..=max as usize).contains(&n)
}

fn call(it: &mut Interp, w: &World, f: Value, args: Vec<Value>, span: Span) -> Fallible<Value> {
    step(w)?;
    match known(w, &f) {
        Some((id, taken)) if takes(w, id, args.len()) => run(it, w, id, taken, args, span),
        _ => it.call(f, args, span).map_err(|mut d| {
            // (`from_outside` does not know where the call is.)
            if d.span == Some(Span::default()) {
                d.span = Some(span);
            }
            d
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn body(it: &mut Interp, w: &World, m: usize, b: &Body, taken: &[Value], args: Vec<Value>, call_at: Span) -> Fallible<Exit> {
    let mut vals: Vec<Option<Value>> = vec![None; b.vals.len()];
    let mut at = b.starts[b.arity() - args.len()];
    let mut args = args;
    loop {
        let block = b.block(at);
        assert_eq!(block.params.len(), args.len(), "a jump with other arguments");
        for (p, v) in block.params.iter().zip(args) {
            types_hold(b, *p, &v);
            vals[p.0 as usize] = Some(v);
        }
        for i in &block.insts {
            let v = op(it, w, m, taken, &vals, i)?;
            types_hold(b, i.out, &v);
            vals[i.out.0 as usize] = Some(v);
        }
        let get = |v: &Val| vals[v.0 as usize].clone().expect("a value computed before");
        let all = |vs: &[Val]| vs.iter().map(get).collect::<Vec<_>>();
        let go = |g: &Goto| (g.to, all(&g.args));
        (at, args) = match &block.end {
            End::Goto(g) => go(g),
            End::If(c, yes, no, span) => go(if truth(&get(c), *span)? { yes } else { no }),
            End::Next { list: l, at, body, done } => {
                let Value::Int(n) = get(at) else { panic!("a position") };
                match list(&get(l)).get(n as usize) {
                    Some(x) => {
                        let mut args = vec![x.clone(), Value::Int(n + 1)];
                        args.extend(all(&body.args));
                        (body.to, args)
                    }
                    None => go(done),
                }
            }
            End::Return(v) => return Ok(Exit::Value(get(v))),
            End::TailCall { f, args, test, span } => {
                let args = all(args);
                if *test {
                    let v = callee(it, w, m, f, taken, args, &get, *span)?;
                    return Ok(Exit::Value(Value::Bool(truth(&v, *span)?)));
                }
                let next = match f {
                    Callee::Fn(id) => Some(((m, *id), vec![])),
                    Callee::Sibling(id) => Some(((m, *id), taken.to_vec())),
                    Callee::Val(v) => known(w, &get(v)).filter(|(id, _)| takes(w, *id, args.len())),
                    _ => None,
                };
                // (An error for the arguments is shown at the first call: a
                // function that failed to match them would hide it.)
                return match next {
                    Some((id, taken)) if !can_miss(&w.modules[id.0].bodies[id.1 .0 as usize]) => {
                        step(w)?;
                        Ok(Exit::Next(id, taken, args))
                    }
                    _ => callee(it, w, m, f, taken, args, &get, *span).map(Exit::Value),
                };
            }
            End::Fail(why, v, span) => return Err(fail(it, b, *why, &get(v), *span, call_at)),
        };
    }
}

fn can_miss(b: &Body) -> bool {
    b.blocks.iter().any(|b| matches!(b.end, End::Fail(Why::NoClause | Why::Broken(ast::PromiseKind::Requires), ..)))
}

/// What the types say is true.
fn types_hold(b: &Body, v: Val, x: &Value) {
    // (Large lists are read once only.)
    if !matches!(x, Value::List(l) if l.len() > 50) {
        assert!(b.ty(v).contains(x), "v{} is said to be {:?}: {}", v.0, b.ty(v), x.repr());
    }
}

#[allow(clippy::too_many_arguments)]
fn callee(
    it: &mut Interp,
    w: &World,
    m: usize,
    f: &Callee,
    taken: &[Value],
    args: Vec<Value>,
    get: &dyn Fn(&Val) -> Value,
    span: Span,
) -> Fallible<Value> {
    let module = &w.modules[m];
    match f {
        Callee::Fn(id) => {
            step(w)?;
            run(it, w, (m, *id), vec![], args, span)
        }
        Callee::Sibling(id) => {
            step(w)?;
            run(it, w, (m, *id), taken.to_vec(), args, span)
        }
        Callee::Native(n) => {
            let is = |g: &&hir::Global| matches!(g.is, hir::Is::Native(x) if x.at == *n);
            let name = module.globals.iter().find(is).expect("its name").stored;
            let f = it.globals.get(&name).cloned().expect("a function of the language");
            call(it, w, f, args, span)
        }
        Callee::Val(v) => call(it, w, get(v), args, span),
    }
}

fn constant(c: &Const) -> Value {
    match c {
        Const::Unit => Value::Unit,
        Const::Bool(b) => Value::Bool(*b),
        Const::Int(n) => Value::Int(*n),
        Const::Float(x) => Value::Float(*x),
        Const::Big(n) => Value::Big(n.clone()),
        Const::Text(t) => Value::text(t),
        Const::Symbol(s) => Value::Symbol(*s),
    }
}

/// The pattern that asks the same question.
fn pattern(t: &Test) -> Option<PatKind> {
    let any = || Pattern::new(PatKind::Wildcard, Span::default());
    Some(match t {
        Test::Record => PatKind::Record(vec![]),
        Test::Key(k) => PatKind::Record(vec![(k.name(), any())]),
        Test::Ctor(c, n) => PatKind::Ctor(*c, (0..*n).map(|_| any()).collect()),
        Test::List { n, more } => PatKind::List((0..*n).map(|_| any()).collect(), more.then_some(None)),
        Test::Same(c) => match c {
            Const::Unit => PatKind::Unit,
            Const::Bool(b) => PatKind::Bool(*b),
            Const::Int(n) => PatKind::Int(*n),
            Const::Float(x) => PatKind::Float(*x),
            Const::Big(n) => PatKind::Big(n.clone()),
            Const::Text(t) => PatKind::Text(t.clone()),
            Const::Symbol(s) => PatKind::Symbol(*s),
        },
        Test::Between(a, b) => PatKind::Range(*a, *b),
        Test::Starts(t) => PatKind::Prefix(t.clone(), Box::new(any())),
        Test::Field(_) | Test::Callable | Test::Good | Test::Bad => return None,
    })
}

fn field(v: &Value, k: Sym) -> Option<Value> {
    match v {
        Value::Record(r) => r.get(&k.name()).cloned(),
        Value::Variant(v) => v.ctor.fields.iter().position(|f| *f == k).map(|i| v.fields[i].clone()),
        _ => None,
    }
}

fn test(it: &Interp, v: &Value, t: &Test) -> bool {
    match t {
        Test::Field(k) => field(v, *k).is_some(),
        Test::Callable => matches!(v, Value::Func(_) | Value::Builtin(_) | Value::Ctor(_)),
        Test::Good => matches!(it.wrap(v), Wrap::Some | Wrap::Ok),
        Test::Bad => matches!(it.wrap(v), Wrap::None | Wrap::Err),
        t => match_pattern(&Pattern::new(pattern(t).expect("a pattern"), Span::default()), v, &SymMap::default(), &mut Vec::new()),
    }
}

/// `r` with these fields.
fn with(it: &mut Interp, r: Option<&Value>, fields: Vec<(Sym, Value)>) -> Value {
    let mut values: Vec<&Value> = r.into_iter().collect();
    values.extend(fields.iter().map(|f| &f.1));
    let s = Span::default();
    vm(it, &values, |v| {
        let n = r.iter().count();
        let mut items: Vec<RecordItem> = r.iter().map(|_| RecordItem::Spread(v(0, s))).collect();
        items.extend(fields.iter().enumerate().map(|(i, f)| RecordItem::Field(f.0.name(), s, v(i + n, s))));
        Expr::new(ExprKind::Record(items), s)
    })
    .expect("a record")
}

fn op(it: &mut Interp, w: &World, m: usize, taken: &[Value], vals: &[Option<Value>], i: &Inst) -> Fallible<Value> {
    let get = |v: &Val| vals[v.0 as usize].clone().expect("a value computed before");
    let global = |g: &hir::GlobalId| w.modules[m].globals[g.0 as usize].stored;
    let (span, extra) = i.span;
    Ok(match &i.op {
        Op::Const(c) => constant(c),
        Op::Captured(i) => taken[*i as usize].clone(),
        Op::Sibling(f) => closure(it, w, (m, *f), taken),
        Op::Global(g, known) => match it.globals.get(&global(g)) {
            Some(v) => v.clone(),
            None => {
                assert!(!known, "`{}` surely has a value", global(g));
                return Err(it.unknown_name(global(g), &Default::default(), span));
            }
        },
        Op::Defined(g) => Value::Bool(it.globals.contains_key(&global(g))),
        Op::SetGlobal(g, v) => {
            it.bind_global(&Pattern::new(PatKind::Bind(global(g)), span), get(v))?;
            Value::Unit
        }
        Op::Closure(f, vs) => closure(it, w, (m, *f), &vs.iter().map(get).collect::<Vec<_>>()),
        Op::Unary(op, x) => match (op, get(x)) {
            (UnOp::Not, Value::Bool(x)) => Value::Bool(!x),
            (_, x) => vm(it, &[&x], |v| Expr::new(ExprKind::Unary(*op, Box::new(v(0, extra))), span))?,
        },
        Op::Binary(op, x, y) => binop(*op, &get(x), &get(y), span)?,
        Op::Range(x, y) => vm(it, &[&get(x), &get(y)], |v| Expr::new(ExprKind::Range(Box::new(v(0, span)), Box::new(v(1, span))), span))?,
        Op::Index(x, y) => vm(it, &[&get(x), &get(y)], |v| Expr::new(ExprKind::Index(Box::new(v(0, span)), Box::new(v(1, extra))), span))?,
        Op::Test(x, t) => Value::Bool(test(it, &get(x), t)),
        Op::Field(x, k) => field(&get(x), *k).expect("a field"),
        Op::Part(x, i) => match get(x) {
            Value::Variant(v) => v.fields[*i as usize].clone(),
            x => list(&x)[*i as usize].clone(),
        },
        Op::Rest(x, i) => match get(x) {
            Value::Text(t) => Value::text(&t.as_str()[*i as usize..]),
            x => Value::list(list(&x)[*i as usize..].to_vec()),
        },
        Op::List(vs) => Value::list(vs.iter().map(get).collect()),
        Op::Append(l, x, how) => {
            let (l, x) = (get(l), get(x));
            let more = match (how, &x) {
                (Spread::One, x) => std::slice::from_ref(x),
                (Spread::All, Value::List(x)) => x.as_slice(),
                (Spread::All, x) => {
                    return Err(error(it, &[x], |v| Expr::new(ExprKind::List(vec![ListItem::Spread(v(0, extra))]), span)));
                }
            };
            if *how == Spread::All && list(&l).len() + more.len() > MAX_LIST {
                return Err(too_big(true, span));
            }
            Value::list([list(&l), more].concat())
        }
        Op::Sized(l) => match get(l) {
            l if list(&l).len() > MAX_LIST => return Err(too_big(true, span)),
            l => l,
        },
        Op::Record(fs) => with(it, None, fs.iter().map(|(k, v)| (*k, get(v))).collect()),
        Op::With(r, fs) => with(it, Some(&get(r)), fs.iter().map(|(k, v)| (*k, get(v))).collect()),
        Op::Merge(r, x) => vm(it, &[&get(r), &get(x)], |v| {
            Expr::new(ExprKind::Record(vec![RecordItem::Spread(v(0, span)), RecordItem::Spread(v(1, span))]), span)
        })?,
        Op::Text(vs) => {
            let vs: Vec<Value> = vs.iter().map(get).collect();
            let v = vm(it, &vs.iter().collect::<Vec<_>>(), |v| {
                Expr::new(ExprKind::Template((0..vs.len()).map(|i| TemplatePart::Expr(v(i, span))).collect()), span)
            })?;
            assert!(matches!(&v, Value::Text(t) if t.as_str().len() <= MAX_TEXT));
            v
        }
        Op::Call(f, args) => {
            let args = args.iter().map(get).collect();
            callee(it, w, m, f, taken, args, &get, span)?
        }
        Op::Items(x, names) => match (get(x), names) {
            (x @ Value::List(_), 1) => x,
            (Value::Set(s), 1) => Value::list(s.keys().cloned().collect()),
            (Value::Dict(d), 2) => Value::list(d.iter().map(|(k, v)| Value::list(vec![k.clone(), v.clone()])).collect()),
            (x, _) => {
                return Err(error(it, &[&x], |v| {
                    let any = || Pattern::new(PatKind::Wildcard, extra);
                    let unit = Expr::new(ExprKind::Unit, extra);
                    let body = lambda(None, (0..*names).map(|_| any()).collect(), vec![], None, unit);
                    let body = Expr::new(ExprKind::Lambda(body), extra);
                    Expr::new(ExprKind::For(Box::new(v(0, span)), Box::new(body)), span)
                }));
            }
        },
        Op::Turn => {
            step(w)?;
            Value::Unit
        }
        Op::Change { from, path, op, value } => {
            // The same change of a name, in the virtual machine.
            let mut values = vec![get(from), get(value)];
            values.extend(path.iter().filter_map(|s| if let Step::Index(i, ..) = s { Some(get(i)) } else { None }));
            vm(it, &values.iter().collect::<Vec<_>>(), |v| {
                let mut next = 2..;
                let path = path.iter().map(|s| match s {
                    Step::Field(k, at) => ast::Step::Field(k.name(), *at),
                    Step::Index(_, at, whole) => ast::Step::Index(v(next.next().expect("an index"), *at), *whole),
                });
                let change = ast::Change { from: v(0, extra), path: path.collect(), op: *op, value: v(1, span) };
                Expr::new(ExprKind::Change(Box::new(change)), span)
            })?
        }
    })
}

fn fail(it: &mut Interp, b: &Body, why: Why, v: &Value, span: Span, call_at: Span) -> Box<Diagnostic> {
    match why {
        Why::NoCase => error(it, &[v], |x| Expr::new(ExprKind::Match(Box::new(x(0, span)), vec![]), span)),
        Why::NoMatch => it.bind_global(&Pattern::new(PatKind::Or(vec![]), span), v.clone()).expect_err("no match"),
        Why::NoClause => {
            // A function of the same name that accepts nothing.
            let args = list(v).to_vec();
            let any = args.iter().map(|_| Pattern::new(PatKind::Wildcard, span)).collect();
            let never = Expr::new(ExprKind::Bool(false), span);
            let f = lambda(b.def.as_ref().expect("a function").name, any, vec![], Some(never), Expr::new(ExprKind::Unit, span));
            let f = it.eval_top(&Expr::new(ExprKind::Lambda(f), span)).expect("a function");
            it.call(f, args, call_at).err().expect("no definition")
        }
        Why::NoField(k) => {
            // (Another `k` may exist: here, the name is a local one.)
            let hidden = it.globals.get(&k).cloned();
            it.globals.remove(k);
            let d = error(it, &[v], |x| Expr::new(ExprKind::Field(Box::new(x(0, span)), k.name(), span), span));
            hidden.into_iter().for_each(|f| drop(it.globals.insert(k, f)));
            d
        }
        Why::NoMethod(k) => error(it, &[v], |x| Expr::new(ExprKind::Method(Box::new(x(0, span)), k, vec![], span), span)),
        Why::Rule(name) => panic!("{name} sees to its condition"),
        Why::Broken(kind) => {
            let names = list(v).iter().map(|p| match list(p) {
                [Value::Text(name), v] => (Sym::new(name), v.clone()),
                _ => panic!("a name and its value"),
            });
            let names = names.filter(|(_, v)| !matches!(v, Value::Func(_) | Value::Builtin(_))).map(|(k, v)| (k, v.repr())).collect();
            broken_promise(kind, span, b.def.as_deref(), names, call_at)
        }
        Why::NotWrapped | Why::Outside => error(it, &[v], |x| Expr::new(ExprKind::Try(Box::new(x(0, span))), span)),
    }
}
