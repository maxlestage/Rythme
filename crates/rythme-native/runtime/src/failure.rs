//! The errors. Outside of a task, the first one is shown and ends the program.
//! In a task it is its result: it leaves the functions of the runtime as a
//! panic without a message, and the machine code by `landing`; what the frames
//! of both held is freed on the way.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

use rythme::diagnostic::{self, Diagnostic, Fallible};
use rythme::io;

use crate::{caller, counts, landing, list, show_count, state, Here, Raw, Trace, NONE};

thread_local! {
    /// How many tasks run on this thread, each one inside of the one before.
    static INSIDE: Cell<usize> = const { Cell::new(0) };
    /// The error that stops the last one, with its calls.
    static FAILURE: RefCell<Option<Box<Diagnostic>>> = const { RefCell::new(None) };
    /// What the machine code held is free, up to the last landing.
    static FREE: Cell<bool> = const { Cell::new(false) };
}

/// This thread runs a task.
#[inline(always)]
pub fn inside() -> bool {
    INSIDE.get() > 0
}

/// Runs the code of a task.
pub fn task<T>(f: impl FnOnce() -> T) -> Fallible<T> {
    INSIDE.set(INSIDE.get() + 1);
    let r = catch_unwind(AssertUnwindSafe(f));
    INSIDE.set(INSIDE.get() - 1);
    r.map_err(|why| {
        FREE.set(false);
        FAILURE.with(|f| f.borrow_mut().take()).unwrap_or_else(|| wrong(why))
    })
}

/// While `rythme` runs `f`, which goes on after an error of a function of the
/// program: it stops as in a task.
pub fn catching<T>(f: impl FnOnce() -> T) -> T {
    INSIDE.set(INSIDE.get() + 1);
    let r = f();
    INSIDE.set(INSIDE.get() - 1);
    r
}

/// A mistake of the runtime itself, already shown.
fn wrong(why: Box<dyn Any + Send>) -> ! {
    drop(why);
    std::process::exit(101)
}

/// The end of a function of the runtime that the machine code called.
#[cold]
pub fn over(why: Box<dyn Any + Send>) -> ! {
    if FAILURE.with(|f| f.borrow().is_none()) {
        wrong(why);
    }
    drop(why);
    // SAFETY: `free` freed what the frames of machine code held, and this one
    // holds nothing.
    unsafe { landing::leave() }
}

/// The machine code that the runtime called stopped: so does the runtime.
#[cold]
pub fn go_on() -> ! {
    resume_unwind(Box::new(()))
}

/// The same, for a call that `rythme` made: it is told of an error, which it
/// gives back.
pub fn told() -> Box<Diagnostic> {
    Diagnostic::error("", "").boxed()
}

/// The error itself, with its calls: `catching`.
pub fn taken() -> Box<Diagnostic> {
    FAILURE.with(|f| f.borrow_mut().take()).expect("an error")
}

/// The machine code that the runtime called stopped.
pub fn landed() {
    FREE.set(false);
}

/// Frees what the frames of machine code hold, from this one to the last
/// landing: they never go on.
pub fn free(here: Here) {
    if FREE.replace(true) {
        return;
    }
    let state = state();
    let Here { mut site, mut fp, .. } = here;
    while site != NONE {
        let site_ = &state.info.sites[site as usize];
        if site_.held != NONE {
            for under in &state.info.helds[site_.held as usize] {
                // SAFETY: the compiler says that this frame owns a value there.
                list::forget(unsafe { *((fp - *under as usize) as *const Raw) });
            }
        }
        if site_.function == NONE {
            return;
        }
        // SAFETY: as in `trace`.
        let (up, address) = unsafe { (*(fp as *const usize), *(fp as *const usize).add(1)) };
        let Some((_, from)) = caller(state, address) else { return };
        (site, fp) = (from, up);
    }
}

/// Stops the task, or shows the error and stops the program. `trace`: the
/// calls in progress.
pub fn stop(d: Box<Diagnostic>, here: Here, trace: impl FnOnce() -> Trace) -> ! {
    // (Already there: a function of the program that `rythme` called stopped,
    // and this is what `told` gave.)
    let there = inside() && FAILURE.with(|f| f.borrow().is_some());
    stop_with(if there { d } else { with_calls(d, trace()) }, here)
}

/// The same, for an error which has its calls.
pub fn stop_with(d: Box<Diagnostic>, here: Here) -> ! {
    if !inside() {
        show(&d);
    }
    FAILURE.with(|f| {
        f.borrow_mut().get_or_insert(d);
    });
    free(here);
    go_on()
}

/// The error with the calls that led to it.
pub fn with_calls(mut d: Box<Diagnostic>, trace: Trace) -> Box<Diagnostic> {
    // (The small expressions of `eval` call nothing: no call of theirs.)
    d.trace.clear();
    trace.calls.into_iter().for_each(|(name, at)| d.push_frame(name, at));
    d
}

fn show(d: &Diagnostic) -> ! {
    io::show_held();
    diagnostic::show(d, diagnostic::use_color());
    if counts() {
        show_count();
    }
    std::process::exit(1)
}
