# AGENTS.md: working on Rythme with an AI coding agent

Instructions for AI coding agents that change this repository: the Rust implementation of the Rythme language,
its tools, editors and website. People: [CONTRIBUTING.md](CONTRIBUTING.md)
says the same at length. To *write Rythme programs* instead, read
[`docs/llms-full.txt`](docs/llms-full.txt) (`rythme help llms`).

## What Rythme is

A small language with help everywhere: simpler than
Python, one way to write each thing, safe like Rust (no null, no exceptions, functions that never change what they are given), with
Rust-style diagnostics that have a stable code (`E001`...`E029`,
`W001`...`W014`) explained by `rythme explain CODE`. Version 5.x has a
[stability promise](README.md#stability-promise): add, never break. It is for
scripts, files, data and tools, and works with programs in other languages
(`run`, `ask`), not only for the web.

## Build and test

```sh
cargo build                                   # target/debug/rythme
cargo test                                    # every test (runs the real binary)
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Before you finish, everything CI runs must pass:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test && cargo test --release
(cd playground && cargo build --release)      # the interpreter in WebAssembly
./build-site.sh && (cd site && cargo test)    # the website and its playground
(cd editors/vscode && npm ci && npm run check)            # after cargo build
(cd editors/tree-sitter-rythme && npm ci && npm test)     # if the syntax changed
```

Useful targeted runs: `cargo test --test checker`, `--test lsp`,
`--test i18n`, `--test manual`, `--test machine`, `--test llms`. After a
change to the lexer, parser or interpreter, a longer fuzzing session:
`RYTHME_FUZZ_CASES=1000000 cargo test --release --test fuzz -- --ignored`.
After a change to the interpreter: `bench/run.sh` before and after.

## Where things are

| Path | What |
|---|---|
| `crates/rythme-syntax/src/lexer.rs` → `parser.rs` (there) → `crates/rythme-vm/src/check.rs` (+ `types.rs`, `check/`) → `compile.rs` → `interp.rs` | the pipeline; `src/driver.rs` loads files, checks, runs, tests |
| `crates/rythme-base/src/diagnostic.rs` | diagnostics (`Diagnostic`, `Fix`) and their Rust-style rendering |
| `crates/rythme-syntax/src/fix.rs`, `src/machine.rs` | fixes (`rythme fix`) and `--format json` |
| `crates/rythme-vm/src/help.rs` | help topics, keyword docs, every code's explanation (`CODES`, `explain`) |
| `crates/rythme-vm/src/builtins.rs`, `crates/rythme-vm/src/builtins/` | the standard library (`BUILTINS`: signature, docs, example) |
| `builtins/programs.rs`, `processes.rs` (there), `src/watch.rs` | other programs (`run`, `ask`), stopping what Rythme started, `rythme run --watch` |
| `crates/rythme-syntax/src/suggest.rs` | "did you mean", names and keywords from other languages |
| `crates/rythme-base/src/lang.rs`, `macros/i18n/*.rs` | languages: `t!(en, fr)` plus a catalog per other language |
| `src/lsp/` | the language server; `src/debug/` the debugger (terminal and DAP) |
| `src/mcp.rs` | `rythme mcp`, the Model Context Protocol server for AI assistants |
| `src/llms.rs` | generates `docs/llms.txt` and `docs/llms-full.txt` |
| `src/fmt.rs` (the formatter: `crates/rythme-syntax/src/format.rs`), `doc.rs`, `steps.rs`, `testing.rs`, `project.rs`, `exercise.rs` | `fmt`, `doc`, `steps`, `test`, `new`/`install`/`update`, `exercise` |
| `src/registry.rs`, `src/packages.rs`, `src/index.rs` (+ `semver.rs`) | packages: the registry (its client; the server is `registry/`), `search`, `info`, `add`, `publish`, `yank`, `login`; a git index when a project chooses one |
| `crates/rythme-ir` | the forms of the compiler to come (HIR, MIR), their verifier and passes; `rythme` does not use it yet (`docs/architecture/COMPILER.md`); test with `cargo test -p rythme-ir` |
| `crates/rythme-native` | machine code (`rythme build --native`), with Cranelift, in a workspace of its own; `rythme` does not use it (`docs/architecture/NATIVE.md`); test with `cargo test --release` in this folder, after `cargo build --release` at the root |
| `docs/reference.md`, `docs/reference.fr.md` | the manual (EN and FR); samples are run by `tests/manual.rs` |
| `tests/` | integration tests; `tests/common/mod.rs` runs the binary |
| `editors/` | VS Code, Tree-sitter, Zed, Helix |
| `playground/`, `site/` | the WebAssembly playground and the website |
| `embed/` | Rythme inside an application (`docs/embed.md`): the C interface, `android/`, `swift/`; test with `embed/test.sh` |

## Conventions

- **Every user-facing text in eight languages.** Write
  `t!("English {x}", "Français {x}")` at the call (or `lang::pick(en fr)` for
  fixed texts), then add the translation of the English text to each catalog
  `macros/i18n/{es,de,pt,zh,it,ja}.rs`. `tests/i18n.rs` fails on a missing or stale
  entry; `RYTHME_I18N_MISSING=missing.rs cargo test --test i18n` writes the
  missing ones with the French text as a guide. Changing an English text
  means changing its key in every catalog.
- **Messages help.** A diagnostic says where (a span), what (the message)
  and how to fix it (a `help` with code; a `Fix` when the change is certain).
  A new code needs an explanation in `help::explain`, an entry in
  `help::CODES` and its translations.
- **The checker has zero false positives.** When it is not sure, it says
  nothing: a correct program is never rejected.
- **Stability (5.x).** No change of behavior or of existing output; only new
  commands, options, functions, fields of the JSON output (version 1) and
  messages. No new keyword or syntax unless nothing simpler works.
- **No new dependencies** unless clearly justified (the interpreter depends
  only on `rythme-macros` and `rustyline`, and on `minifb` for the windows of
  `play` and `app`, behind the Cargo feature `window`).
- **Everything that should know about a change does:** interpreter, checker,
  formatter, language server, `rythme help`, the VS Code and Tree-sitter
  grammars and the lists of built-ins of the site and the playground (tests
  check they match `BUILTINS`), the manual in English and French, README
  tables, `docs/llms-full.txt` (regenerate with
  `cargo run -- help llms > docs/llms-full.txt`), CHANGELOG `[Unreleased]`.
- Style: `rustfmt.toml` (long lines); comments explain why, in plain English.

## Commits

Small, focused commits with a message that says what and why. Do not tag
versions: the owner does.
