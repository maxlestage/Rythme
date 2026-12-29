//! Rythme inside an application: [`Program`], for Rust, and the same as C
//! functions (`c.rs`, `include/rythme.h`), which Swift calls directly and
//! Java and Kotlin through `java.rs`. `docs/EMBED.md` tells how to use it.
//!
//! The values of Rythme stay in the thread where they are made, so each program
//! has one; questions and answers are texts, which any thread may give.

mod c;
mod java;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

use rythme::builtins::lookup;
use rythme::diagnostic::{keep_shown, take_kept, Diagnostic, Fallible};
use rythme::driver::Driver;
use rythme::interp::{set_stack_budget, Interp, Mode, Wrap};
use rythme::lang::{self, Lang};
use rythme::lsp::json::{obj, Json};
use rythme::source::{self, Span};
use rythme::symbol::Sym;
use rythme::value::Value;
use rythme::{io, t, tasks};

/// Enough for 49,152 nested calls. (Only what is used takes memory.)
const STACK: usize = 64 << 20;

/// What an application asks of a program (`rythme_open` in `include/rythme.h`).
#[derive(Clone, Default)]
pub struct Options {
    pub name: Option<String>,
    pub folder: Option<PathBuf>,
    pub language: Option<Lang>,
    pub files: bool,
    pub calls: Option<u64>,
    pub seed: Option<i64>,
}

impl Options {
    /// From JSON; `Err`: what is wrong with it.
    pub fn read(text: &str) -> Result<Options, String> {
        let json = Json::parse(text)?;
        let Json::Obj(fields) = &json else { return Err("the options must be a JSON object".into()) };
        let mut out = Options::default();
        for (name, value) in fields {
            let whole = |most: f64| match value {
                Json::Num(n) if n.fract() == 0.0 && (0.0..=most).contains(n) => Ok(*n),
                _ => Err(format!("the option `{name}` must be a whole number, 0 or more")),
            };
            let word = || value.as_str().map(str::to_string).ok_or_else(|| format!("the option `{name}` must be a text"));
            match name.as_str() {
                _ if value.is_null() => {}
                "name" => out.name = Some(word()?),
                "folder" => out.folder = Some(word()?.into()),
                "language" => {
                    let word = word()?;
                    out.language = Some(lang::parse(&word).ok_or_else(|| format!("no language `{word}`: write one of {}", lang::codes()))?);
                }
                "files" => out.files = value.as_bool().ok_or("the option `files` must be true or false")?,
                "calls" => out.calls = Some(whole(1e15)? as u64),
                "seed" => out.seed = Some(whole(1e15)? as i64),
                _ => return Err(format!("no option `{name}`: there are name, folder, language, files, calls and seed")),
            }
        }
        Ok(out)
    }
}

/// A call to make, and where its answer goes.
struct Call {
    function: String,
    arguments: String,
    answer: Sender<String>,
}

/// A program that runs, in a thread of its own.
pub struct Program {
    calls: Mutex<Sender<Call>>,
}

impl Program {
    /// Checks a program and runs its lines: the program, when it has no error, and the answer.
    pub fn open(source: &str, options: Options) -> (Option<Program>, String) {
        let (calls, asked) = channel::<Call>();
        let (ready, started) = channel();
        let source = source.to_string();
        let run = move || {
            set_stack_budget(STACK - (16 << 20));
            let (mut running, answer) = guarded(|| Running::start(&source, options));
            let _ = ready.send((running.is_some(), answer));
            while let Some(r) = &mut running {
                let Ok(call) = asked.recv() else { return };
                let (whole, answer) = guarded(|| (Some(()), r.call(&call.function, &call.arguments)));
                let _ = call.answer.send(answer);
                if whole.is_none() {
                    return;
                }
            }
        };
        let thread = std::thread::Builder::new().name("rythme".into()).stack_size(STACK).spawn(run);
        let (runs, answer) = thread.ok().and_then(|_| started.recv().ok()).unwrap_or_else(|| (false, lost()));
        (runs.then(|| Program { calls: Mutex::new(calls) }), answer)
    }

    /// Calls a function of the program with these arguments, a JSON array (or nothing).
    pub fn call(&self, function: &str, arguments: &str) -> String {
        let (answer, answered) = channel();
        let call = Call { function: function.into(), arguments: arguments.into(), answer };
        let calls = self.calls.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let sent = calls.send(call).is_ok();
        sent.then(|| answered.recv().ok()).flatten().unwrap_or_else(lost)
    }
}

/// `f`, whose bugs do not stop the application.
fn guarded<T>(f: impl FnOnce() -> (Option<T>, String)) -> (Option<T>, String) {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| (None, lost()))
}

fn lost() -> String {
    let bug = t!(
        "Rythme ran into an internal problem: this program cannot be called any more",
        "Rythme a rencontré un problème interne : ce programme ne peut plus être appelé"
    );
    refused(&bug)
}

/// An answer for what is wrong outside of the program.
fn refused(message: &str) -> String {
    let error = obj([("code", Json::Null), ("message", message.into()), ("text", message.into())]);
    obj([("output", "".into()), ("error", error)]).to_string()
}

fn problem(d: &Diagnostic) -> Json {
    let mut fields = vec![
        ("code".to_string(), if d.code.is_empty() { Json::Null } else { d.code.into() }),
        ("message".to_string(), d.message.as_str().into()),
        ("text".to_string(), d.render(false).into()),
    ];
    if let Some((f, span)) = d.span.and_then(|s| Some((source::get(s.file)?, s))) {
        let (line, column) = f.line_col(span.start as usize);
        fields.push(("line".into(), line.into()));
        fields.push(("column".into(), column.into()));
    }
    Json::Obj(fields)
}

struct Running {
    driver: Driver,
    calls: Option<u64>,
}

impl Running {
    fn start(source: &str, options: Options) -> (Option<Running>, String) {
        lang::set(options.language.unwrap_or_else(lang::detect));
        keep_shown();
        io::share(Some(Arc::default()));
        io::close_input();
        io::stay();
        let mut driver = Driver::new();
        driver.color = false;
        driver.interp.sandboxed = !options.files;
        if let Some(seed) = options.seed {
            driver.interp.seed_random(seed);
        }
        let mut running = Running { driver, calls: options.calls };
        running.count();
        let folder = options.folder.unwrap_or_else(|| PathBuf::from("."));
        let name = options.name.unwrap_or_else(|| "main.ry".into());
        let runs = running.lines(&name, source, &folder);
        let (errors, warnings): (Vec<_>, Vec<_>) = take_kept().into_iter().partition(Diagnostic::is_error);
        let mut answer = vec![("output".to_string(), Json::from(printed()))];
        answer.extend(errors.first().map(|e| ("error".to_string(), problem(e))));
        answer.push(("warnings".into(), Json::Arr(warnings.iter().map(problem).collect())));
        (runs.then_some(running), Json::Obj(answer).to_string())
    }

    fn lines(&mut self, name: &str, source: &str, folder: &Path) -> bool {
        let module = self.driver.load_source(name, source, None, folder);
        module.is_some_and(|m| self.driver.execute(&m, Mode::Run).is_ok())
    }

    /// The calls allowed until the next answer.
    fn count(&mut self) {
        if let Some(calls) = self.calls {
            self.driver.interp.set_step_limit(calls);
            tasks::set_step_limit(calls);
        }
    }

    fn call(&mut self, function: &str, arguments: &str) -> String {
        self.count();
        let done = self.value(function, arguments);
        // (A value may be large: it is written once, here.)
        match done {
            Ok(value) => format!("{{\"value\":{value},\"output\":{}}}", Json::from(printed())),
            Err(d) => obj([("output", printed().into()), ("error", problem(&d))]).to_string(),
        }
    }

    /// What the function gives, as JSON.
    fn value(&mut self, function: &str, arguments: &str) -> Fallible<String> {
        let it = &mut self.driver.interp;
        // (The application calls: no file has this place.)
        let nowhere = Span { file: u32::MAX, ..Span::default() };
        let Some(f) = it.globals.get(&Sym::new(function)).cloned() else {
            return Err(Diagnostic::error(
                "E003",
                t!("the program has no function `{function}`", "le programme n'a pas de fonction `{function}`"),
            )
            .boxed());
        };
        let args = if arguments.trim().is_empty() {
            Vec::new()
        } else {
            let read = language("parse_json", it, &[Value::Text(arguments.into())], nowhere)?;
            match Interp::payload(&read) {
                Value::List(args) => args.iter().cloned().collect(),
                Value::Text(why) => return Err(wrong_arguments(&why)),
                _ => return Err(wrong_arguments("")),
            }
        };
        let mut value = it.call(f, args, nowhere)?;
        while tasks::is_a_task(&value) {
            value = language("await", it, &[value], nowhere)?;
        }
        // `Ok(x)` and `Err(message)` are for the answer to say.
        match it.wrap(&value) {
            Wrap::Ok => value = Interp::payload(&value),
            Wrap::Err => return Err(Diagnostic::error("", Interp::payload(&value).display()).boxed()),
            _ => {}
        }
        match language("to_json", it, &[value], nowhere)? {
            Value::Text(text) => Ok(text.to_string()),
            _ => unreachable!("`to_json` gives a text"),
        }
    }
}

fn wrong_arguments(why: &str) -> Box<Diagnostic> {
    let why = if why.is_empty() { String::new() } else { format!(": {why}") };
    Diagnostic::error("", t!("the arguments must be a JSON array{why}", "les arguments doivent être un tableau JSON{why}")).boxed()
}

/// A function of the language.
fn language(name: &str, it: &mut Interp, args: &[Value], at: Span) -> Fallible<Value> {
    (lookup(name).expect("a function of the language").func)(it, args, at)
}

/// What the program printed since the last time.
fn printed() -> String {
    // (What `debug` writes comes between marks.)
    io::take_shared().replace([io::ERR_START, io::ERR_END], "")
}
