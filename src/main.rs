//! The `rythme` command.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use rythme::diagnostic::Diagnostic;
use rythme::diagnostic::Severity;
use rythme::driver::{find_program, find_script, Driver, Shown};
use rythme::interp::Mode;
use rythme::io::RealPath;
use rythme::machine::{self, Format};
use rythme::project::Cmd;
use rythme::value::Value;
use rythme::{help, lang, repl, suggest, t};

/// Deep (non-tail) recursion needs a big stack.
const STACK_SIZE: usize = (1 << 30) + (64 << 20);

fn main() {
    // A program made by `rythme build`: its own executable ends with it. Its
    // arguments are all the program's, never commands of rythme.
    let program = rythme::standalone::find();
    if program.is_none() {
        rythme::builtins::programs::this_is_rythme();
    }
    // A word that is not UTF-8 (a file name made on another system) cannot
    // become a text of Rythme: said plainly, instead of the panic of `env::args`.
    let args: Vec<String> = match std::env::args_os().skip(1).map(|a| a.into_string()).collect::<Result<_, _>>() {
        Ok(args) => args,
        Err(bad) => {
            lang::set(lang::detect());
            let shown = bad.to_string_lossy();
            rythme::io::quit(usage_error(t!(
                "the argument `{shown}` is not valid UTF-8: Rythme reads only names and words written in UTF-8; rename the file, or give the program its input another way",
                "l'argument `{shown}` n'est pas de l'UTF-8 valide : Rythme ne lit que des noms et des mots écrits en UTF-8 ; renommez le fichier, ou donnez son entrée au programme autrement"
            )));
        }
    };
    std::panic::set_hook(Box::new(|info| {
        // Written directly: the hook must never fail, even if the error output is closed.
        let _ = writeln!(
            std::io::stderr(),
            "{}\n{info}",
            t!(
                "Rythme ran into an internal problem. This is a bug in Rythme, not in your program.\nPlease report it, with your program, at https://github.com/maxlestage/Rythme/issues",
                "Rythme a rencontré un problème interne. C'est un bug de Rythme, pas de votre programme.\nMerci de le signaler, avec votre programme, sur https://github.com/maxlestage/Rythme/issues"
            )
        );
    }));
    rythme::io::quit(go(program, args));
}

/// In WebAssembly, there is no other thread, and what runs it gives a small stack: wasmtime,
/// 512 KB of its own. This part of ours (`build.rs`) is used up before.
#[cfg(target_os = "wasi")]
fn go(program: Option<Vec<u8>>, args: Vec<String>) -> i32 {
    rythme::interp::set_stack_budget(256 << 10);
    // The calls of the program do not use this stack: as many as elsewhere.
    rythme::vm::run::set_limits(STACK_SIZE - (128 << 20), usize::MAX);
    start(program.as_deref(), args)
}

#[cfg(not(target_os = "wasi"))]
fn go(program: Option<Vec<u8>>, args: Vec<String>) -> i32 {
    let (thread_args, thread_program) = (args.clone(), program.clone());
    // The windows of `play` and `app` are shown by this first thread (macOS
    // wants them there), while the program runs on the big one.
    let main_thread = rythme::window::claim_main_thread();
    let finished = main_thread.finished();
    let child = std::thread::Builder::new().name("rythme".into()).stack_size(STACK_SIZE).spawn(move || {
        let _finished = finished;
        // Keep a safety margin for the work done between two checks.
        rythme::interp::set_stack_budget(STACK_SIZE - (128 << 20));
        start(thread_program.as_deref(), thread_args)
    });
    match child {
        Ok(handle) => main_thread.serve(handle),
        // No big thread available: run here, with the default (small) budget.
        Err(_) => start(program.as_deref(), args),
    }
}

fn start(program: Option<&[u8]>, args: Vec<String>) -> i32 {
    match program {
        Some(payload) => rythme::standalone::run(payload, args),
        None => cli(args),
    }
}

fn cli(mut args: Vec<String>) -> i32 {
    lang::set(lang::detect());
    // The language asked with `--lang`: the language server keeps it over the editor's.
    let mut chosen = None;
    // Options placed before the command.
    loop {
        match common_option(&mut args, 0, &mut chosen) {
            Ok(true) => {}
            Ok(false) => break,
            Err(code) => return code,
        }
    }
    let Some(cmd) = args.first().cloned() else { return repl::run() };
    let mut rest: Vec<String> = args[1..].to_vec();
    // The same options after the command: `rythme help start --lang fr`.
    if let Err(code) = options_after(&cmd, &mut rest, &mut chosen) {
        return code;
    }
    // `rythme test --help`: the usage of the command.
    if let Some(code) = rythme::cli::command_help(&cmd, &rest) {
        return code;
    }
    // `--format json`, anywhere after these commands.
    let format = match cmd.as_str() {
        "check" | "verifier" | "vérifier" | "verify" | "prouver" | "explain" | "expliquer" | "test" | "tester" => {
            match machine::take_format(&mut rest) {
                Ok(f) => f,
                Err(code) => return code,
            }
        }
        _ => Format::Text,
    };
    match cmd.as_str() {
        "repl" => repl::run(),
        "help" | "aide" | "--help" | "-h" => {
            let mut rest = rest;
            let format = match machine::take_format(&mut rest) {
                Ok(f) => f,
                Err(code) => return code,
            };
            if machine::take_flag(&mut rest, "--llms") {
                rest.insert(0, "llms".into());
            }
            // `rythme help` is short, for a newcomer; `--all` gives every command and topic.
            let all = machine::take_flag(&mut rest, "--all");
            match rest.first().map(String::as_str) {
                // The language for AI assistants, in one text (docs/llms-full.txt).
                Some("llms" | "llms-full" | "llms-full.txt") => {
                    rythme::io::out(&rythme::llms::full());
                    return 0;
                }
                Some("llms.txt") => {
                    rythme::io::out(&rythme::llms::index());
                    return 0;
                }
                _ if format == Format::Json => return machine::help_command(rest.first().map(String::as_str)),
                _ => {}
            }
            match rest.first() {
                None if all => rythme::io::out(&(help::overview() + &rythme::cli::overview_more())),
                None => rythme::io::out(&help::short_overview()),
                Some(name) => match help::topic(name) {
                    Some(text) => rythme::io::out_line(text.trim_end()),
                    None => {
                        rythme::io::err_line(&help::unknown_topic(name));
                        return 2;
                    }
                },
            }
            0
        }
        "explain" | "expliquer" if format == Format::Json => machine::explain_command(rest.first().map(String::as_str)),
        "explain" | "expliquer" => match rest.first() {
            None => {
                rythme::io::out_line(&t!(
                    "usage: rythme explain CODE   (codes: {})",
                    "utilisation : rythme explain CODE   (codes : {})",
                    help::CODES.join(" ")
                ));
                0
            }
            Some(code) => match help::explain(code) {
                Some(text) => {
                    rythme::io::out_line(&text);
                    0
                }
                None => {
                    rythme::io::err_line(&t!(
                        "unknown code `{code}`. Known codes: {}",
                        "code inconnu `{code}`. Codes connus : {}",
                        help::CODES.join(" ")
                    ));
                    2
                }
            },
        },
        "learn" | "apprendre" | "tutorial" | "tutoriel" => {
            let first = rest.first().map_or(Ok(1), |n| n.parse::<usize>());
            match first {
                Ok(n) if (1..=rythme::learn::lessons().len()).contains(&n) => {
                    rythme::learn::learn(n);
                    0
                }
                _ => usage_error(t!("which lesson? Example: rythme learn 3", "quelle leçon ? Exemple : rythme learn 3")),
            }
        }
        "version" | "--version" | "-V" => rythme::cli::version_command(&rest),
        "run" | "lancer" => {
            let (opts, rest) = match run_options(&rest) {
                Ok(found) => found,
                Err(code) => return code,
            };
            if opts.watch && opts.format == Format::Json {
                return usage_error(t!(
                    "`--watch` cannot be used with `--format json`: the program runs again and again",
                    "`--watch` ne s'utilise pas avec `--format json` : le programme est relancé encore et encore"
                ));
            }
            if opts.watch && rest.first().is_some_and(|f| f == "-") {
                return usage_error(t!(
                    "`--watch` needs a file: the standard input cannot change",
                    "`--watch` a besoin d'un fichier : l'entrée standard ne peut pas changer"
                ));
            }
            let run = |file: &str, args: Vec<String>| match opts.format {
                Format::Text if opts.watch => {
                    let seed = opts.seed.map(|n| format!("--seed={n}"));
                    let sandbox = opts.sandbox.then(|| "--sandbox".to_string());
                    rythme::watch::run(file, &seed.into_iter().chain(sandbox).collect::<Vec<_>>(), &args)
                }
                Format::Json => machine::run_command(file, args, opts.seed, opts.sandbox),
                Format::Text => run_file(file, args, opts.seed, opts.sandbox),
            };
            match rest.first() {
                // `rythme run -- ARGS...`: arguments for the program of the project.
                Some(dashes) if dashes == "--" => {
                    in_project(Cmd::Run, |files| run(&files[0], rest[1..].to_vec())).unwrap_or_else(|| {
                        // (A file may have this name.)
                        if find_program(dashes, &[]).is_ok() {
                            return run(dashes, rest[1..].to_vec());
                        }
                        usage_error(t!(
                            "no `rythme.toml` in this folder or above it: `rythme run --` runs the program of a project\nto run a file with arguments: rythme run hello.ry one two",
                            "aucun `rythme.toml` dans ce dossier ni au-dessus : `rythme run --` lance le programme d'un projet\npour lancer un fichier avec des arguments : rythme run bonjour.ry un deux"
                        ))
                    })
                }
                Some(file) if file == "-" && opts.format == Format::Text => {
                    rythme::cli::run_stdin(rest[1..].to_vec(), opts.seed, opts.sandbox)
                }
                Some(file) => run(file, rest[1..].to_vec()),
                None => in_project(Cmd::Run, |files| run(&files[0], Vec::new())).unwrap_or_else(|| {
                    usage_error(t!("which file? Example: rythme run hello.ry", "quel fichier ? Exemple : rythme run bonjour.ry"))
                }),
            }
        }
        "profile" | "profiler" => {
            let (opts, rest) = match run_options(&rest) {
                Ok(found) => found,
                Err(code) => return code,
            };
            let run = |file: &str, args: Vec<String>| rythme::profile::command(file, args, opts.seed, opts.sandbox, opts.format);
            match rest.first() {
                _ if opts.watch => usage_error(t!(
                    "`rythme profile` follows one run of a program: it has no `--watch`",
                    "`rythme profile` suit une exécution d'un programme : il n'a pas de `--watch`"
                )),
                Some(file) => run(file, rest[1..].to_vec()),
                None => in_project(Cmd::Run, |files| run(&files[0], Vec::new())).unwrap_or_else(|| {
                    usage_error(t!("which file? Example: rythme profile hello.ry", "quel fichier ? Exemple : rythme profiler bonjour.ry"))
                }),
            }
        }
        "bench" | "mesurer" => rythme::bench::command(&rest),
        // With no file, at the root of a project: the files of the project with tests.
        "test" | "tester" if format == Format::Json => machine::test_command(&rest),
        "test" | "tester" => rythme::testing::command(&rest),
        "check" | "verifier" | "vérifier" if format == Format::Json => match rest.first() {
            Some(_) => machine::check_command(&rythme::cli::expand_folders(&rest)),
            None => in_project(Cmd::Check, machine::check_command).unwrap_or_else(|| {
                usage_error(t!("which file? Example: rythme check hello.ry", "quel fichier ? Exemple : rythme check bonjour.ry"))
            }),
        },
        "check" | "verifier" | "vérifier" => match rest.first() {
            // Every file is checked, even after one with errors.
            Some(_) => check_files(&rythme::cli::expand_folders(&rest)),
            None => in_project(Cmd::Check, check_files).unwrap_or_else(|| {
                usage_error(t!("which file? Example: rythme check hello.ry", "quel fichier ? Exemple : rythme check bonjour.ry"))
            }),
        },
        "verify" | "prouver" => match rest.first() {
            Some(_) => rythme::verify::command(&rythme::cli::expand_folders(&rest), format),
            None => in_project(Cmd::Check, |files| rythme::verify::command(files, format)).unwrap_or_else(|| {
                usage_error(t!("which file? Example: rythme verify hello.ry", "quel fichier ? Exemple : rythme prouver bonjour.ry"))
            }),
        },
        "fmt" | "format" | "formater" if !has_target(&rest, &[]) => {
            in_project(Cmd::Fmt, |files| rythme::fmt::command(&[rest.clone(), files.to_vec()].concat()))
                .unwrap_or_else(|| rythme::fmt::command(&rest))
        }
        "fmt" | "format" | "formater" => rythme::fmt::command(&rest),
        "doc" | "documenter" if !has_target(&rest, &["-o", "--out", "--sortie"]) => {
            in_project(Cmd::Doc, |files| rythme::doc::command(&[rest.clone(), files.to_vec()].concat()))
                .unwrap_or_else(|| rythme::doc::command(&rest))
        }
        "doc" | "documenter" => rythme::doc::command(&rest),
        "new" | "nouveau" => rythme::project::new_command(&rest),
        "fix" | "corriger" => machine::fix_command(&rest),
        "mcp" => rythme::mcp::run(&rest),
        "install" | "installer" => rythme::project::install_command(&rest),
        "build" | "construire" => rythme::standalone::command(&rest),
        // Packages, from the registry or a package index: rythme help packages.
        "search" | "chercher" | "rechercher" => rythme::packages::search_command(&rest),
        "info" | "infos" => rythme::packages::info_command(&rest),
        "add" | "ajouter" => rythme::packages::add_command(&rest),
        "update" | "mettre-a-jour" | "mettre-à-jour" => rythme::project::update_command(&rest),
        "publish" | "publier" => rythme::packages::publish_command(&rest),
        "targets" | "cibles" => rythme::standalone::targets_command(&rest),
        "audit" | "controler" | "contrôler" => rythme::packages::audit_command(&rest),
        "yank" | "retirer" => rythme::packages::yank_command(&rest),
        "login" => rythme::packages::login_command(&rest),
        "logout" => rythme::packages::logout_command(&rest),
        "exercise" | "exercises" | "exercice" | "exercices" => rythme::exercise::command(&rest),
        "steps" | "etapes" | "étapes" => rythme::steps::command(&rest),
        "lsp" => rythme::lsp::run(&rest, chosen),
        "debug" | "deboguer" | "déboguer" => rythme::debug::term::command(&rest),
        "dap" => rythme::debug::dap::command(&rest),
        "completions" => rythme::cli::completions(&rest),
        "man" => rythme::cli::man(&rest),
        "upgrade" => rythme::cli::upgrade(&rest),
        "-" => rythme::cli::run_stdin(rest, None, false),
        "-e" | "eval" => match rest.first() {
            Some(code) => eval_code(code, rest[1..].to_vec()),
            None => usage_error(t!("which code? Example: rythme -e 'print(1 + 2)'", "quel code ? Exemple : rythme -e 'print(1 + 2)'")),
        },
        _ => {
            if cmd.ends_with(".ry") || Path::new(&cmd).exists() || Path::new(&format!("{cmd}.ry")).is_file() {
                return run_file(&cmd, rest, None, false);
            }
            let commands = [
                "run",
                "check",
                "verify",
                "test",
                "profile",
                "bench",
                "fmt",
                "doc",
                "help",
                "explain",
                "learn",
                "repl",
                "version",
                "lsp",
                "exercise",
                "new",
                "install",
                "build",
                "targets",
                "steps",
                "debug",
                "dap",
                "fix",
                "mcp",
                "search",
                "info",
                "add",
                "update",
                "publish",
                "audit",
                "yank",
                "login",
                "logout",
                "completions",
                "man",
                "upgrade",
            ];
            let mut msg = t!("unknown command or file `{cmd}`", "commande ou fichier inconnu `{cmd}`");
            // The name of this command in other tools (`npm init`, `cargo init`).
            let best = if cmd == "init" { Some("new".to_string()) } else { suggest::closest(&cmd, commands.iter().copied()) };
            if let Some(best) = best {
                msg.push_str(&t!("\ndid you mean `rythme {best}`?", "\nvouliez-vous dire `rythme {best}` ?"));
            }
            msg.push_str(&t!("\nsee `rythme help`", "\nvoir `rythme help`"));
            usage_error(msg)
        }
    }
}

/// Takes the option of every command that is at the place `i` of the words
/// (`--lang fr`, `--lang=fr` or `--no-color`): was there one? `Err` after a
/// reported mistake.
fn common_option(args: &mut Vec<String>, i: usize, chosen: &mut Option<lang::Lang>) -> Result<bool, i32> {
    let Some(first) = args.get(i) else { return Ok(false) };
    if first == "--no-color" {
        std::env::set_var("NO_COLOR", "1");
        args.remove(i);
        return Ok(true);
    }
    let (value, used) = match first.strip_prefix("--lang=") {
        Some(v) => (Some(v.to_string()), 1),
        None if first == "--lang" => (args.get(i + 1).cloned(), 2),
        None => return Ok(false),
    };
    let Some(l) = value.as_deref().and_then(lang::parse) else {
        let what = match value {
            Some(v) => t!("unknown language `{v}`", "langue inconnue `{v}`"),
            None => t!("`--lang` needs a language", "`--lang` attend une langue"),
        };
        let codes = lang::codes();
        return Err(usage_error(t!(
            "{what}: write `--lang` and one of {codes}, like `rythme --lang fr hello.ry`",
            "{what} : écrivez `--lang` et l'une de {codes}, comme `rythme --lang fr bonjour.ry`"
        )));
    };
    lang::set(l);
    *chosen = Some(l);
    args.drain(i..(i + used).min(args.len()));
    Ok(true)
}

/// Takes the options of every command written after it. The words that
/// belong to a program stay its own: those after its file, or after `--`.
fn options_after(cmd: &str, rest: &mut Vec<String>, chosen: &mut Option<lang::Lang>) -> Result<(), i32> {
    let before_file = match cmd {
        "run" | "lancer" | "profile" | "profiler" | "debug" | "deboguer" | "déboguer" | "-e" | "eval" => true,
        // The language server reads its own options.
        "lsp" => return Ok(()),
        _ if rythme::cli::is_command(cmd) => false,
        // A program: `rythme hello.ry --lang fr`.
        _ => return Ok(()),
    };
    let mut i = 0;
    while i < rest.len() && rest[i] != "--" {
        if common_option(rest, i, chosen)? {
            continue;
        }
        match rest[i].as_str() {
            "--seed" | "--graine" | "--format" if before_file => i += 2,
            word if before_file && (word == "-" || !word.starts_with('-') || matches!(cmd, "-e" | "eval")) => break,
            _ => i += 1,
        }
    }
    Ok(())
}

/// Runs `f` on the files a command takes at the root of a project, when the
/// current folder is in one (`rythme run` runs its program).
fn in_project(cmd: Cmd, f: impl FnOnce(&[String]) -> i32) -> Option<i32> {
    match rythme::project::targets(cmd)? {
        Ok(files) => Some(f(&files)),
        Err(()) => Some(1),
    }
}

/// Is a file or a folder given to the command (not only options)? `valued`
/// are the options followed by a value.
fn has_target(args: &[String], valued: &[&str]) -> bool {
    let mut skip = false;
    for a in args {
        if std::mem::take(&mut skip) {
            continue;
        }
        if valued.contains(&a.as_str()) {
            skip = true;
        } else if a == "-" || !a.starts_with('-') {
            return true;
        }
    }
    false
}

fn usage_error(msg: String) -> i32 {
    rythme::io::err_line(&msg);
    2
}

/// `rythme run --seed N file.ry`: the seed of `random` and `shuffle`, given
/// before the file (what follows the file is for the program), and the other words.
fn run_seed(args: &[String]) -> Result<(Option<i64>, &[String]), i32> {
    let (value, used) = match args.first().map(String::as_str) {
        Some("--seed" | "--graine") => (args.get(1).map(String::as_str), 2),
        Some(first) => match first.strip_prefix("--seed=").or_else(|| first.strip_prefix("--graine=")) {
            Some(v) => (Some(v), 1),
            None => return Ok((None, args)),
        },
        None => return Ok((None, args)),
    };
    match value.map(|v| (v, v.parse::<i64>())) {
        Some((_, Ok(n))) => Ok((Some(n), &args[used.min(args.len())..])),
        Some((v, Err(_))) => Err(usage_error(t!(
            "the seed must be a whole number, like `rythme run --seed 42 game.ry`, not `{v}`",
            "la graine doit être un nombre entier, comme `rythme run --seed 42 jeu.ry`, pas `{v}`"
        ))),
        None => Err(usage_error(t!(
            "`--seed` needs a whole number, like `rythme run --seed 42 game.ry`",
            "`--seed` attend un nombre entier, comme `rythme run --seed 42 jeu.ry`"
        ))),
    }
}

/// The options of `rythme run`, written before the file.
struct RunOptions {
    seed: Option<i64>,
    format: Format,
    /// `--sandbox`: no files, folders or environment variables (for tools).
    sandbox: bool,
    /// `--watch`: again when a file changes.
    watch: bool,
}

/// `rythme run [--seed N] [--format json] [--sandbox] [--watch] file.ry
/// ARGS...`: the options before the file, in any order, and the other words.
fn run_options(args: &[String]) -> Result<(RunOptions, &[String]), i32> {
    let mut opts = RunOptions { seed: None, format: Format::Text, sandbox: false, watch: false };
    let mut rest = args;
    loop {
        match rest.first().map(String::as_str) {
            Some("--sandbox") => {
                opts.sandbox = true;
                rest = &rest[1..];
            }
            Some("--watch" | "--surveiller" | "-w") => {
                opts.watch = true;
                rest = &rest[1..];
            }
            Some(first) if first == "--format" || first.starts_with("--format=") => {
                let used = if first == "--format" { 2 } else { 1 };
                let mut words = rest[..used.min(rest.len())].to_vec();
                opts.format = machine::take_format(&mut words)?;
                rest = &rest[used.min(rest.len())..];
            }
            _ => {
                let (seed, after) = run_seed(rest)?;
                if after.len() == rest.len() {
                    return Ok((opts, rest));
                }
                opts.seed = seed;
                rest = after;
            }
        }
    }
}

fn run_file(name: &str, script_args: Vec<String>, seed: Option<i64>, sandbox: bool) -> i32 {
    let mut driver = Driver::new();
    driver.interp.sandboxed |= sandbox;
    if let Some(seed) = seed {
        driver.interp.seed_random(seed);
    }
    let path = match find_program(name, &script_args) {
        Ok(p) => p,
        Err(d) => {
            driver.report(&d);
            return 1;
        }
    };
    if path.extension().and_then(|e| e.to_str()) != Some("ry") {
        driver.report(&Diagnostic::warning(
            "",
            t!("Rythme files usually end with `.ry` ({})", "les fichiers Rythme finissent d'habitude par `.ry` ({})", path.display()),
        ));
    }
    driver.interp.script_args = script_args;
    driver.hold_warnings = true;
    let Some(module) = driver.load_file(&path) else { return 1 };
    let code = i32::from(driver.execute(&module, Mode::Run).is_err());
    rythme::io::show_held();
    code
}

/// Checks every file, even after one with errors. A problem of a file that
/// others use is shown once, and counted for that file.
fn check_files(files: &[String]) -> i32 {
    let mut shown = Shown::new();
    let named = |f: &String| find_script(f).ok().and_then(|p| Some((p.real().ok()?, p.display().to_string())));
    let checked: HashMap<PathBuf, String> = files.iter().filter_map(named).collect();
    files.iter().map(|file| check_file(file, &checked, &mut shown)).fold(0, i32::max)
}

fn check_file(name: &str, checked: &HashMap<PathBuf, String>, already: &mut Shown) -> i32 {
    let mut driver = Driver::new();
    let path = match find_script(name) {
        Ok(p) => p,
        Err(d) => {
            driver.report(&d);
            return 1;
        }
    };
    driver.shown = Some(std::mem::take(already));
    let ok = driver.load_file(&path).is_some();
    *already = driver.shown.take().unwrap_or_default();
    let shown = path.display();
    // The problems of the other files of the command have their own line, and
    // those already shown for a file before were counted there.
    let own = path.real().unwrap_or_else(|_| path.clone());
    let elsewhere = |severity: Severity| {
        let of = driver.found.iter().filter(move |f| f.severity == severity && f.path != own);
        of.filter_map(|f| checked.get(&f.path).cloned().or_else(|| f.again.then(|| f.file.to_string()))).collect::<Vec<_>>()
    };
    if ok {
        let n = driver.warnings - elsewhere(Severity::Warning).len();
        if n == 0 {
            rythme::io::out_line(&t!("✓ {shown}: no problems found", "✓ {shown} : aucun problème trouvé"));
        } else {
            rythme::io::out_line(&t!("✓ {shown}: no errors, {n} warning(s)", "✓ {shown} : aucune erreur, {n} avertissement(s)"));
        }
        0
    } else {
        let others = elsewhere(Severity::Error);
        let n = driver.errors - others.len();
        match others.first() {
            Some(other) if n == 0 => {
                rythme::io::out_line(&t!("✗ {shown}: uses {other}, which has errors", "✗ {shown} : utilise {other}, qui a des erreurs"));
            }
            _ => rythme::io::out_line(&t!("✗ {shown}: {n} error(s)", "✗ {shown} : {n} erreur(s)")),
        }
        1
    }
}

fn eval_code(code: &str, script_args: Vec<String>) -> i32 {
    let mut driver = Driver::new();
    driver.interp.script_args = script_args;
    driver.hold_warnings = true;
    let cwd = std::env::current_dir().unwrap_or_default();
    let Some(module) = driver.load_source("<code>", code, None, &cwd) else { return 1 };
    let result = driver.execute(&module, Mode::Run);
    rythme::io::show_held();
    match result {
        Ok(Some(v)) => {
            if !matches!(v, Value::Unit) {
                rythme::io::out_line(&v.repr());
            }
            0
        }
        Ok(None) => 0,
        Err(_) => 1,
    }
}
