//! `rythme bench a.ry b.ry -- ARGS`: how long programs take, measured
//! several times, and which one is faster.
//!
//! Each program runs once for nothing (the files get into memory), then they
//! run in turn, so that a computer busy with something else slows them all.
//! The answer is the median. What the other runs say is shown too: from the
//! tenth to the ninetieth in a hundred. Two programs are said to differ only
//! when these do not meet.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::driver::{find_program, Driver};
use crate::io::{err_line, out};
use crate::lsp::json::{obj, Json};
use crate::machine::{self, Format};
use crate::native;
use crate::profile::{duration, table};

/// Without `--runs`: at least the first, at most the second, and no more
/// after this time for each program.
const RUNS: (usize, usize) = (5, 30);
const TIME: Duration = Duration::from_secs(3);
const MOST_RUNS: usize = 10_000;

/// A program to measure.
struct Row {
    file: String,
    /// `rythme build --native` made it.
    native: bool,
    program: PathBuf,
    /// Of `rythme`: `run file.ry`.
    before: Vec<PathBuf>,
    /// What it wrote.
    said: Vec<u8>,
    times: Vec<Duration>,
}

struct Options {
    files: Vec<String>,
    args: Vec<String>,
    runs: Option<usize>,
    native: bool,
    against: Option<String>,
    format: Format,
}

/// The times of a program, in seconds.
#[derive(Clone, Copy)]
struct Times {
    median: f64,
    low: f64,
    high: f64,
}

fn options(args: &[String]) -> Result<Options, i32> {
    let mut words = args.to_vec();
    let format = machine::take_format(&mut words)?;
    let mut o = Options { files: Vec::new(), args: Vec::new(), runs: None, native: false, against: None, format };
    let wrong = |what: String| {
        err_line(&what);
        2
    };
    let mut rest = words.into_iter();
    while let Some(a) = rest.next() {
        let (name, inline) = match a.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (a.as_str(), None),
        };
        match name {
            "--" => o.args = rest.by_ref().collect(),
            "--runs" => {
                let given = inline.or_else(|| rest.next());
                match given.and_then(|n| n.parse().ok()).filter(|n| (1..=MOST_RUNS).contains(n)) {
                    Some(n) => o.runs = Some(n),
                    None => {
                        return Err(wrong(t!(
                            "`--runs` needs a number from 1 to {MOST_RUNS}: how many times to run each program",
                            "`--runs` attend un nombre de 1 à {MOST_RUNS} : combien de fois lancer chaque programme"
                        )))
                    }
                }
            }
            "--against" => match inline.or_else(|| rest.next()) {
                Some(file) => o.against = Some(file),
                None => {
                    return Err(wrong(t!(
                        "`--against` needs a file, written before by `rythme bench --format json`",
                        "`--against` attend un fichier, écrit avant par `rythme bench --format json`"
                    )))
                }
            },
            "--native" if inline.is_none() => o.native = true,
            _ if a.starts_with('-') && a.len() > 1 => {
                return Err(wrong(t!(
                    "unknown option `{a}` for `rythme bench`: see rythme bench --help",
                    "option inconnue `{a}` pour `rythme bench` : voir rythme bench --help"
                )))
            }
            _ => o.files.push(a),
        }
    }
    Ok(o)
}

/// `rythme bench [--runs N] [--native] [--against OLD.json] [--format json]
/// FILE.ry... [-- ARGS...]`.
pub fn command(args: &[String]) -> i32 {
    let mut o = match options(args) {
        Ok(o) => o,
        Err(code) => return code,
    };
    if o.files.is_empty() {
        match crate::project::targets(crate::project::Cmd::Run) {
            Some(Ok(files)) => o.files = files,
            Some(Err(())) => return 1,
            None => {
                err_line(&t!("which file? Example: rythme bench hello.ry", "quel fichier ? Exemple : rythme bench bonjour.ry"));
                return 2;
            }
        }
    }
    let old = match o.against.as_deref().map(read).transpose() {
        Ok(old) => old,
        Err(why) => {
            err_line(&why);
            return 2;
        }
    };
    let aside = match o.native.then(|| crate::builtins::files::private_folder(&crate::io::temp_dir())).transpose() {
        Ok(dir) => dir,
        Err(e) => {
            err_line(&t!("cannot make a folder: {e}", "impossible de créer un dossier : {e}"));
            return 1;
        }
    };
    let rows = measure(&o, aside.as_deref());
    if let Some(dir) = aside {
        let _ = crate::folders::remove_all(&dir);
    }
    let rows = match rows {
        Ok(rows) => rows,
        Err(why) => {
            if let Some(why) = why {
                err_line(&why);
            }
            return 1;
        }
    };
    let slower = old.iter().flatten().any(|(file, native, old)| {
        let now = rows.iter().find(|r| r.file == *file && r.native == *native);
        now.is_some_and(|r| r.found().low > old.high)
    });
    match o.format {
        Format::Json => machine::print(json(&o, &rows, old.as_deref())),
        Format::Text => out(&text(&rows, old.as_deref())),
    }
    i32::from(slower)
}

/// `Err`: what to say, or nothing when it is said already.
fn measure(o: &Options, aside: Option<&Path>) -> Result<Vec<Row>, Option<String>> {
    let cannot = |e: std::io::Error| Some(t!("cannot start the program: {e}", "impossible de lancer le programme : {e}"));
    let rythme = std::env::current_exe().map_err(cannot)?;
    let mut rows = Vec::new();
    for (i, file) in o.files.iter().enumerate() {
        // (With its errors and its warnings, once.)
        let mut driver = Driver::new();
        let path = find_program(file, &o.args).map_err(|d| driver.report(&d)).map_err(|()| None)?;
        driver.load_file(&path).ok_or(None)?;
        let row = |native, program, before| Row { file: file.clone(), native, program, before, said: Vec::new(), times: Vec::new() };
        rows.push(row(false, rythme.clone(), vec!["run".into(), path.clone()]));
        if let Some(dir) = aside {
            let program = dir.join(format!("{i}{}", std::env::consts::EXE_SUFFIX));
            native::build(&path, &program)?;
            rows.push(row(true, program, Vec::new()));
        }
    }
    for row in &mut rows {
        row.said = row.run(&o.args)?.1;
    }
    let (least, most) = o.runs.map_or(RUNS, |n| (n, n));
    let start = Instant::now();
    let time = TIME * rows.len() as u32;
    for n in 0..most {
        if n >= least && start.elapsed() >= time {
            break;
        }
        for row in &mut rows {
            let (time, _) = row.run(&o.args)?;
            row.times.push(time);
        }
    }
    Ok(rows)
}

impl Row {
    /// Runs it once: its time, and what it wrote. An error of the program is
    /// shown: there is nothing to measure.
    fn run(&self, args: &[String]) -> Result<(Duration, Vec<u8>), Option<String>> {
        let cannot = |e: std::io::Error| Some(t!("cannot start the program: {e}", "impossible de lancer le programme : {e}"));
        let mut c = Command::new(&self.program);
        c.args(&self.before).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let start = Instant::now();
        let mut child = c.spawn().map_err(cannot)?;
        let mut errors = child.stderr.take().expect("asked for");
        // (Both are read at once: a program that writes a lot must not wait.)
        let reads = std::thread::spawn(move || {
            let mut all = Vec::new();
            let _ = errors.read_to_end(&mut all);
            all
        });
        let mut said = Vec::new();
        let _ = child.stdout.take().expect("asked for").read_to_end(&mut said);
        let status = child.wait().map_err(cannot)?;
        let time = start.elapsed();
        let errors = reads.join().unwrap_or_default();
        if status.success() {
            return Ok((time, said));
        }
        let shown = String::from_utf8_lossy(&errors).trim_end().to_string();
        let name = self.shown();
        let why =
            t!("`{name}` stops with an error: there is nothing to measure", "`{name}` s'arrête sur une erreur : il n'y a rien à mesurer");
        Err(Some(if shown.is_empty() { why } else { format!("{shown}\n{why}") }))
    }

    fn shown(&self) -> String {
        match self.native {
            true => t!("{} (machine code)", "{} (code machine)", self.file),
            false => self.file.clone(),
        }
    }

    fn found(&self) -> Times {
        let mut all: Vec<f64> = self.times.iter().map(Duration::as_secs_f64).collect();
        all.sort_by(f64::total_cmp);
        let last = all.len() - 1;
        // Between two runs when there is none at this place.
        let at = |part: f64| {
            let place = part * last as f64;
            let (low, high) = (all[place.floor() as usize], all[place.ceil() as usize]);
            low + (high - low) * place.fract()
        };
        Times { median: at(0.5), low: at(0.1), high: at(0.9) }
    }
}

/// The rows of a document that `rythme bench --format json` wrote: the file,
/// whether it is machine code, and its times.
type Old = Vec<(String, bool, Times)>;

fn read(path: &str) -> Result<Old, String> {
    let text = std::fs::read_to_string(path).map_err(|e| t!("cannot read `{path}`: {e}", "impossible de lire `{path}` : {e}"))?;
    let doc = Json::parse(&text).ok().filter(|d| d.get("command").as_str() == Some("bench"));
    let rows = doc.as_ref().map(|d| {
        d.get("programs").as_array().iter().map(|p| {
            let seconds = |key: &str| p.get(key).as_f64();
            let times = Times { median: seconds("median_seconds")?, low: seconds("low_seconds")?, high: seconds("high_seconds")? };
            Some((p.get("file").as_str()?.to_string(), p.get("native").as_bool()?, times))
        })
    });
    rows.and_then(|r| r.collect::<Option<Old>>()).ok_or_else(|| {
        t!("`{path}` was not written by `rythme bench --format json`", "`{path}` n'a pas été écrit par `rythme bench --format json`")
    })
}

/// How `now` compares with `other`: `2.3 times as fast`.
fn compared(now: Times, other: Times) -> String {
    let times = |x: f64| if x < 9.95 { format!("{x:.1}") } else { format!("{x:.0}") };
    let percent = |x: f64| format!("{:.0}", (x - 1.0) * 100.0);
    match () {
        // (Under 10 %, `1.1 times` says too little.)
        _ if now.high < other.low && other.median / now.median < 1.1 => {
            t!("{} % faster", "{} % plus rapide", percent(other.median / now.median))
        }
        _ if now.high < other.low => t!("{} times as fast", "{} fois plus rapide", times(other.median / now.median)),
        _ if now.low > other.high && now.median / other.median < 1.1 => {
            t!("{} % slower", "{} % plus lent", percent(now.median / other.median))
        }
        _ if now.low > other.high => t!("{} times slower", "{} fois plus lent", times(now.median / other.median)),
        _ => t!("no clear difference", "pas de différence nette"),
    }
}

fn seconds(s: f64) -> String {
    duration(Duration::from_secs_f64(s))
}

fn text(rows: &[Row], old: Option<&[(String, bool, Times)]>) -> String {
    let mut all = vec![[t!("program", "programme"), t!("time", "temps"), t!("between", "entre"), String::new()]];
    let first = rows[0].found();
    for (i, r) in rows.iter().enumerate() {
        let now = r.found();
        let said = match old {
            Some(old) => old.iter().find(|o| o.0 == r.file && o.1 == r.native).map_or_else(
                || t!("not measured before", "pas mesuré avant"),
                |o| format!("{} ({} {})", compared(now, o.2), t!("before:", "avant :"), seconds(o.2.median)),
            ),
            None if i == 0 => String::new(),
            None => compared(now, first),
        };
        all.push([r.shown(), seconds(now.median), format!("{} – {}", seconds(now.low), seconds(now.high)), said]);
    }
    let mut out = table(&all, &[0, 3]);
    let n = rows[0].times.len();
    out += &match n {
        1 => t!(
            "\nOne run of each, start included: `--runs 10` says more.\n",
            "\nUn seul lancement de chacun, démarrage compris : `--runs 10` en dit plus.\n"
        ),
        _ => t!(
            "\n{n} runs of each, start included. The time is the median; 8 runs in 10 are in between.\n",
            "\n{n} lancements de chacun, démarrage compris. Le temps est la médiane ; 8 lancements sur 10 sont dans l'intervalle.\n"
        ),
    };
    if rows.iter().any(|r| r.said != rows[0].said) {
        out += &t!("These programs do not print the same thing.\n", "Ces programmes n'affichent pas la même chose.\n");
    }
    out
}

fn json(o: &Options, rows: &[Row], old: Option<&[(String, bool, Times)]>) -> Json {
    let number = |x: f64| Json::Num((x * 1e6).round() / 1e6);
    let programs = rows.iter().map(|r| {
        let now = r.found();
        let before = old.and_then(|old| old.iter().find(|o| o.0 == r.file && o.1 == r.native));
        obj([
            ("file", r.file.as_str().into()),
            ("native", r.native.into()),
            ("median_seconds", number(now.median)),
            ("low_seconds", number(now.low)),
            ("high_seconds", number(now.high)),
            ("runs", Json::Arr(r.times.iter().map(|t| number(t.as_secs_f64())).collect())),
            ("same_output", (r.said == rows[0].said).into()),
            ("median_seconds_before", before.map_or(Json::Null, |b| number(b.2.median))),
        ])
    });
    let args = o.args.iter().map(|a| a.as_str().into()).collect();
    machine::with(machine::head("bench"), vec![("arguments", Json::Arr(args)), ("programs", Json::Arr(programs.collect()))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(times: &[u64]) -> Row {
        let times = times.iter().map(|t| Duration::from_millis(*t)).collect();
        Row { file: "a.ry".into(), native: false, program: PathBuf::new(), before: Vec::new(), said: Vec::new(), times }
    }

    #[test]
    fn the_median_and_what_is_around() {
        let t = row(&[30, 10, 20, 50, 40]).found();
        assert_eq!([t.median, t.low, t.high].map(|x| (x * 1000.0).round()), [30.0, 14.0, 46.0]);
        let t = row(&[7]).found();
        assert_eq!((t.median, t.low, t.high), (0.007, 0.007, 0.007));
    }

    #[test]
    fn a_difference_is_said_when_it_is_clear() {
        let found = |all: &[u64]| row(all).found();
        let (a, near) = (found(&[100, 101, 102, 103, 104]), found(&[103, 104, 105, 106, 107]));
        crate::lang::set(crate::lang::Lang::En);
        assert_eq!(compared(a, near), "no clear difference");
        assert_eq!(compared(a, found(&[200, 204, 208])), "2.0 times as fast");
        assert_eq!(compared(found(&[200, 204, 208]), a), "2.0 times slower");
        assert_eq!(compared(found(&[106, 106, 106]), a), "4 % slower");
        assert_eq!(compared(found(&[3000]), a), "29 times slower");
    }
}
