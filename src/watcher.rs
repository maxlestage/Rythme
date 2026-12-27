//! What follows a program call by call: the interpreter tells a [`Watcher`]
//! where it is, and does not know who listens (the debugger, `debug`).
//!
//! It costs (almost) nothing when nobody watches: see `debug`.

use std::any::Any;
use std::rc::Rc;

use crate::compile::StopInfo;
use crate::diagnostic::{Diagnostic, Fallible};
use crate::interp::Interp;
use crate::source::Span;
use crate::value::Value;

/// Each function gets the interpreter without its watcher: the code that a
/// watcher runs itself is not watched.
pub trait Watcher: Any {
    /// A loop goes round.
    fn turn(&mut self);
    /// A place where the program may pause: `at`, with the names of `info`,
    /// in the frame starting at `base`.
    fn stop(&mut self, it: &mut Interp, at: Span, info: &Rc<StopInfo>, base: usize);
    /// A call starts: `f` (or its sibling `member`), with its `argc` arguments
    /// from `base` on.
    fn call(&mut self, it: &mut Interp, f: &Value, member: Option<u32>, base: usize, argc: usize, span: Span) -> Fallible<()>;
    /// A call gives its result (or an error).
    fn returned(&mut self, it: &mut Interp, r: Fallible<Value>) -> Fallible<Value>;
    /// An error stops the program.
    fn error(&mut self, it: &mut Interp, d: Box<Diagnostic>) -> Box<Diagnostic>;
}
