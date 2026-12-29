//! `rythme profile file.ry`: where a program spends its time.
//!
//! The program runs in the usual virtual machine, with the usual code. Its
//! limit of calls stays at 0, as under the debugger, so that each call, each
//! result and each turn of a loop goes through a hook ([`Watcher`]): the
//! calls are counted, not guessed from samples, and the time between two
//! hooks goes to the function that was running. The time that the hooks take
//! is left out.
//!
//! A line of the program gets the time of what runs from it: the calls
//! written there, with all that they do, and the turns of its loop. Code
//! between two calls counts for the line of the next one, or for the line of
//! the last one when the function ends.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::ast::FnDef;
use crate::builtins::Builtin;
use crate::diagnostic::{self, Fallible};
use crate::driver::{find_program, Driver};
use crate::interp::{Interp, Mode};
use crate::lsp::json::{obj, Json};
use crate::machine::{self, Format};
use crate::source::{self, Span};
use crate::value::Value;
use crate::watcher::Watcher;

/// How many functions, and how many lines, the text shows.
const SHOWN: usize = 12;

enum What {
    /// What is written outside of any function.
    Top,
    Func(Rc<FnDef>),
    Builtin(&'static Builtin),
}

/// A function of the program, or a built-in one.
struct Func {
    what: What,
    calls: u64,
    /// Its own time, without what it calls.
    own: Duration,
    total: Total,
}

struct Line {
    file: u32,
    /// From 1.
    line: usize,
    /// The calls made from it.
    calls: u64,
    total: Total,
}

/// The time spent somewhere with what it calls: once, even when it calls
/// itself.
#[derive(Default)]
struct Total {
    time: Duration,
    /// The frames that count for it now.
    open: u32,
}

/// A call in progress.
struct Frame {
    /// `Interp::call_depth` while it runs.
    depth: usize,
    /// The function that runs: `None` for the constructor of a value, whose
    /// time goes to the function that calls it.
    func: Option<usize>,
    /// The line of the last thing seen in it.
    line: Option<usize>,
    /// Where its functions and its lines start in `Profile::funcs_open` and
    /// `lines_open`: several when a call in tail position replaced it.
    funcs: usize,
    lines: usize,
}

struct Profile {
    funcs: Vec<Func>,
    lines: Vec<Line>,
    /// The place of a function in `funcs`: by the address of its definition.
    func_of: HashMap<usize, usize>,
    line_of: HashMap<(u32, u32), usize>,
    frames: Vec<Frame>,
    /// What the frames count for, and the time when they started to.
    funcs_open: Vec<(usize, Duration)>,
    lines_open: Vec<(usize, Duration)>,
    /// The time of the program so far, without the hooks.
    clock: Duration,
    /// The end of the last hook.
    last: Instant,
}

/// The profile, which the hooks fill and which is shown at the end, also
/// when the program calls `exit`.
struct Follower(Rc<RefCell<Profile>>);

impl Profile {
    fn new() -> Profile {
        let top = Func { what: What::Top, calls: 1, own: Duration::ZERO, total: Total { time: Duration::ZERO, open: 1 } };
        Profile {
            funcs: vec![top],
            lines: Vec::new(),
            func_of: HashMap::new(),
            line_of: HashMap::new(),
            frames: vec![Frame { depth: 0, func: Some(0), line: None, funcs: 0, lines: 0 }],
            funcs_open: vec![(0, Duration::ZERO)],
            lines_open: Vec::new(),
            clock: Duration::ZERO,
            last: Instant::now(),
        }
    }

    /// The time from the last hook to `now` goes to the function that runs,
    /// and to the line `at`, or to the last one seen in the function.
    fn tick(&mut self, at: Option<usize>, now: Instant) {
        let spent = now.duration_since(self.last);
        self.clock += spent;
        let func = self.frames.iter().rev().find_map(|f| f.func).unwrap_or(0);
        self.funcs[func].own += spent;
        let frame = self.frames.last_mut().expect("the program");
        if at.is_some() {
            frame.line = at;
        }
        if let Some(line) = frame.line {
            let total = &mut self.lines[line].total;
            // (While a call from this line runs, its time counts already.)
            if total.open == 0 {
                total.time += spent;
            }
        }
    }

    /// Ends the frames from the one at `depth` on.
    fn close(&mut self, depth: usize) {
        while self.frames.len() > 1 && self.frames.last().is_some_and(|f| f.depth >= depth) {
            let f = self.frames.pop().expect("a frame");
            for (i, start) in self.funcs_open.drain(f.funcs..) {
                end(&mut self.funcs[i].total, self.clock - start);
            }
            for (i, start) in self.lines_open.drain(f.lines..) {
                end(&mut self.lines[i].total, self.clock - start);
            }
        }
    }

    fn line(&mut self, at: Span) -> Option<usize> {
        if let Some(i) = self.line_of.get(&(at.file, at.start)) {
            return Some(*i);
        }
        let line = source::get(at.file)?.line_col(at.start as usize).0;
        let known = self.lines.iter().position(|l| (l.file, l.line) == (at.file, line));
        let i = known.unwrap_or_else(|| {
            self.lines.push(Line { file: at.file, line, calls: 0, total: Total::default() });
            self.lines.len() - 1
        });
        self.line_of.insert((at.file, at.start), i);
        Some(i)
    }

    /// The function of a value called; `None` for the constructor of a value.
    fn func(&mut self, f: &Value, member: Option<u32>) -> Option<usize> {
        let (key, what) = match f {
            Value::Func(clo) => {
                let sibling = member.and_then(|i| clo.siblings.as_ref()?.get(i as usize));
                let def = sibling.map_or(&clo.def, |s| &s.def);
                (Rc::as_ptr(def) as usize, What::Func(def.clone()))
            }
            Value::Builtin(b) => (*b as *const Builtin as usize, What::Builtin(b)),
            _ => return None,
        };
        let funcs = &mut self.funcs;
        Some(*self.func_of.entry(key).or_insert_with(|| {
            funcs.push(Func { what, calls: 0, own: Duration::ZERO, total: Total::default() });
            funcs.len() - 1
        }))
    }
}

fn end(total: &mut Total, time: Duration) {
    total.open -= 1;
    if total.open == 0 {
        total.time += time;
    }
}

impl Watcher for Follower {
    fn turn(&mut self, at: Span) {
        let now = Instant::now();
        let mut p = self.0.borrow_mut();
        let line = p.line(at);
        p.tick(line, now);
        p.last = Instant::now();
    }

    fn call(&mut self, it: &mut Interp, f: &Value, member: Option<u32>, _base: usize, _argc: usize, span: Span) -> Fallible<()> {
        let now = Instant::now();
        let mut p = self.0.borrow_mut();
        let p = &mut *p;
        let line = p.line(span);
        p.tick(line, now);
        let func = p.func(f, member);
        let depth = it.call_depth();
        p.close(depth + 1);
        // The frame at this depth is still there: a call in tail position
        // replaces it, and gives its result where that one was called.
        let replaces = p.frames.len() > 1 && p.frames.last().is_some_and(|f| f.depth == depth);
        if replaces {
            let frame = p.frames.last_mut().expect("a frame");
            (frame.func, frame.line) = (func, None);
        } else {
            p.frames.push(Frame { depth, func, line: None, funcs: p.funcs_open.len(), lines: p.lines_open.len() });
        }
        let (funcs, lines) = p.frames.last().map(|f| (f.funcs, f.lines)).expect("a frame");
        if let Some(i) = func {
            p.funcs[i].calls += 1;
            if p.funcs_open[funcs..].iter().all(|(k, _)| *k != i) {
                p.funcs[i].total.open += 1;
                p.funcs_open.push((i, p.clock));
            }
        }
        if let (Some(i), Some(_)) = (line, func) {
            p.lines[i].calls += 1;
            if p.lines_open[lines..].iter().all(|(k, _)| *k != i) {
                p.lines[i].total.open += 1;
                p.lines_open.push((i, p.clock));
            }
        }
        p.last = Instant::now();
        Ok(())
    }

    fn returned(&mut self, it: &mut Interp, r: Fallible<Value>) -> Fallible<Value> {
        let now = Instant::now();
        let mut p = self.0.borrow_mut();
        p.tick(None, now);
        p.close(it.call_depth());
        p.last = Instant::now();
        r
    }
}

// ----- the report ---------------------------------------------------------------

/// `rythme profile [--format json] FILE [ARGS...]`: the exit code is the
/// program's.
pub fn command(name: &str, args: Vec<String>, seed: Option<i64>, sandbox: bool, format: Format) -> i32 {
    let mut driver = Driver::new();
    driver.interp.sandboxed |= sandbox;
    if let Some(seed) = seed {
        driver.interp.seed_random(seed);
    }
    if format == Format::Json {
        diagnostic::keep_shown();
        crate::io::capture();
    } else {
        driver.hold_warnings = true;
    }
    let profile = Rc::new(RefCell::new(Profile::new()));
    let start = crate::io::now();
    let report = {
        let (profile, name) = (profile.clone(), name.to_string());
        move |code: i32| {
            let mut p = profile.borrow_mut();
            p.finish();
            match format {
                Format::Json => machine::print_captured(p.json(machine::ran("profile", &name, code, start))),
                Format::Text => crate::io::err_line(p.text().trim_end()),
            }
        }
    };
    let code = 'run: {
        let path = match find_program(name, &args) {
            Ok(p) => p,
            Err(d) => {
                driver.report(&d);
                break 'run None;
            }
        };
        driver.interp.script_args = args;
        let Some(module) = driver.load_file(&path) else { break 'run None };
        driver.interp.steps_left = 0;
        driver.interp.debugger = Some(Box::new(Follower(profile.clone())));
        crate::io::on_exit(Box::new(report.clone()));
        profile.borrow_mut().last = Instant::now();
        let code = i32::from(driver.execute(&module, Mode::Run).is_err());
        crate::io::show_held();
        Some(code)
    };
    crate::io::clear_on_exit();
    // (Nothing ran: the text has nothing to say, a program reads the errors.)
    if code.is_some() || format == Format::Json {
        report(code.unwrap_or(1));
    }
    code.unwrap_or(1)
}

impl Profile {
    /// The program ends: so do the calls in progress.
    fn finish(&mut self) {
        self.tick(None, Instant::now());
        self.close(1);
        let clock = self.clock;
        self.funcs[0].total = Total { time: clock, open: 0 };
    }

    /// The functions, those that take the most time themselves first.
    fn sorted_funcs(&self) -> Vec<&Func> {
        let mut funcs: Vec<&Func> = self.funcs.iter().collect();
        funcs.sort_by_key(|f| std::cmp::Reverse(f.own));
        funcs
    }

    /// The lines, those that take the most time first.
    fn sorted_lines(&self) -> Vec<&Line> {
        let mut lines: Vec<&Line> = self.lines.iter().collect();
        lines.sort_by(|a, b| b.total.time.cmp(&a.total.time).then((a.file, a.line).cmp(&(b.file, b.line))));
        lines
    }

    fn text(&self) -> String {
        let whole = self.clock.as_secs_f64();
        let percent = |d: Duration| format!("{:.0} %", if whole > 0.0 { 100.0 * d.as_secs_f64() / whole } else { 0.0 });
        // What takes less than a half percent teaches nothing.
        let matters = |d: Duration| d.as_secs_f64() >= whole * 0.005;

        let mut out = t!("\nTime of the program: {}", "\nTemps du programme : {}", duration(self.clock)) + "\n\n";
        let mut rows = vec![[
            t!("function", "fonction"),
            t!("calls", "appels"),
            t!("its own time", "temps propre"),
            String::new(),
            t!("with its calls", "avec ses appels"),
            String::new(),
            String::new(),
        ]];
        for f in self.sorted_funcs().into_iter().filter(|f| matters(f.own)).take(SHOWN) {
            rows.push([
                f.shown(),
                if let What::Top = f.what { String::new() } else { grouped(f.calls) },
                duration(f.own),
                percent(f.own),
                duration(f.total.time),
                percent(f.total.time),
                f.place(),
            ]);
        }
        out += &table(&rows, &[0, 6]);
        let lines: Vec<&Line> = self.sorted_lines().into_iter().filter(|l| matters(l.total.time)).take(SHOWN).collect();
        if !lines.is_empty() {
            let mut rows = vec![[t!("line", "ligne"), t!("calls", "appels"), t!("time", "temps"), String::new(), String::new()]];
            for l in lines {
                let (name, text) = l.shown();
                rows.push([name, grouped(l.calls), duration(l.total.time), percent(l.total.time), text]);
            }
            out += "\n";
            out += &table(&rows, &[0, 4]);
        }
        out
    }

    fn json(&self, mut doc: Vec<(String, Json)>) -> Json {
        let seconds = |d: Duration| Json::Num((d.as_secs_f64() * 1e6).round() / 1e6);
        let funcs = self.sorted_funcs().into_iter().map(|f| {
            let (kind, span) = match &f.what {
                What::Top => ("program", None),
                What::Func(def) => ("function", Some(def.span)),
                What::Builtin(_) => ("builtin", None),
            };
            let name = match &f.what {
                What::Top => Json::Null,
                What::Func(def) => def.name.map_or(Json::Null, |n| (&*n.name()).into()),
                What::Builtin(b) => b.name.into(),
            };
            let (file, range) = span.and_then(machine::place).unwrap_or((Json::Null, Json::Null));
            obj([
                ("name", name),
                ("kind", kind.into()),
                ("file", file),
                ("range", range),
                ("calls", Json::Num(f.calls as f64)),
                ("own_seconds", seconds(f.own)),
                ("seconds", seconds(f.total.time)),
            ])
        });
        let lines = self.sorted_lines().into_iter().filter_map(|l| {
            let f = source::get(l.file)?;
            let (name, line) = f.shown(l.line);
            Some(obj([
                ("file", name.into()),
                ("line", line.into()),
                ("text", f.line_text(l.line).trim().into()),
                ("calls", Json::Num(l.calls as f64)),
                ("seconds", seconds(l.total.time)),
            ]))
        });
        let more =
            [("measured_seconds", seconds(self.clock)), ("functions", Json::Arr(funcs.collect())), ("lines", Json::Arr(lines.collect()))];
        doc.extend(more.map(|(k, v)| (k.to_string(), v)));
        Json::Obj(doc)
    }
}

impl Func {
    fn shown(&self) -> String {
        match &self.what {
            What::Top => t!("(outside of any function)", "(hors de toute fonction)"),
            What::Func(def) => def.name.map_or_else(|| "fn".to_string(), |n| n.name().to_string()),
            What::Builtin(b) => b.name.to_string(),
        }
    }

    /// Where it is written.
    fn place(&self) -> String {
        match &self.what {
            What::Top => String::new(),
            What::Func(def) => source::get(def.span.file).map_or_else(String::new, |f| {
                let (name, line) = f.shown(f.line_col(def.span.start as usize).0);
                format!("{}:{line}", file_name(name))
            }),
            What::Builtin(_) => t!("of Rythme", "de Rythme"),
        }
    }
}

impl Line {
    /// `file.ry:3`, and the code of the line.
    fn shown(&self) -> (String, String) {
        let Some(f) = source::get(self.file) else { return Default::default() };
        let (name, line) = f.shown(self.line);
        let text = f.line_text(self.line).trim();
        let mut short: String = text.chars().take(60).collect();
        if short.len() < text.len() {
            short.push('…');
        }
        (format!("{}:{line}", file_name(name)), short)
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// `1.234 s`, `12.34 ms`: at most a thousand of the unit.
pub fn duration(d: Duration) -> String {
    let s = d.as_secs_f64();
    if s >= 1.0 {
        format!("{s:.2} s")
    } else {
        format!("{:.2} ms", s * 1000.0)
    }
}

/// `832 040`.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Columns, aligned on the right except those of `left`.
pub fn table<const N: usize>(rows: &[[String; N]], left: &[usize]) -> String {
    let width = |s: &str| diagnostic::display_width(s);
    let widths: [usize; N] = std::array::from_fn(|i| rows.iter().map(|r| width(&r[i])).max().unwrap_or(0));
    let mut out = String::new();
    for r in rows {
        let mut line = String::from(" ");
        for (i, cell) in r.iter().enumerate() {
            let room = " ".repeat(widths[i] - width(cell));
            line += " ";
            line += &if left.contains(&i) { format!("{cell}{room} ") } else { format!("{room}{cell} ") };
        }
        out += line.trim_end();
        out.push('\n');
    }
    out
}
