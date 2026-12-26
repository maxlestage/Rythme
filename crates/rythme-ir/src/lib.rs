//! The two forms of a program between its text and the instructions that run
//! it (docs/architecture/COMPILER.md):
//!
//! - [`hir`]: still a tree, in the words of the language; each name is a
//!   number, and the types that are certain are known;
//! - [`mir`]: blocks of simple instructions and jumps, where each value is
//!   computed at one place (SSA).
//!
//! The way: [`resolve::file`] (names) → [`types::module`] → [`lower::module`]
//! → [`pass::module`]. [`verify`] reads each form again after each step.
//!
//! Nothing runs a program from here yet: `rythme` does not use this crate.

pub mod hir;
pub mod lower;
pub mod mir;
pub mod pass;
pub mod resolve;
pub mod show;
pub mod syntax;
pub mod types;
pub mod verify;

/// What this crate cannot say yet, and where: never something approximate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unsupported(pub &'static str, pub syntax::Span);

/// The HIR of a file that the checker accepted, with its types.
pub fn hir(items: &[syntax::ast::Item], env: &resolve::Env) -> Result<hir::Module, Unsupported> {
    let mut m = resolve::file(items, env)?;
    verify::assert_hir(&m, "resolve");
    types::module(&mut m);
    verify::assert_hir(&m, "types");
    verify::assert_types(&mut m, "types");
    Ok(m)
}

/// The MIR of a file, as it comes from its HIR ([`pass::module`] cleans it).
pub fn mir(m: &hir::Module) -> mir::Module {
    let out = lower::module(m);
    verify::assert_mir(&out, "lower");
    out
}
