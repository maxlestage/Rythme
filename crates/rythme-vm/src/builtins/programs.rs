//! Other programs: `run(command options)` starts one and gives what it
//! wrote, `ask(command value options)` sends it a value as JSON and reads the
//! JSON it answers. A script in another language is named by its file
//! (`run("mean.py")`): the program of its language runs it.
//!
//! No shell is ever used: `|`, `>`, `*` or `$HOME` are plain text, so a text
//! that comes from somewhere else cannot start anything. [`shell_word`] finds
//! the ones written by someone who expects a shell.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use super::*;
use crate::processes;

/// The longest part of an output shown in an `Err`, in characters.
const SHOWN: usize = 2000;

/// The `rythme` command that runs this program, for the files `.ry`: set by
/// the command itself. A program made by `rythme build`, or a host that
/// embeds the language, is not one.
static RYTHME: OnceLock<PathBuf> = OnceLock::new();

/// The options of a function that has some: where the record is among its
/// arguments, and their names.
pub fn options(f: &str) -> Option<(usize, &'static [&'static str])> {
    Some(match f {
        "run" => (1, &["input", "folder", "env", "seconds", "live"]),
        "ask" => (2, &["folder", "env", "seconds"]),
        "http_request" => (2, &["headers", "body"]),
        _ => return None,
    })
}

/// Tells `run("other.ry")` which program runs a Rythme file: this one.
pub fn this_is_rythme() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = RYTHME.set(exe);
    }
}

pub(super) fn run(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let words = words_of(&a[0], "run", span)?;
    let options = options_of(a, "run", span)?;
    if let Some(e) = no_programs(it, "run") {
        return Ok(e);
    }
    let done = words.and_then(|w| start(&w, &options, options.input.as_bytes()));
    crate::tasks::go_on(span)?;
    Ok(match done {
        Ok(text) => it.ok(text_value(text)),
        Err(e) => it.err(text_value(e)),
    })
}

pub(super) fn ask(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let words = words_of(&a[0], "ask", span)?;
    let options = options_of(a, "ask", span)?;
    let Value::Text(question) = to_json(it, &a[1..2], span)? else { return Ok(Value::Unit) };
    if let Some(e) = no_programs(it, "ask") {
        return Ok(e);
    }
    // (With a line break, for the programs that read one line.)
    let question = format!("{question}\n");
    let answer = words.and_then(|w| Ok((start(&w, &options, question.as_bytes())?, w)));
    crate::tasks::go_on(span)?;
    let (text, words) = match answer {
        Ok(found) => found,
        Err(e) => return Ok(it.err(text_value(e))),
    };
    let name = words.name();
    if text.trim().is_empty() {
        return Ok(it.err(text_value(t!(
            "`{name}` answered nothing: it must print one value in JSON",
            "`{name}` n'a rien répondu : il doit afficher une valeur en JSON"
        ))));
    }
    let read = parse_json(it, &[text_value(text.as_str())], span)?;
    let Value::Variant(v) = &read else { return Ok(read) };
    if option_or_result(it, &read, "ask", span)? == Wrap::Ok {
        return Ok(read);
    }
    let why = v.fields.first().map(Value::display).unwrap_or_default();
    let got = start_of(&text);
    Ok(it.err(text_value(t!(
        "`{name}` did not answer in JSON: {why}\nit printed: {got}",
        "`{name}` n'a pas répondu en JSON : {why}\nil a affiché : {got}"
    ))))
}

/// In the browser or in the sandbox, the error of `f`.
fn no_programs(it: &mut Interp, f: &str) -> Option<Value> {
    let msg = if cfg!(target_os = "wasi") {
        super::terminal::wasi(f)
    } else if cfg!(target_arch = "wasm32") {
        t!(
            "`{f}` is not available in the browser: a program here cannot start another one. Run it on your computer: rythme file.ry",
            "`{f}` n'est pas disponible dans le navigateur : ici, un programme ne peut pas en lancer un autre. Lancez-le sur votre ordinateur : rythme fichier.ry"
        )
    } else if it.sandboxed {
        t!(
            "`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot start another one. Run it yourself: rythme file.ry",
            "`{f}` n'est pas disponible dans le bac à sable : un programme lancé par un outil (`--sandbox`) ne peut pas en lancer un autre. Lancez-le vous-même : rythme fichier.ry"
        )
    } else {
        return None;
    };
    Some(it.err(text_value(msg)))
}

// ----- the command --------------------------------------------------------------

/// The words of a command: the program, then its arguments.
struct Words {
    /// The function that runs it: `run`, `ask`.
    f: String,
    words: Vec<String>,
    /// The command as a text, with a word that only a shell understands.
    shell: Option<(String, String)>,
}

impl Words {
    fn name(&self) -> &str {
        &self.words[0]
    }
}

/// The command given: a list, or a text cut at its spaces. `Ok(Err(...))`
/// for one that no program can receive.
fn words_of(v: &Value, f: &str, span: Span) -> Fallible<Result<Words, String>> {
    let command = match v {
        Value::Text(s) => match cut(s) {
            None => {
                return Ok(Err(t!("a quote is never closed in the command: {s}", "un guillemet n'est jamais fermé dans la commande : {s}")))
            }
            Some(cut) => {
                let shell = cut.iter().find(|w| w.shell != Shell::No).map(|w| (w.text.clone(), s.to_string()));
                Words { words: cut.into_iter().map(|w| w.text).collect(), shell, f: f.into() }
            }
        },
        Value::List(l) => {
            let mut words = Vec::with_capacity(l.len());
            for v in l.iter() {
                words.push(plain_text(v).ok_or_else(|| {
                    Diagnostic::error(
                        "E005",
                        t!(
                            "`{f}`: the command is a list of texts, but it holds {}",
                            "`{f}` : la commande est une liste de textes, mais elle contient {}",
                            v.describe()
                        ),
                    )
                    .at(span)
                    .help(t!(
                        "the program, then each of its arguments: [\"git\" \"log\" \"-3\"]",
                        "le programme, puis chacun de ses arguments : [\"git\" \"log\" \"-3\"]"
                    ))
                    .boxed()
                })?);
            }
            Words { words, shell: None, f: f.into() }
        }
        v => {
            let got = v.describe();
            return Err(Diagnostic::error(
                "E005",
                t!(
                    "`{f}` needs a command, a text or a list of texts, not {got}",
                    "`{f}` a besoin d'une commande, un texte ou une liste de textes, pas {got}"
                ),
            )
            .at(span)
            .help(t!(
                "for example: `{f}(\"git log -3\")` or `{f}([\"git\" \"log\" \"-3\"])`",
                "par exemple : `{f}(\"git log -3\")` ou `{f}([\"git\" \"log\" \"-3\"])`"
            ))
            .boxed());
        }
    };
    if command.words.first().is_none_or(String::is_empty) {
        return Ok(Err(t!(
            "the command is empty: it starts with the name of a program",
            "la commande est vide : elle commence par le nom d'un programme"
        )));
    }
    if command.words.iter().any(|w| w.contains('\0')) {
        return Ok(Err(t!("a command cannot hold the character number 0", "une commande ne peut pas contenir le caractère numéro 0")));
    }
    Ok(Ok(command))
}

/// A text, or a number as `print` shows it.
fn plain_text(v: &Value) -> Option<String> {
    match v {
        Value::Text(s) => Some(s.to_string()),
        Value::Int(_) | Value::Big(_) | Value::Float(_) => Some(v.display()),
        _ => None,
    }
}

/// Would a shell do something with this word?
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shell {
    No,
    /// `*.txt`, `~/notes`: often written for the program itself.
    Perhaps,
    /// `|`, `> out.txt`, `$HOME`.
    Surely,
}

#[derive(Debug)]
struct Word {
    text: String,
    shell: Shell,
}

/// The words of a command written as a text: cut at the spaces, but not
/// between quotes, simple or double. (`\` is plain text: `C:\tools`.) `None`
/// when a quote is not closed.
fn cut(command: &str) -> Option<Vec<Word>> {
    let mut words = Vec::new();
    // The word being read, and its characters outside of quotes.
    let mut word: Option<(String, String)> = None;
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            words.extend(word.take().map(|(text, bare)| Word { shell: shell_use(&bare, bare == text), text }));
            continue;
        }
        let (text, bare) = word.get_or_insert_default();
        if c == '"' || c == '\'' {
            loop {
                match chars.next()? {
                    q if q == c => break,
                    q => text.push(q),
                }
            }
        } else {
            text.push(c);
            bare.push(c);
        }
    }
    words.extend(word.map(|(text, bare)| Word { shell: shell_use(&bare, bare == text), text }));
    Some(words)
}

/// `bare`: the part of a word outside of quotes (`whole`: all of it).
fn shell_use(bare: &str, whole: bool) -> Shell {
    let operator = matches!(bare, "|" | "||" | "&&" | "&" | ";" | "|&") || bare.starts_with(['>', '<']);
    let redirects = ["1>", "2>", "&>"].iter().any(|r| bare.starts_with(r));
    let after_dollar = |c: char| c.is_ascii_alphabetic() || matches!(c, '_' | '{' | '(');
    if whole && operator || redirects || bare.split('$').skip(1).any(|rest| rest.starts_with(after_dollar)) || bare.contains('`') {
        return Shell::Surely;
    }
    if (bare.contains('*') && !bare.contains("://")) || bare.starts_with("~/") || (bare.len() > 1 && bare.ends_with(';')) {
        return Shell::Perhaps;
    }
    Shell::No
}

/// The word of a command written as a text that only a shell understands
/// (`|`, `>`, `$HOME`...), for the checker, and its help.
pub fn shell_word(f: &str, command: &str) -> Option<(String, String)> {
    let word = cut(command)?.into_iter().find(|w| w.shell == Shell::Surely)?.text;
    let help = shell_help(f, &word, command);
    Some((word, help))
}

/// The help for a command with a word that only a shell understands: the
/// same, given to a shell (`run(["sh" "-c" "ls | wc -l"])`).
fn shell_help(f: &str, word: &str, command: &str) -> String {
    let start = if cfg!(windows) { "\"cmd\" \"/c\"" } else { "\"sh\" \"-c\"" };
    let write = format!("{f}([{start} {}])", text_value(command).repr());
    t!(
        "no shell reads the command, so `{word}` is plain text here; to use one, write: {write}",
        "aucun shell ne lit la commande, donc `{word}` est ici un simple texte ; pour en utiliser un, écrivez : {write}"
    )
}

// ----- the options ----------------------------------------------------------------

#[derive(Default)]
struct Options {
    input: String,
    folder: Option<String>,
    env: Vec<(String, String)>,
    seconds: Option<f64>,
    live: bool,
}

/// The record of options given to `f`, if any.
fn options_of(a: &[Value], f: &str, span: Span) -> Fallible<Options> {
    let mut o = Options::default();
    let (i, known) = options(f).unwrap_or_default();
    if a.len() <= i {
        return Ok(o);
    }
    for (name, v) in record(a, i, f, span)?.iter() {
        let bad = |wanted: String| {
            let got = v.describe();
            Diagnostic::error(
                "E005",
                t!("`{f}`: the option `{name}` is {wanted}, not {got}", "`{f}` : l'option `{name}` est {wanted}, pas {got}"),
            )
            .at(span)
            .boxed()
        };
        let a_text = || t!("a text", "un texte");
        if !known.contains(&&**name) {
            return Err(unknown_option(f, name, known, span));
        }
        match &**name {
            "input" => o.input = plain_text(v).ok_or_else(|| bad(a_text()))?,
            "folder" => o.folder = Some(plain_text(v).ok_or_else(|| bad(a_text()))?),
            "live" => match v {
                Value::Bool(b) => o.live = *b,
                _ => return Err(bad(t!("true or false", "true ou false"))),
            },
            "seconds" => {
                let n = match v {
                    Value::Int(n) => *n as f64,
                    Value::Float(x) => *x,
                    _ => return Err(bad(t!("a number of seconds", "un nombre de secondes"))),
                };
                if n.is_nan() || n <= 0.0 {
                    return Err(invalid(
                        t!(
                            "`{f}`: the option `seconds` is a number above 0, not {n}",
                            "`{f}` : l'option `seconds` est un nombre au-dessus de 0, pas {n}"
                        ),
                        span,
                    ));
                }
                o.seconds = Some(n);
            }
            _ => {
                let wanted = || t!("a record or a dict of texts", "un enregistrement ou un dictionnaire de textes");
                let pairs: Vec<(Option<String>, &Value)> = match v {
                    Value::Record(r) => r.iter().map(|(k, v)| (Some(k.to_string()), v)).collect(),
                    Value::Dict(m) => m.iter().map(|(k, v)| (plain_text(k), v)).collect(),
                    _ => return Err(bad(wanted())),
                };
                for (k, v) in pairs {
                    let (Some(k), Some(v)) = (k, plain_text(v)) else { return Err(bad(wanted())) };
                    if k.is_empty() || k.contains(['=', '\0']) || v.contains('\0') {
                        return Err(invalid(
                            t!(
                                "`{f}`: `{k}` cannot be the name of an environment variable",
                                "`{f}` : `{k}` ne peut pas être le nom d'une variable d'environnement"
                            ),
                            span,
                        ));
                    }
                    o.env.push((k, v));
                }
            }
        }
    }
    Ok(o)
}

/// The error for an option that `f` does not have.
pub fn unknown_option(f: &str, name: &str, known: &[&str], span: Span) -> Box<Diagnostic> {
    let list = known.iter().map(|k| format!("`{k}`")).collect::<Vec<_>>().join(", ");
    let d = Diagnostic::error("E023", t!("`{f}` has no option `{name}`", "`{f}` n'a pas d'option `{name}`")).at(span);
    match crate::suggest::closest(name, known.iter().copied()) {
        Some(best) => d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?")),
        None => d.help(t!("its options are: {list}", "ses options sont : {list}")),
    }
    .boxed()
}

// ----- the languages ---------------------------------------------------------------

/// The extension of `path`, in lower case: `py`.
fn extension(path: &str) -> String {
    Path::new(path).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// What runs a file in this language: the name of the language, and the
/// commands to try, in order.
fn language(ext: &str) -> Option<(&'static str, Vec<Vec<String>>)> {
    let of = |commands: &[&[&str]]| commands.iter().map(|c| c.iter().map(|w| w.to_string()).collect()).collect();
    Some(match ext {
        "py" if cfg!(windows) => ("Python", of(&[&["py"], &["python"]])),
        "py" => ("Python", of(&[&["python3"], &["python"]])),
        "go" => ("Go", of(&[&["go", "run"]])),
        "sh" => ("sh", of(&[&["sh"]])),
        "js" => ("Node.js", of(&[&["node"]])),
        "rb" => ("Ruby", of(&[&["ruby"]])),
        "ry" => {
            let rythme = RYTHME.get().map_or("rythme".into(), |p| p.to_string_lossy().into_owned());
            ("Rythme", vec![vec![rythme, "run".into()]])
        }
        _ => return None,
    })
}

// ----- starting the program -----------------------------------------------------------

/// Runs the command to its end: what it wrote, or why not.
fn start(words: &Words, options: &Options, input: &[u8]) -> Result<String, String> {
    crate::io::show_held();
    super::terminal::cooked();
    let name = words.name();
    let deadline = options.seconds.and_then(|s| Duration::try_from_secs_f64(s).ok()).and_then(|d| Instant::now().checked_add(d));
    let folder = options.folder.as_deref();
    if let Some(folder) = folder {
        match std::fs::metadata(folder) {
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(t!("{folder} is a file, not a folder", "{folder} est un fichier, pas un dossier")),
            Err(e) => return Err(io_message(&e, folder, true)),
        }
    }
    // As if the command were written in this folder.
    let file = folder.map_or_else(|| PathBuf::from(name), |f| Path::new(f).join(name));
    let is_file = file.is_file();
    let ext = if is_file { extension(name) } else { String::new() };
    // (A name like `-x.py` is a file, not an option of its language.)
    let shown = if is_file && name.starts_with('-') { format!("./{name}") } else { name.to_string() };
    let job = |program: &str, args: Vec<String>| Job { program: program.into(), args, folder, env: &options.env, input, deadline };
    let args = words.words[1..].to_vec();
    let mut found = Err(Failure::Start(std::io::ErrorKind::NotFound.into()));
    let mut wanted = None;
    if ext == "rs" {
        wanted = Some(("Rust", "rustc".to_string()));
        found = match compiled(&file, name, &options.env, deadline)? {
            Some(exe) => job(&exe.to_string_lossy(), args).run(options.live),
            None => found,
        };
    } else if let Some((lang, commands)) = language(&ext) {
        for mut command in commands {
            let program = command.remove(0);
            command.push(shown.clone());
            command.extend(args.iter().cloned());
            wanted.get_or_insert((lang, program.clone()));
            found = job(&program, command).run(options.live);
            if !matches!(&found, Err(Failure::Start(e)) if e.kind() == std::io::ErrorKind::NotFound) {
                break;
            }
        }
    } else if name != "cd" {
        // (A program `cd` exists on macOS, and moves only itself.)
        // (Windows looks for `./tool.exe` in the folder of rythme itself.)
        let full =
            (cfg!(windows) && is_file && folder.is_some() && name.contains(['/', '\\'])).then(|| std::path::absolute(&file).ok()).flatten();
        let program = full.map_or(shown, |p| p.to_string_lossy().into_owned());
        found = job(&program, args.clone()).run(options.live);
        if cfg!(windows) && matches!(&found, Err(Failure::Start(e)) if e.kind() == std::io::ErrorKind::NotFound) {
            // `npm` is `npm.cmd` there, which only a shell finds by itself.
            if let Some(script) = windows_script(name) {
                found = job(&script.to_string_lossy(), args).run(options.live);
            }
        }
    }
    let mut done = match found {
        Ok(done) => done,
        Err(why) => return Err(with_shell(words, not_run(why, name, wanted, is_file, options))),
    };
    // `go run` always ends with 1, and says the code of the program last.
    let mut code = done.status.code();
    if ext == "go" && code == Some(1) {
        let said = String::from_utf8_lossy(&done.err).trim_end().to_string();
        let (before, last) = said.rsplit_once('\n').unwrap_or(("", &said));
        if let Some(n) = last.strip_prefix("exit status ").and_then(|n| n.trim().parse().ok()) {
            code = Some(n);
            done.err = before.as_bytes().to_vec();
        }
    }
    if !done.status.success() {
        let said = [&done.err, &done.out].into_iter().map(|b| end_of(&String::from_utf8_lossy(b))).find(|s| !s.is_empty());
        let how = match code {
            Some(code) => t!("`{name}` stopped with the code {code}", "`{name}` s'est arrêté avec le code {code}"),
            None => t!("`{name}` was stopped by the system{}", "`{name}` a été arrêté par le système{}", signal(done.status)),
        };
        let said = said.map_or(how.clone(), |said| t!("{how}: {said}", "{how} : {said}"));
        return Err(with_shell(words, said));
    }
    if !done.err.is_empty() {
        crate::io::err(&String::from_utf8_lossy(&done.err));
    }
    let mut text = String::from_utf8(done.out).map_err(|_| {
        t!(
            "what `{name}` wrote is not a text (UTF-8): make it write a file, then read it with `read_bytes`",
            "ce que `{name}` a écrit n'est pas un texte (UTF-8) : faites-lui écrire un fichier, puis lisez-le avec `read_bytes`"
        )
    })?;
    if text.ends_with('\n') {
        text.pop();
        if text.ends_with('\r') {
            text.pop();
        }
    }
    Ok(text)
}

/// Why the program gave nothing.
fn not_run(why: Failure, name: &str, wanted: Option<(&str, String)>, is_file: bool, options: &Options) -> String {
    let e = match why {
        Failure::Start(e) => e,
        Failure::Late => return late(name, options.seconds),
        Failure::Free => {
            return t!(
                "`{name}` was not finished in time, but could not be stopped: it goes on (it became a program of another user)",
                "`{name}` n'avait pas fini à temps, mais n'a pas pu être arrêté : il continue (il est devenu un programme d'un autre utilisateur)"
            )
        }
        Failure::TooLong => {
            let mb = MAX_TEXT / 1_000_000;
            return t!("`{name}` was stopped: it wrote more than {mb} MB", "`{name}` a été arrêté : il a écrit plus de {mb} Mo");
        }
        // (Not seen: the task ends before it can use this value.)
        Failure::Cancelled => return String::new(),
    };
    match (e.kind(), wanted) {
        (std::io::ErrorKind::NotFound, Some((lang, program))) => t!(
            "`{name}` needs {lang}, which is not installed on this computer (program not found: `{program}`)",
            "`{name}` a besoin de {lang}, qui n'est pas installé sur cet ordinateur (programme introuvable : `{program}`)"
        ),
        (std::io::ErrorKind::NotFound, None) if is_file => t!(
            "cannot start `{name}`: to run a program of this folder, write `./{name}`",
            "impossible de lancer `{name}` : pour lancer un programme de ce dossier, écrivez `./{name}`"
        ),
        (std::io::ErrorKind::NotFound, None) if name == "cd" => t!(
            "`cd` is a command of the shell, not a program: to start a program in another folder, give the option `folder`: run(\"ls\" {{folder: \"/tmp\"}})",
            "`cd` est une commande du shell, pas un programme : pour lancer un programme dans un autre dossier, donnez l'option `folder` : run(\"ls\" {{folder: \"/tmp\"}})"
        ),
        // A script, by its name: it is not there.
        (std::io::ErrorKind::NotFound, None) if extension(name) == "rs" || language(&extension(name)).is_some() => {
            let here = std::env::current_dir().unwrap_or_default();
            let folder = options.folder.as_ref().map_or(here.clone(), |f| here.join(f));
            let folder = folder.display();
            t!(
                "file not found: `{name}` in the folder {folder}: give its full path, or its folder with the option `folder`",
                "fichier introuvable : `{name}` dans le dossier {folder} : donnez son chemin complet, ou son dossier avec l'option `folder`"
            )
        }
        (std::io::ErrorKind::NotFound, None) => t!(
            "program not found: `{name}` (is it installed on this computer?)",
            "programme introuvable : `{name}` (est-il installé sur cet ordinateur ?)"
        ),
        (std::io::ErrorKind::PermissionDenied, _) => t!(
            "permission denied: `{name}` is not a program that can be started",
            "permission refusée : `{name}` n'est pas un programme qu'on peut lancer"
        ),
        _ => t!("cannot start `{name}`: {e}", "impossible de lancer `{name}` : {e}"),
    }
}

fn late(name: &str, seconds: Option<f64>) -> String {
    let seconds = seconds.unwrap_or_default();
    if seconds == 1.0 {
        return t!(
            "`{name}` was stopped: it was not finished after 1 second",
            "`{name}` a été arrêté : il n'avait pas fini après 1 seconde"
        );
    }
    // (In French, 1.5 is singular.)
    let s = if seconds < 2.0 { "" } else { "s" };
    t!(
        "`{name}` was stopped: it was not finished after {seconds} seconds",
        "`{name}` a été arrêté : il n'avait pas fini après {seconds} seconde{s}"
    )
}

/// The message, and how to use a shell when the command seems written for one.
fn with_shell(words: &Words, msg: String) -> String {
    match &words.shell {
        Some((word, command)) => format!("{msg}\n{}", shell_help(&words.f, word, command)),
        None => msg,
    }
}

#[cfg(unix)]
fn signal(status: ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    status.signal().map(|n| t!(" (signal {n})", " (signal {n})")).unwrap_or_default()
}

#[cfg(not(unix))]
fn signal(_: ExitStatus) -> String {
    String::new()
}

fn start_of(s: &str) -> String {
    let s = s.trim();
    match s.char_indices().nth(SHOWN) {
        Some((i, _)) => format!("{}...", &s[..i]),
        None => s.to_string(),
    }
}

fn end_of(s: &str) -> String {
    let s = s.trim();
    match s.char_indices().nth_back(SHOWN) {
        Some((i, c)) => format!("...{}", &s[i + c.len_utf8()..]),
        None => s.to_string(),
    }
}

/// `name.cmd` or `name.bat` in the folders of PATH.
fn windows_script(name: &str) -> Option<PathBuf> {
    if name.contains(['/', '\\', '.']) {
        return None;
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).flat_map(|p| ["cmd", "bat"].map(|e| p.join(format!("{name}.{e}")))).find(|p| p.is_file())
}

// ----- one program, from its start to its end ----------------------------------------------

pub(super) struct Job<'a> {
    pub program: String,
    pub args: Vec<String>,
    pub folder: Option<&'a str>,
    pub env: &'a [(String, String)],
    pub input: &'a [u8],
    pub deadline: Option<Instant>,
}

pub(super) struct Done {
    pub status: ExitStatus,
    pub out: Vec<u8>,
    pub err: Vec<u8>,
}

pub(super) enum Failure {
    Start(std::io::Error),
    /// Stopped at the deadline.
    Late,
    /// The same, but the system did not let it be stopped.
    Free,
    /// Stopped: it wrote more than a text may hold.
    TooLong,
    /// Stopped, with the task that waited for it.
    Cancelled,
}

/// A task that waits for a program looks this often whether it must stop.
const LOOK: Duration = Duration::from_millis(20);

/// What a program writes, piece by piece: on its error output (`true`) or
/// not; an empty piece when it closes it.
type Piece = (bool, Vec<u8>);

impl Job<'_> {
    /// Starts the program and waits for its end. `live`: what it writes goes
    /// to the screen, and is not kept.
    pub fn run(self, live: bool) -> Result<Done, Failure> {
        crate::tasks::waiting(|| self.run_now(live))
    }

    fn run_now(self, live: bool) -> Result<Done, Failure> {
        let mut command = Command::new(&self.program);
        command.args(&self.args).envs(self.env.iter().map(|(k, v)| (k, v)));
        // The messages of another Rythme program in the same language.
        if !self.env.iter().any(|(k, _)| k == "RYTHME_LANG") && RYTHME.get().is_some_and(|r| r.to_string_lossy() == self.program) {
            command.env("RYTHME_LANG", crate::lang::code());
        }
        if let Some(folder) = self.folder {
            command.current_dir(folder);
        }
        // The screen itself, when it is one: a program shows its colors there.
        let screen = live && !crate::io::redirected();
        let _ = std::io::stdout().flush();
        let output = || if screen { Stdio::inherit() } else { Stdio::piped() };
        command.stdin(if self.input.is_empty() { Stdio::null() } else { Stdio::piped() }).stdout(output()).stderr(output());
        // Everything it starts can then be stopped, even what outlives it.
        let group = self.deadline.is_some();
        if group {
            processes::own_group(&mut command);
        }
        let mut child = command.spawn().map_err(Failure::Start)?;
        let followed = group.then(|| processes::follow(&child, group));
        // Each pipe has its thread: none waits for the others. They are not
        // waited for, as a program may leave its input unread.
        if let Some(mut stdin) = child.stdin.take() {
            let input = self.input.to_vec();
            // (A program that stops early closes its input.)
            std::thread::spawn(move || {
                let _ = stdin.write_all(&input);
            });
        }
        let (tx, pieces) = channel::<Piece>();
        let mut open = 0;
        if let Some(out) = child.stdout.take() {
            read_all(out, false, tx.clone());
            open += 1;
        }
        if let Some(err) = child.stderr.take() {
            read_all(err, true, tx.clone());
            open += 1;
        }
        let mut kept = [Vec::new(), Vec::new()];
        let failure = loop {
            if open == 0 {
                break None;
            }
            if crate::tasks::stopped() {
                break Some(Failure::Cancelled);
            }
            let left = self.deadline.map(|d| d.saturating_duration_since(Instant::now()));
            // The end, or the next look at what the task is asked.
            let pause = if crate::tasks::inside() { Some(left.map_or(LOOK, |l| l.min(LOOK))) } else { left };
            let piece = match pause {
                None => pieces.recv().map_err(|_| RecvTimeoutError::Disconnected),
                Some(p) => pieces.recv_timeout(p),
            };
            match piece {
                Err(RecvTimeoutError::Timeout) if pause != left => {}
                Ok((_, bytes)) if bytes.is_empty() => open -= 1,
                Ok((err, bytes)) => {
                    let kept = &mut kept[usize::from(err)];
                    kept.extend_from_slice(&bytes);
                    if live {
                        // A character cut in two waits for its end.
                        let whole = match std::str::from_utf8(kept) {
                            Err(e) if e.error_len().is_none() => e.valid_up_to(),
                            _ => kept.len(),
                        };
                        let shown: Vec<u8> = kept.drain(..whole).collect();
                        let show = if err { crate::io::err } else { crate::io::out };
                        show(&String::from_utf8_lossy(&shown));
                    } else if kept.len() > MAX_TEXT {
                        break Some(Failure::TooLong);
                    }
                }
                Err(RecvTimeoutError::Timeout) => break Some(Failure::Late),
                Err(RecvTimeoutError::Disconnected) => break None,
            }
        };
        let ended = match failure {
            Some(f) => Err(f),
            None => wait(&mut child, self.deadline),
        };
        let status = match ended {
            Ok(status) => status,
            Err(_) if !processes::stop(&mut child, group) => {
                // Its end is waited for elsewhere.
                std::thread::spawn(move || child.wait());
                return Err(Failure::Free);
            }
            Err(why) => return Err(why),
        };
        std::mem::drop(followed);
        let [out, err] = if live { Default::default() } else { kept };
        Ok(Done { status, out, err })
    }
}

/// Sends what comes from `pipe`, on a thread of its own.
fn read_all(mut pipe: impl std::io::Read + Send + 'static, err: bool, to: Sender<Piece>) {
    std::thread::spawn(move || {
        let mut buf = vec![0; 1 << 16];
        loop {
            let n = match pipe.read(&mut buf) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => 0,
                Ok(n) => n,
            };
            if to.send((err, buf[..n].to_vec())).is_err() || n == 0 {
                return;
            }
        }
    });
}

fn wait(child: &mut std::process::Child, deadline: Option<Instant>) -> Result<ExitStatus, Failure> {
    if deadline.is_none() && !crate::tasks::inside() {
        return child.wait().map_err(Failure::Start);
    }
    let mut pause = Duration::from_millis(1);
    loop {
        if let Some(status) = child.try_wait().map_err(Failure::Start)? {
            return Ok(status);
        }
        if crate::tasks::stopped() {
            return Err(Failure::Cancelled);
        }
        let left = deadline.map_or(LOOK, |d| d.saturating_duration_since(Instant::now()));
        if left.is_zero() {
            return Err(Failure::Late);
        }
        std::thread::sleep(pause.min(left));
        pause = (pause * 2).min(LOOK);
    }
}

// ----- Rust: compiled once -------------------------------------------------------------------

/// The program made from the Rust file `source`, compiled unless it is
/// already there with the same content; `None` when rustc is not installed.
///
/// Kept in the cache folder of the user: `KEY.sources`, with KEY from the
/// path of the file, lists the files it is made of (`mod other;`) and the
/// variables that it reads while it is compiled (`env!`), and the program is
/// named by what they hold.
fn compiled(source: &Path, name: &str, env: &[(String, String)], deadline: Option<Instant>) -> Result<Option<PathBuf>, String> {
    let source = std::path::absolute(source).map_err(|e| io_message(&e, name, false))?;
    let Some(user) = crate::folders::user_cache() else {
        return Err(t!(
            "no folder to keep the compiled `{name}`: the variable HOME is not set",
            "aucun dossier où garder `{name}` compilé : la variable HOME n'est pas définie"
        ));
    };
    let cache = user.join("rust");
    let cannot = |e: std::io::Error| {
        let shown = cache.display();
        t!("cannot write the compiled `{name}` in `{shown}`: {e}", "impossible d'écrire `{name}` compilé dans `{shown}` : {e}")
    };
    let made = user.parent().map_or(Ok(()), std::fs::create_dir_all);
    made.and_then(|()| super::files::own_folder(&user)).and_then(|()| super::files::own_folder(&cache)).map_err(cannot)?;
    let list = cache.join(format!("{}.sources", crate::sha256::hex(source.as_os_str().as_encoded_bytes())));
    // The place of the program made of what `sources` lists, as it is now.
    let place = |sources: &str| -> Option<PathBuf> {
        let mut all = crate::sha256::Sha256::new();
        for line in sources.lines() {
            all.update(line.as_bytes());
            let held = match line.strip_prefix(VARIABLE) {
                Some(name) => match env.iter().rev().find(|(k, _)| k == name) {
                    Some((_, v)) => format!("={v}").into_bytes(),
                    None => std::env::var_os(name).map(|v| [b"=", v.as_encoded_bytes()].concat()).unwrap_or_default(),
                },
                None => std::fs::read(line).ok()?,
            };
            all.update(crate::sha256::hex(&held).as_bytes());
        }
        Some(cache.join(format!("{}{}", all.hex(), std::env::consts::EXE_SUFFIX)))
    };
    if let Some(exe) = std::fs::read_to_string(&list).ok().and_then(|sources| place(&sources)).filter(|exe| exe.is_file()) {
        return Ok(Some(exe));
    }
    // Made aside, then renamed: two programs at once never see half of it.
    let fresh = super::files::private_folder(&cache).map_err(cannot)?;
    // What it is made of, or the program too: `false` when rustc is not installed.
    let rustc = |emit: &str| -> Result<bool, String> {
        let args = ["--edition", "2021", "-O", "--crate-name", "program", "--emit", emit, "--out-dir"];
        let mut args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        args.extend([fresh.to_string_lossy().into_owned(), source.to_string_lossy().into_owned()]);
        let rustc = Job { program: "rustc".into(), args, folder: None, env, input: b"", deadline };
        match rustc.run(false) {
            Ok(done) if done.status.success() => Ok(true),
            Ok(done) => {
                let said = start_of(&String::from_utf8_lossy(&done.err));
                Err(t!("`{name}` does not compile: {said}", "`{name}` ne se compile pas : {said}"))
            }
            Err(Failure::Start(e)) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(Failure::Late) => Err(t!(
                "`{name}` was stopped: the time was over before the end of its compilation",
                "`{name}` a été arrêté : le temps était fini avant la fin de sa compilation"
            )),
            Err(why) => Err(not_run(why, "rustc", None, false, &Options::default())),
        }
    };
    let sources = || std::fs::read_to_string(fresh.join("program.d")).map(|d| sources_of(&d)).map_err(cannot);
    let made = (|| {
        for _ in 0..5 {
            // A file saved during the compilation: the program may be the old
            // one, and is not kept under the name of the new one.
            if !rustc("dep-info")? {
                return Ok(None);
            }
            let before = place(&sources()?);
            rustc("link,dep-info")?;
            let listed = sources()?;
            let Some(exe) = place(&listed).filter(|exe| before.as_ref() == Some(exe)) else { continue };
            let built = fresh.join(format!("program{}", std::env::consts::EXE_SUFFIX));
            // (Another program may have just made the same one.)
            if let Err(e) = std::fs::rename(&built, &exe) {
                if !exe.is_file() {
                    return Err(cannot(e));
                }
            }
            let new_list = fresh.join("sources");
            std::fs::write(&new_list, listed).and_then(|()| std::fs::rename(&new_list, &list)).map_err(cannot)?;
            return Ok(Some(exe));
        }
        Err(t!("`{name}` changes while it is compiled: run it again", "`{name}` change pendant sa compilation : relancez-le"))
    })();
    let _ = crate::folders::remove_all(&fresh);
    made
}

/// Before the name of a variable, in the list of what a program is made of.
const VARIABLE: &str = "# env-dep:";

/// What rustc says that a program is made of (`program.d`): the paths of its
/// files, each on a line of its own there (`/home/ada/other.rs:`), and the
/// variables it reads (`# env-dep:NAME=value`), without their values.
fn sources_of(dep_info: &str) -> String {
    let line = |l: &str| match l.strip_prefix(VARIABLE) {
        Some(var) => Some(format!("{VARIABLE}{}", var.split('=').next().unwrap_or(var))),
        None if l.starts_with('#') => None,
        None => Some(l.strip_suffix(':')?.replace("\\ ", " ")),
    };
    dep_info.lines().filter_map(line).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        cut(s).unwrap().into_iter().map(|w| w.text).collect()
    }

    #[test]
    fn a_text_is_cut_at_its_spaces() {
        assert_eq!(words("git log -3"), ["git", "log", "-3"]);
        assert_eq!(words("  git\tlog \n"), ["git", "log"]);
        assert_eq!(words(r#"git commit -m "it's done" --author='Ada L' """#), ["git", "commit", "-m", "it's done", "--author=Ada L", ""]);
        assert_eq!(words(r"C:\tools\x.exe a\ b"), [r"C:\tools\x.exe", r"a\", "b"]);
        assert!(words("").is_empty());
        assert!(cut("echo \"a").is_none() && cut("echo it's").is_none());
    }

    #[test]
    fn words_for_a_shell_are_seen() {
        for (command, word) in [
            ("ls | wc -l", "|"),
            ("make && make test", "&&"),
            ("sort names.txt > sorted.txt", ">"),
            ("sort names.txt >sorted.txt", ">sorted.txt"),
            ("make 2>&1", "2>&1"),
            ("echo $HOME", "$HOME"),
            ("echo \"a\"$(date)", "a$(date)"),
        ] {
            assert_eq!(shell_word("run", command).map(|w| w.0).as_deref(), Some(word), "{command}");
        }
        for command in [
            "grep '|' f",
            "echo '$HOME' \">\"",
            "awk '{print $1}' f",
            "echo 5$",
            "curl http://a.b/?x=1&y=2",
            "find . -name *.py",
            "echo a>b",
        ] {
            assert_eq!(shell_word("run", command), None, "{command}");
        }
        assert_eq!(cut("rm *.tmp").unwrap()[1].shell, Shell::Perhaps);
        assert_eq!(cut("rm '*.tmp'").unwrap()[1].shell, Shell::No);
    }

    #[test]
    fn long_outputs_are_cut() {
        let long = "é".repeat(SHOWN + 5);
        assert_eq!(start_of(&long).chars().count(), SHOWN + 3);
        assert_eq!(end_of(&long).chars().count(), SHOWN + 3);
        assert_eq!(end_of(" ab\n"), "ab");
    }
}
