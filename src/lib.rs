//! Rythme: a simple programming language, with help
//! everywhere. This crate contains the whole interpreter, except two parts with
//! the same paths here: its base (languages, names, sources, messages, output), in
//! `rythme-base`, and its syntax (lexer, parser, tree, formatter, fixes), in `rythme-syntax`.
//!
//! The pipeline: [`lexer`] → [`parser`] → [`check`] → [`compile`] →
//! [`vm`] (run by [`interp`]), driven by [`driver`]. Every message exists in English,
//! French and the languages of `macros/i18n/` ([`lang`]).

#[macro_use]
extern crate rythme_base;
pub use rythme_base::{diagnostic, io, lang, source, symbol, t};
pub(crate) use rythme_syntax::format_spec;
pub use rythme_syntax::{ast, bigint, fix, format, hints, lexer, mistakes, modules, names, parser, removed, suggest};

pub mod buffer;
pub mod builtins;
pub mod check;
// The polish of the command: --help of each command, completions, manual page...
#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
#[cfg(not(target_arch = "wasm32"))]
mod commands;
pub mod compile;
pub mod debug;
pub mod dict;
pub mod doc;
pub mod driver;
pub mod exercise;
// The command `rythme fmt`.
pub mod fmt;
mod folders;
pub mod help;
// The package index: finding and sharing packages by name (`rythme search`, `add`, `publish`).
pub mod index;
pub mod interp;
// Helps for a value of the wrong kind, the same before running (`check`) and while running.
pub mod javascript;
pub mod kinds;
// The course reads the terminal, line by line, as the interactive mode does.
#[cfg(not(target_arch = "wasm32"))]
pub mod learn;
pub mod llms;
// Output for programs (`--format json`) and `rythme fix`, written with the JSON of the language server.
#[cfg(not(target_arch = "wasm32"))]
pub mod machine;
pub mod manifest;
// The server of the Model Context Protocol, for AI assistants (on the standard input and output).
#[cfg(not(target_arch = "wasm32"))]
pub mod mcp;
// The language server talks on the standard input and output; the web playground has none.
#[cfg(not(target_arch = "wasm32"))]
pub mod lsp;
// The commands of the package index, with their `--format json`.
#[cfg(not(target_arch = "wasm32"))]
pub mod packages;
mod processes;
pub mod project;
// The registry of packages: `rythme search`, `add`, `install`, `publish` and `yank` through its API, with curl and tar.
pub mod registry;
#[cfg(not(target_arch = "wasm32"))]
pub mod repl;
pub mod semver;
pub mod sha256;
// `rythme build`: a program and the files it uses, at the end of a copy of `rythme`.
pub mod standalone;
pub mod steps;
pub mod tasks;
pub mod testing;
pub mod tools;
pub mod types;
pub mod value;
pub mod vm;
pub mod watch;
pub mod watcher;
pub mod whole;
// Windows: drawings, games and desktop applications (`play`, `app`, `render`).
pub mod window;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
