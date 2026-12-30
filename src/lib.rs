//! Rythme: a simple programming language, with help
//! everywhere. This crate contains the commands (projects, packages, tests, debugger,
//! editors...), and gives every path of its three parts: the base (languages, names,
//! sources, messages, output) of `rythme-base`, the syntax (lexer, parser, tree,
//! formatter, fixes) of `rythme-syntax`, and what runs the programs (checker, virtual
//! machine, functions, help) of `rythme-vm`.
//!
//! The pipeline: [`lexer`] → [`parser`] → [`check`] → [`compile`] →
//! [`vm`] (run by [`interp`]), driven by [`driver`]. Every message exists in English,
//! French and the languages of `macros/i18n/` ([`lang`]).

#[macro_use]
extern crate rythme_base;
pub use rythme_base::{diagnostic, io, lang, source, symbol, t};
pub use rythme_syntax::{ast, bigint, fix, format, hints, lexer, mistakes, modules, names, parser, removed, suggest};
#[cfg(not(target_os = "unknown"))]
pub(crate) use rythme_vm::commands;
pub use rythme_vm::{
    buffer, builtins, check, compile, dict, help, interp, kinds, sha256, tasks, types, value, vm, watcher, whole, window, VERSION,
};
pub(crate) use rythme_vm::{folders, processes};

// The polish of the command: --help of each command, completions, manual page...
#[cfg(not(target_os = "unknown"))]
pub mod cli;
pub mod debug;
pub mod doc;
pub mod driver;
pub mod exercise;
// The command `rythme fmt`.
pub mod fmt;
// The package index: finding and sharing packages by name (`rythme search`, `add`, `publish`).
pub mod index;
pub mod javascript;
// The course reads the terminal, line by line, as the interactive mode does.
#[cfg(not(target_os = "unknown"))]
pub mod learn;
pub mod llms;
// Output for programs (`--format json`) and `rythme fix`, written with the JSON of the language server.
#[cfg(not(target_os = "unknown"))]
pub mod machine;
pub mod manifest;
// The server of the Model Context Protocol, for AI assistants (on the standard input and output).
#[cfg(not(target_os = "unknown"))]
pub mod mcp;
// The language server talks on the standard input and output; the web playground has none.
#[cfg(not(target_os = "unknown"))]
pub mod lsp;
// The commands of the package index, with their `--format json`.
#[cfg(not(target_os = "unknown"))]
pub mod packages;
// `rythme bench`: how long programs take.
#[cfg(not(target_os = "unknown"))]
pub mod bench;
// `rythme build --native`: a program of machine code.
pub mod native;
// `rythme profile`: where a program spends its time.
#[cfg(not(target_os = "unknown"))]
pub mod profile;
pub mod project;
// The registry of packages: `rythme search`, `add`, `install`, `publish` and `yank` through its API, with curl and tar.
pub mod registry;
#[cfg(not(target_os = "unknown"))]
pub mod repl;
pub mod semver;
// The signature of packages (a page installs none).
#[cfg_attr(target_os = "unknown", path = "signing_none.rs")]
pub mod signing;
// `rythme build`: a program and the files it uses, at the end of a copy of `rythme`.
pub mod standalone;
pub mod steps;
pub mod testing;
pub mod tools;
// `rythme verify`: which promises of a program are proved, with its `--format json`.
#[cfg(not(target_os = "unknown"))]
pub mod verify;
pub mod watch;
