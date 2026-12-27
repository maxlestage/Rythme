//! The syntax of Rythme, without running anything: from the text to the words
//! ([`lexer`]), to the syntax tree ([`parser`], [`ast`]), and back to a well laid
//! out text ([`format`]); the helps for what does not read ([`mistakes`],
//! [`hints`], [`suggest`]) and the corrections of `rythme fix` ([`fix`]).
//!
//! Programs use it through `rythme`, whose paths are the same (`rythme::parser`...):
//! this crate promises nothing by itself.

#[macro_use]
extern crate rythme_base;
pub(crate) use rythme_base::{diagnostic, source, symbol};

pub mod ast;
pub mod bigint;
pub mod fix;
pub mod format;
pub mod format_spec;
pub mod hints;
pub mod lexer;
pub mod mistakes;
pub mod modules;
pub mod names;
pub mod parser;
pub mod removed;
pub mod suggest;
