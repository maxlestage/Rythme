//! Channels: values that go from a task to another while both run.
//!
//! `channel()` makes one, `send` puts a copy of a value in it, `receive`
//! takes the oldest one, and `for x in channel` takes them all until
//! `close`. A `Channel` is the same one in every task that has it.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::group::On;
use super::work::{self, Work};
use super::*;

pub struct Chan {
    /// Its number, the same in every thread: `Channel(1)`.
    pub number: u32,
    /// How many values may wait in it.
    most: Option<usize>,
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    values: VecDeque<Plain>,
    closed: bool,
    /// The tasks that wait for a value, or for some room.
    waiting: Vec<Arc<Work>>,
}

/// What a task waits for in a channel.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Value,
    Room,
}

static NUMBER: AtomicU32 = AtomicU32::new(1);

impl Chan {
    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Something changed: those that wait look again.
    fn ring(&self) {
        let waiting = std::mem::take(&mut self.inner().waiting);
        waiting.iter().for_each(|w| w.ring());
    }

    /// Whoever needs this has it, or never will.
    pub fn is_ready(&self, need: Need) -> bool {
        self.ready(&self.inner(), need)
    }

    fn ready(&self, inner: &Inner, need: Need) -> bool {
        inner.closed
            || match need {
                Need::Value => !inner.values.is_empty(),
                Need::Room => self.most.is_none_or(|n| inner.values.len() < n),
            }
    }

    /// `f`, once this channel is ready for it; `None` when that never comes.
    fn when<A>(self: &Arc<Chan>, need: Need, f: impl FnOnce(&mut Inner) -> A) -> Result<A, Never> {
        // A value often comes sooner than a thread falls asleep.
        work::soon(|| self.is_ready(need));
        let mut inner = self.inner();
        if !self.ready(&inner, need) {
            drop(inner);
            let me = work::me();
            let come = waiting(|| loop {
                let mut inner = self.inner();
                if self.ready(&inner, need) {
                    return true;
                }
                if !inner.waiting.iter().any(|w| Arc::ptr_eq(w, &me)) {
                    inner.waiting.push(me.clone());
                }
                drop(inner);
                if me.is_stopped() || !group::pause(&me, On::Channel(self.clone(), need)) {
                    return false;
                }
            });
            inner = self.inner();
            if !come {
                inner.waiting.retain(|w| !Arc::ptr_eq(w, &me));
                return Err(if me.is_stopped() { Never::Stopped } else { Never::Alone });
            }
            // (Another task may have taken the value meanwhile.)
            if !self.ready(&inner, need) {
                drop(inner);
                return self.when(need, f);
            }
        }
        Ok(f(&mut inner))
    }
}

/// Why what a task waits for never comes.
enum Never {
    /// The task is asked to stop.
    Stopped,
    /// Every other task that could do it is over, or waits too.
    Alone,
}

fn channel_ctor() -> Rc<CtorInfo> {
    thread_local! {
        static CTOR: Rc<CtorInfo> = hidden_ctor("Channel");
    }
    CTOR.with(Rc::clone)
}

pub fn is_channel(v: &Value) -> bool {
    matches!(v, Value::Variant(var) if is_one(var))
}

fn is_one(v: &Variant) -> bool {
    Rc::ptr_eq(&v.ctor, &channel_ctor())
}

thread_local! {
    /// The channels that a value of this thread stands for, by their number.
    static CHANNELS: RefCell<Table<Arc<Chan>>> = RefCell::default();
}

/// The value of this thread that stands for a channel.
pub fn value_of(chan: &Arc<Chan>) -> Value {
    CHANNELS.with(|t| {
        let mut t = t.borrow_mut();
        t.value(chan.number).unwrap_or_else(|| t.put(chan.number, chan.clone(), channel_ctor(), |_| true))
    })
}

/// The channel that a variant stands for, if it is one.
pub fn of_variant(v: &Variant) -> Option<Arc<Chan>> {
    match v.fields.first() {
        Some(Value::Int(n)) if is_one(v) => CHANNELS.with(|t| t.borrow().get(u32::try_from(*n).ok()?).cloned()),
        _ => None,
    }
}

/// The channel a value stands for, or an error saying what `f` expects.
fn chan(v: &Value, f: &str, span: Span) -> Fallible<Arc<Chan>> {
    if let Value::Variant(var) = v {
        if let Some(c) = of_variant(var) {
            return Ok(c);
        }
    }
    let shown = v.describe();
    Err(Diagnostic::error("E006", t!("`{f}` expects a Channel, not {shown}", "`{f}` attend un Channel, pas {shown}"))
        .at(span)
        .help(t!(
            "make it with `messages = channel()`, and give it to the tasks that use it",
            "créez-le avec `messages = channel()`, et donnez-le aux tâches qui s'en servent"
        ))
        .boxed())
}

/// `channel()`, `channel(most)`.
pub fn channel(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    numbered(it, a, span, || NUMBER.fetch_add(1, Ordering::Relaxed))
}

/// The same with a number that the caller chooses: the random tests compare
/// two runs of a program, which must show the same `Channel(1)`.
#[doc(hidden)]
pub fn numbered(_: &mut Interp, a: &[Value], span: Span, number: impl FnOnce() -> u32) -> Fallible<Value> {
    let most = match a.first() {
        None => None,
        Some(Value::Int(n)) if *n >= 1 => usize::try_from(*n).ok(),
        Some(v) => {
            let shown = v.describe();
            return Err(Diagnostic::error(
                "E006",
                t!(
                    "`channel` expects how many values may wait in it, at least 1, not {shown}",
                    "`channel` attend le nombre de valeurs qui peuvent y attendre, au moins 1, pas {shown}"
                ),
            )
            .at(span)
            .help(t!("without a limit: `channel()`", "sans limite : `channel()`"))
            .boxed());
        }
    };
    Ok(value_of(&Arc::new(Chan { number: number(), most, inner: Mutex::default() })))
}

/// `send(channel value)`.
pub fn send(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let c = chan(&a[0], "send", span)?;
    let v = plain(it, &a[1]).map_err(|why| {
        let message = match why {
            Stuck::Function => t!("a function cannot go in a channel", "une fonction ne peut pas passer par un canal"),
            Stuck::Running => t!("a task that still runs cannot go in a channel", "une tâche en cours ne peut pas passer par un canal"),
            Stuck::Deep => t!(
                "this value has too many values inside each other to go in a channel",
                "cette valeur a trop de valeurs les unes dans les autres pour passer par un canal"
            ),
        };
        let mut d = Diagnostic::error("E023", message).at(span);
        if why == Stuck::Running {
            d = d.help(t!("send its result: `send(channel await task)`", "envoyez son résultat : `send(canal await tache)`"));
        }
        d.boxed()
    })?;
    let sent = c.when(Need::Room, |inner| {
        if inner.closed {
            return false;
        }
        inner.values.push_back(v);
        true
    });
    match sent {
        Ok(true) => c.ring(),
        Ok(false) => {
            return Err(Diagnostic::error("E023", t!("this channel is closed", "ce canal est fermé"))
                .at(span)
                .label(t!("nothing more can be sent in it", "on ne peut plus rien y envoyer"))
                .help(t!("call `close` after the last `send`", "appelez `close` après le dernier `send`"))
                .boxed())
        }
        Err(Never::Stopped) => return Err(stopped_here(span)),
        Err(Never::Alone) => {
            let label = t!("nothing can receive from it any more", "plus rien ne peut en recevoir");
            let help = t!(
                "start the task that receives before this `send`, or make the channel without a limit: `channel()`",
                "lancez la tâche qui reçoit avant ce `send`, ou créez le canal sans limite : `channel()`"
            );
            return Err(waits_forever(Need::Room, label, help, span));
        }
    }
    Ok(Value::Unit)
}

fn lonely(need: Need) -> String {
    match need {
        Need::Value => t!("this waits forever: the channel is empty", "ceci attend pour toujours : le canal est vide"),
        Need::Room => t!("this waits forever: the channel is full", "ceci attend pour toujours : le canal est plein"),
    }
}

/// The error of a wait without an end: another error is often the reason.
pub fn is_lonely(message: &str) -> bool {
    [Need::Value, Need::Room].iter().any(|n| lonely(*n) == message)
}

/// The error of a wait that nothing can end.
fn waits_forever(need: Need, label: String, help: String, span: Span) -> Box<Diagnostic> {
    let d = Diagnostic::error("E023", lonely(need)).at(span).label(label);
    match group::here().failure() {
        Some(shown) => {
            let why = t!("a task stopped with an error:", "une tâche s'est arrêtée sur une erreur :");
            d.note(format!("{why}\n{}", shown.trim_end()))
        }
        None => d.help(help),
    }
    .boxed()
}

/// The next value of a channel; `None` when it is closed and empty.
fn next(it: &Interp, c: &Arc<Chan>, span: Span) -> Fallible<Option<Value>> {
    match c.when(Need::Value, |inner| inner.values.pop_front()) {
        Ok(Some(v)) => {
            // (Without a limit, no `send` waits.)
            if c.most.is_some() {
                c.ring();
            }
            Ok(Some(value(it, &v)))
        }
        Ok(None) => Ok(None),
        Err(Never::Stopped) => Err(stopped_here(span)),
        Err(Never::Alone) => {
            let label = t!("nothing can send in it any more", "plus rien ne peut y envoyer de valeur");
            let help = t!(
                "the task that sends calls `close(channel)` when it has finished;\nit is started before this line, with `async fn`",
                "la tâche qui envoie appelle `close(canal)` quand elle a fini ;\nelle est lancée avant cette ligne, avec `async fn`"
            );
            Err(waits_forever(Need::Value, label, help, span))
        }
    }
}

/// `receive(channel)`: `Some(value)`, or `None`.
pub fn receive(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let c = chan(&a[0], "receive", span)?;
    Ok(match next(it, &c, span)? {
        Some(v) => it.some(v),
        None => it.none(),
    })
}

/// The next turn of `for x in channel`.
#[cold]
#[inline(never)]
pub fn next_turn(it: &Interp, v: &Value, span: Span) -> Fallible<Option<Value>> {
    let c = chan(v, "for", span)?;
    next(it, &c, span)
}

/// `close(channel)`: nothing more is sent.
pub fn close(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let c = chan(&a[0], "close", span)?;
    c.inner().closed = true;
    c.ring();
    Ok(Value::Unit)
}
