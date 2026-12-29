//! The tasks: the threads, the channels and the waits are those of `rythme`
//! (`crates/rythme-vm/src/tasks.rs`); here is what it asks of a program of
//! machine code ([`Host`], [`Loaded`]). Each thread has its own copy of the
//! program, whose names receive a copy of the values that a task reads.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use rythme::diagnostic::{Diagnostic, Fallible};
use rythme::interp::Interp;
use rythme::source::Span;
use rythme::symbol::Sym;
use rythme::tasks::{self, carried, carry, Carried, Flag, Host, Own as Sendable, Program, Read};
use rythme::value::{Shape, Value};

use crate::abi::{Assembled, Info};
use crate::bridge::Bridge;
use crate::calls::{self, Machine};
use crate::map::{self, Own, Tree, UNIT};
use crate::{abi, alloc, failure, image, list, live, load, object, state, value, with_interp, Raw, State};

/// The program, for the threads of its tasks.
struct Whole {
    code: Assembled,
    info: Arc<Info>,
}

static WHOLE: OnceLock<Whole> = OnceLock::new();

/// For a program with tasks: `rythme` may start them.
pub fn begin(code: Assembled, info: &Arc<Info>) {
    let _ = WHOLE.set(Whole { code, info: info.clone() });
    tasks::set_host(Host { run, read });
    let nothing = || (String::new(), PathBuf::new());
    let ((name, base), (src, _)) = (nothing(), nothing());
    tasks::set_program(Some(Program { name, src, path: None, base, load: open }));
    know();
}

/// What the machine of `rythme` must find to start a task and to read what
/// another one sent.
fn know() {
    let (state, ctors) = (state(), &state().ctors().0);
    let bodies = state.info.tasks.iter().map(|task| {
        // SAFETY: the table has as many values as `Info::constants`.
        let body = unsafe { *image().constants.add(task.constant as usize) };
        (Sym::new(&task.name), calls::value(body))
    });
    // (Before: each one needs the machine too.)
    let bodies: Vec<(Sym, Value)> = bodies.collect();
    with_interp(|it| {
        for (c, ctor) in state.info.ctors.iter().zip(ctors).filter(|(c, _)| !abi::CTORS.contains(&c.stored.as_str())) {
            it.types.entry(Sym::new(&c.type_stored)).or_default().push(ctor.clone());
        }
        bodies.into_iter().for_each(|(name, body)| {
            it.globals.insert(name, body);
        });
    });
}

// ----- the code of a task ----------------------------------------------------

static NEVER: AtomicBool = AtomicBool::new(false);

/// The machine code does not have to stop (yet).
pub fn never_stops() {
    // SAFETY: the place that the machine code reads, on this thread only.
    unsafe { *image().stop = &NEVER };
}

thread_local! {
    /// The functions that tasks of this thread gave: something may still read
    /// them (`await` gives them again and again).
    static GIVEN: RefCell<Vec<Raw>> = const { RefCell::new(Vec::new()) };
}

fn run(it: &mut Interp, body: Value, args: Vec<Value>, span: Span) -> Fallible<Value> {
    let bits = match &body {
        Value::Func(f) => calls::ours(f).expect("a function of the program"),
        _ => unreachable!("the body of a task"),
    };
    let f = list::function_at(bits);
    let given: Vec<Own> = args.into_iter().map(|v| Own::new(Bridge::now().raw(v))).collect();
    let alone = !failure::inside() && tasks::inside();
    let flag = Flag::now();
    // SAFETY: as `never_stops`; `flag` lives longer.
    let before = unsafe { (*image().stop, *image().stop = flag.at()).0 };
    let r = calls::root(it, span, || {
        let machine = Machine::find(f, given.len()).expect("a function that takes these arguments");
        if machine.is_too_deep() {
            return Err(calls::too_deep(span));
        }
        failure::task(|| {
            let given: Vec<Raw> = given.into_iter().map(Own::take).collect();
            let out = Own::new(machine.call(&given));
            let mut bridge = Bridge::default();
            let v = bridge.value(out.raw());
            if bridge.functions {
                GIVEN.with(|g| g.borrow_mut().push(out.take()));
            }
            v
        })
    });
    // SAFETY: as above.
    unsafe { *image().stop = before };
    if alone {
        // (Functions do not leave this thread: nothing asks for them now.)
        GIVEN.with(|g| g.take()).into_iter().for_each(list::forget);
        live::tell();
        alloc::share();
    }
    r
}

// ----- the values of the names ------------------------------------------------

/// A copy of a value of the machine code, for another thread.
enum Sent {
    /// The name has no value yet.
    Nothing,
    /// A value that is all in its two words.
    Whole(i64, i64),
    Object(Carried),
    List(Vec<Sent>),
    Record(Vec<String>, Vec<Sent>),
    /// A value of a `type`, with the number of its constructor.
    Variant(i64, Vec<Sent>),
    /// A function of the program: the first number is its own (`FUNCTIONS`).
    Function(u32, i64, Vec<Sent>),
    /// One of the language.
    Language(Box<Sent>),
    /// The keys, with their values for a dict.
    Set(Vec<Sent>),
    Dict(Vec<Sent>),
}

/// More values than this inside of each other are not sent.
const LEVELS: usize = 10_000;

/// What stays on its thread: a task that runs, too many levels, a function
/// that the thread of a task may not have.
struct Stuck;

struct Sending<'a> {
    it: &'a Interp,
    /// May it hold functions, and does it?
    may: bool,
    functions: bool,
}

impl Sending<'_> {
    fn all(&mut self, xs: impl Iterator<Item = Raw>, level: usize) -> Result<Vec<Sent>, Stuck> {
        xs.map(|x| self.sent(x, level + 1)).collect()
    }

    fn sent(&mut self, r: Raw, level: usize) -> Result<Sent, Stuck> {
        if level > LEVELS {
            return Err(Stuck);
        }
        Ok(match r.kind & 0xFF {
            abi::NOTHING => Sent::Nothing,
            abi::OBJECT => carry(self.it, &value(r.kind, r.bits)).map(Sent::Object).ok_or(Stuck)?,
            abi::LIST => Sent::List(self.all(list::all(r), level)?),
            abi::RECORD => {
                let names = list::shape(r).names().iter().map(|n| n.to_string()).collect();
                Sent::Record(names, self.all(list::all(r), level)?)
            }
            abi::VARIANT => Sent::Variant(list::of(r), self.all(list::all(r), level)?),
            abi::FUNCTION if list::of(r) == abi::LANGUAGE => Sent::Language(Box::new(self.sent(list::elements(r)[0], level + 1)?)),
            abi::FUNCTION if !self.may => return Err(Stuck),
            abi::FUNCTION => {
                self.functions = true;
                let own = FUNCTIONS.with(|f| {
                    let mut f = f.borrow_mut();
                    let next = f.len() as u32;
                    f.entry(r.bits).or_insert_with(|| (next, Own::of(r))).0
                });
                Sent::Function(own, list::of(r), self.all(list::all(r), level)?)
            }
            abi::DICT => Sent::Dict(self.all(map::parts(r).into_iter(), level)?),
            abi::SET => Sent::Set(self.all(map::parts(r).into_iter(), level)?),
            _ => Sent::Whole(r.kind, r.bits),
        })
    }
}

/// The value for this thread, whose caller owns it.
fn received(it: &Interp, s: &Sent) -> Raw {
    let all = |xs: &[Sent]| xs.iter().map(|x| received(it, x)).collect::<Vec<Raw>>().into_iter();
    match s {
        Sent::Nothing => Raw { kind: abi::NOTHING, bits: 0 },
        Sent::Whole(kind, bits) => Raw { kind: *kind, bits: *bits },
        Sent::Object(v) => object(carried(it, v)),
        Sent::List(xs) => list::make(all(xs)),
        Sent::Record(names, xs) => {
            let names = names.iter().map(|n| Rc::from(n.as_str())).collect();
            list::record(Rc::new(Shape::new(names)), all(xs))
        }
        Sent::Variant(number, xs) => list::variant(*number, all(xs)),
        Sent::Language(f) => list::function(abi::LANGUAGE, all(std::slice::from_ref(f))),
        Sent::Function(own, number, xs) => {
            if let Some(f) = RECEIVED.with(|f| f.borrow().get(own).map(|f| list::dup(f.raw()))) {
                return f;
            }
            // (The one that the code of this thread reads too, for a function
            // without anything from around it.)
            let constants = &state().info.constants;
            let known = constants.iter().position(|c| *c == abi::Constant::Function(*number as u32)).filter(|_| xs.is_empty());
            // SAFETY: the table has as many values as `Info::constants`.
            let f = match known {
                Some(i) => list::dup(unsafe { *image().constants.add(i) }),
                None => list::function(*number, all(xs)),
            };
            RECEIVED.with(|r| r.borrow_mut().insert(*own, Own::of(f)));
            f
        }
        // (Its keys may come in another order: symbols compare by thread.)
        Sent::Set(xs) => map::make(Tree::from_pairs(all(xs).map(|k| (Own::new(k), Own::new(UNIT))).collect()), true),
        Sent::Dict(xs) => {
            let mut parts = all(xs);
            let pairs = std::iter::from_fn(|| Some((Own::new(parts.next()?), Own::new(parts.next()?))));
            map::make(Tree::from_pairs(pairs.collect()), false)
        }
    }
}

/// A copy already made of the value of a name.
#[derive(Clone)]
struct Copy {
    copy: Arc<Sent>,
    functions: bool,
}

thread_local! {
    /// The number of each function sent, by its address: it stays the same one
    /// (`==`) in all the names that hold it. (Only names that never change
    /// give functions: there are few.)
    static FUNCTIONS: RefCell<HashMap<i64, (u32, Own)>> = RefCell::default();
    /// The functions received, by these numbers.
    static RECEIVED: RefCell<HashMap<u32, Own>> = RefCell::default();
    /// For each name, the copy already made and the value it is one of, which
    /// this keeps: a table that a thousand tasks read is copied once.
    static SENT: RefCell<HashMap<u32, (Own, Copy)>> = RefCell::default();
}

/// The copy of the value of this name; `None`: it cannot be sent (now).
fn copied(it: &Interp, global: u32) -> Option<Copy> {
    // SAFETY: the table has as many values as `Info::globals`.
    let r = unsafe { *image().globals.add(global as usize) };
    let known = SENT.with(|s| {
        let s = s.borrow();
        let (old, copy) = s.get(&global)?;
        ((old.raw().kind, old.raw().bits) == (r.kind, r.bits)).then(|| copy.clone())
    });
    if known.is_some() {
        return known;
    }
    let mut sending = Sending { it, may: state().info.again[global as usize].is_some(), functions: false };
    let sent = sending.sent(r, 0).ok()?;
    let copy = Copy { copy: Arc::new(sent), functions: sending.functions };
    let old = SENT.with(|s| s.borrow_mut().insert(global, (Own::of(r), copy.clone())));
    drop(old);
    Some(copy)
}

/// See `Host::read`: only on the thread of the program.
fn read(it: &Interp, task: Sym) -> Option<Read> {
    alloc::share();
    let info = &state().info;
    let name = task.name();
    let task = info.tasks.iter().find(|t| *t.name == *name).expect("a task of the program");
    let mut out: Vec<(String, Sendable)> = Vec::with_capacity(task.reads.len());
    let mut todo = task.reads.clone();
    let mut seen: std::collections::HashSet<u32> = todo.iter().copied().collect();
    while let Some(global) = todo.pop() {
        let copy = copied(it, global)?;
        if copy.functions {
            todo.extend(info.again[global as usize].as_ref()?.iter().copied().filter(|g| seen.insert(*g)));
        }
        out.push((info.globals[global as usize].clone(), copy.copy));
    }
    Some((out, task.apart))
}

/// Forgets what this thread keeps for its tasks.
pub fn forget() {
    SENT.with(|s| s.take());
    FUNCTIONS.with(|f| f.take());
    RECEIVED.with(|f| f.take());
    GIVEN.with(|g| g.take()).into_iter().for_each(list::forget);
}

// ----- the threads --------------------------------------------------------------

/// The program on the thread of a task.
struct There {
    it: Box<Interp>,
    /// The place of each name.
    places: HashMap<String, u32>,
    /// What each one was given.
    given: HashMap<u32, Sendable>,
    state: *mut State,
    /// Its code, freed after all the others.
    code: Option<load::Loaded>,
}

fn open(_: &Program, prepare: &dyn Fn(&mut Interp)) -> Option<Box<dyn tasks::Loaded>> {
    let Whole { code, info } = WHOLE.get()?;
    let code = load::put(code).ok()?;
    let state = crate::prepare(info, Vec::new());
    calls::limit(rythme::interp::stack_budget() + (128 << 20), info.once as usize + crate::MARGIN);
    let mut it = Box::new(Interp::new());
    prepare(&mut it);
    it.stack_base = calls::highest();
    calls::lend(&mut it, || {
        crate::constants();
        know();
    });
    never_stops();
    let places = info.globals.iter().cloned().zip(0..).collect();
    // (What each thread has for itself is not left over.)
    live::set(0);
    Some(Box::new(There { it, places, given: HashMap::new(), state, code: Some(code) }))
}

impl tasks::Loaded for There {
    fn interp(&mut self) -> &mut Interp {
        &mut self.it
    }

    fn make(&mut self, _: Sym) -> Result<(), Box<Diagnostic>> {
        Ok(())
    }

    fn put(&mut self, name: &str, v: &Sendable) {
        let global = self.places[name];
        if self.given.get(&global).is_some_and(|old| Arc::ptr_eq(old, v)) {
            return;
        }
        let before = live::now();
        let new = received(&self.it, v.downcast_ref::<Sent>().expect("a value that `read` gave"));
        // SAFETY: the table has as many places as `Info::globals`, and no code
        // of the program runs on this thread now.
        list::forget(unsafe { image().globals.cast_mut().add(global as usize).replace(new) });
        live::set(before);
        self.given.insert(global, v.clone());
    }
}

impl Drop for There {
    fn drop(&mut self) {
        crate::forget_all();
        alloc::share();
        // SAFETY: `prepare` gave it, and nothing of the program runs any more.
        unsafe { crate::close(self.state) };
        self.code = None;
    }
}
