//! What every part of Rythme uses, and which uses none of them: the languages of the
//! messages ([`lang`], `t!`), the names ([`symbol`]), the files and the places in them
//! ([`source`]), the errors ([`diagnostic`]), and where the output goes ([`io`]).
//!
//! Programs use it through `rythme`, whose paths are the same (`rythme::diagnostic`...):
//! this crate promises nothing by itself.

#[macro_use]
pub mod lang;
pub mod diagnostic;
pub mod io;
pub mod source;
pub mod symbol;
