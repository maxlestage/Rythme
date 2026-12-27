//! What runs Rythme, without its commands: the checker ([`check`], [`types`]), the
//! virtual machine ([`compile`], [`vm`], [`interp`]), the values ([`value`]), the
//! functions of the language ([`builtins`], [`window`], [`tasks`]) and their help
//! ([`help`]). It reads no project, and knows no debugger ([`watcher`]).
//!
//! Programs use it through `rythme`, whose paths are the same (`rythme::interp`...):
//! this crate promises nothing by itself.

#[macro_use]
extern crate rythme_base;
pub(crate) use rythme_base::{diagnostic, io, lang, source, symbol};
pub(crate) use rythme_syntax::{ast, bigint, fix, format_spec, hints, lexer, mistakes, modules, parser, removed, suggest};

pub mod buffer;
pub mod builtins;
pub mod check;
#[cfg(not(target_arch = "wasm32"))]
pub mod commands;
pub mod compile;
pub mod dict;
pub mod folders;
pub mod help;
pub mod interp;
// Helps for a value of the wrong kind, the same before running (`check`) and while running.
pub mod kinds;
pub mod processes;
pub mod sha256;
pub mod tasks;
pub mod types;
pub mod value;
pub mod vm;
pub mod watcher;
pub mod whole;
// Windows: drawings, games and desktop applications (`play`, `app`, `render`).
pub mod window;

/// The version of `rythme` (every part has the same).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
