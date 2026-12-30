//! Machine code for Rythme programs (`docs/architecture/NATIVE.md`): the MIR
//! of `rythme-ir` becomes an object file, which `link.rs` puts
//! together with the runtime (`runtime/`).
//!
//! The way: [`program::load`], with [`functions`] (no function value is left) → [`facts::find`] (what is supported, which
//! values have a certain kind) → [`counts`] (who frees what) → [`Backend`] →
//! [`link::program`]. What is not supported yet is refused ([`NotYet`]),
//! before any file is written: never an answer that differs from `rythme`.

#[path = "../runtime/src/abi.rs"]
pub mod abi;
pub mod counts;
pub mod cranelift;
pub mod facts;
pub mod functions;
mod inline;
pub mod kinds;
pub mod link;
#[path = "../../rythme-ir/examples/load/mod.rs"]
mod load;
pub mod program;
mod ways;

pub use program::Program;
use rythme::t;
use rythme_ir::syntax::Span;

/// What makes code from a verified MIR. No type of Cranelift gets out of it.
pub trait Backend {
    /// An object file for `target`, to be linked with the runtime.
    fn object(&self, program: &Program, target: &Target, options: Options) -> Result<Vec<u8>, Refused>;
}

/// The system and the processor, as Rust names them: `x86_64-unknown-linux-gnu`.
pub struct Target(pub String);

#[derive(Clone, Copy)]
pub struct Options {
    pub optimize: bool,
    /// The runtime is a program for Windows: how its functions are called, and
    /// a stack that grows one page at a time.
    pub windows: bool,
}

/// What this backend cannot translate yet, and where: the program still runs
/// with `rythme`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotYet {
    pub what: String,
    pub span: Span,
}

/// Why there is no object file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    NotYet(NotYet),
    /// Not a target of this backend.
    Target(String),
}

impl From<NotYet> for Refused {
    fn from(n: NotYet) -> Refused {
        Refused::NotYet(n)
    }
}

impl std::fmt::Display for NotYet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let (at, what) = (rythme_ir::syntax::source::location(self.span), &self.what);
        f.write_str(&t!("{at}: not supported in machine code yet: {what}", "{at} : pas encore possible en code machine : {what}"))
    }
}
