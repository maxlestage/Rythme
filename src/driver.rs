//! Loads files (and the files they `use`), checks them, runs them, runs tests.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::ast::{FnDef, Item, Stmt, Use};
use crate::check::{self, Knowledge};
use crate::diagnostic::{Diagnostic, Severity};
use crate::interp::{Interp, Mode};
use crate::io::out_line;
use crate::source::Span;
use crate::symbol::{Sym, SymMap};
use crate::value::Value;
use crate::{lexer, parser, source, suggest};

/// The error was already shown to the user.
#[derive(Debug)]
pub struct Reported;

/// The folder `base` followed by the path written in `use`. Its parts,
/// separated by `/` (or `\`), are added one by one, `..` going up a folder,
/// so that the same program works on every system.
pub(crate) fn join_use(base: &Path, p: &str) -> PathBuf {
    if Path::new(p).is_absolute() {
        return PathBuf::from(p);
    }
    let mut path = base.to_path_buf();
    for part in p.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." if path.file_name().is_some() => {
                path.pop();
            }
            part => path.push(part),
        }
    }
    path
}

/// `path` is a folder: a message that lists the Rythme files inside it.
pub fn folder_error(path: &Path) -> Diagnostic {
    let shown = path.display();
    let mut d = Diagnostic::error("E017", t!("`{shown}` is a folder, not a file", "`{shown}` est un dossier, pas un fichier"));
    let mut files: Vec<String> = std::fs::read_dir(path)
        .map(|entries| entries.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".ry")).collect())
        .unwrap_or_default();
    files.sort();
    if !files.is_empty() {
        let list: Vec<String> = files.iter().take(5).map(|f| format!("`{}`", path.join(f).display())).collect();
        d = d.help(t!("give a file inside it, like {}", "donnez un fichier qu'il contient, comme {}", list.join(", ")));
    }
    d
}

/// Finds the program file, adding `.ry` if needed.
pub fn find_script(name: &str) -> Result<PathBuf, Box<Diagnostic>> {
    let path = PathBuf::from(name);
    if path.is_file() {
        return Ok(path);
    }
    if path.is_dir() {
        let mut d = folder_error(&path);
        if let Some(help) = crate::project::folder_help(&path) {
            d.helps.insert(0, help);
        }
        return Err(d.boxed());
    }
    let with_ext = PathBuf::from(format!("{name}.ry"));
    if path.extension().is_none() && with_ext.is_file() {
        return Ok(with_ext);
    }
    if let Some(d) = crate::project::missing_entry(name) {
        return Err(d);
    }
    let mut d = Diagnostic::error("E017", t!("file `{name}` not found", "fichier `{name}` introuvable"));
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let wanted = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    let files: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| entries.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".ry")).collect())
        .unwrap_or_default();
    if let Some(best) = suggest::closest(&wanted, files.iter().map(|s| s.as_str())) {
        d = d.help(t!("did you mean `{}`?", "vouliez-vous dire `{}` ?", dir.join(best).display()));
    } else if let Ok(cwd) = std::env::current_dir() {
        d = d.note(t!("current folder: {}", "dossier actuel : {}", cwd.display()));
    }
    Err(d.boxed())
}

/// Finds the program to run with these arguments. In a project, a first word
/// that names no file was probably an argument for its program: says how to give it.
pub fn find_program(name: &str, args: &[String]) -> Result<PathBuf, Box<Diagnostic>> {
    find_script(name).map_err(|mut d| {
        if d.helps.is_empty() {
            d.helps.extend(crate::project::arguments_help(name, args));
        }
        d
    })
}

/// Reads a source file, explaining in the user's language why it cannot be read.
pub fn read_source(path: &Path) -> Result<String, Box<Diagnostic>> {
    if let Some(src) = crate::standalone::source(path) {
        return Ok(src);
    }
    let shown = path.display();
    if path.is_dir() {
        return Err(folder_error(path).boxed());
    }
    let bytes = std::fs::read(path).map_err(|e| {
        let msg = match e.kind() {
            std::io::ErrorKind::NotFound => t!("file `{shown}` not found", "fichier `{shown}` introuvable"),
            std::io::ErrorKind::PermissionDenied => {
                t!("no permission to read the file `{shown}`", "pas la permission de lire le fichier `{shown}`")
            }
            _ => t!("cannot read the file `{shown}`: {e}", "impossible de lire le fichier `{shown}` : {e}"),
        };
        Diagnostic::error("E017", msg).boxed()
    })?;
    String::from_utf8(bytes).map_err(|e| {
        let bytes = e.as_bytes();
        let at = e.utf8_error().valid_up_to();
        let line = bytes[..at].iter().filter(|&&b| b == b'\n').count() + 1;
        let mut d = Diagnostic::error(
            "E017",
            t!(
                "the file `{shown}` is not text in the UTF-8 encoding (unexpected byte on line {line})",
                "le fichier `{shown}` n'est pas du texte dans l'encodage UTF-8 (octet inattendu à la ligne {line})"
            ),
        );
        if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
            d = d.note(t!("it looks like it was saved in UTF-16", "il semble avoir été enregistré en UTF-16"));
        }
        d.help(t!(
            "save it again with the UTF-8 encoding (most editors have it in \"Save as\" or in the status bar)",
            "enregistrez-le à nouveau avec l'encodage UTF-8 (la plupart des éditeurs le proposent dans « Enregistrer sous » ou dans la barre d'état)"
        ))
        .boxed()
    })
}

/// A file loaded in a namespace (see `Module::ns`), by its canonical path.
pub type UnitKey = (PathBuf, u32);

pub struct Module {
    pub path: Option<PathBuf>,
    pub items: Vec<Item>,
    /// The files it uses without a name (`use "x.ry"`), in its namespace.
    pub deps: Vec<UnitKey>,
    /// The files it uses with a name (`use geometry`), with that name.
    pub named: Vec<(Sym, UnitKey)>,
    /// Where its top-level names live: 0 for the program and the files it
    /// uses without a name; each file used with a name has its own, shared
    /// with the files it uses without a name.
    pub ns: u32,
    /// Its number, for its private names; `None` for the program itself,
    /// whose private names are simply its own.
    pub unit: Option<u32>,
    /// Its path as shown in messages.
    pub file: Rc<str>,
    /// The files that its own `use`s name, with or without a name.
    uses: Vec<UnitKey>,
    /// In the REPL, a fingerprint of its text, to see that the file has changed.
    text: String,
}

/// Which problems were already shown: the file, the code, the place, the message.
pub type Shown = HashSet<(Option<PathBuf>, &'static str, Option<u32>, String)>;

/// The definitions of the top-level names of a program, by stored name: the
/// file, the place in it, and how its names are stored.
#[derive(Default)]
pub struct Definitions(HashMap<Sym, (Rc<Module>, usize, crate::compile::Names)>);

/// A program loaded again by a worker, for its tasks (see [`crate::tasks`]).
struct ForTasks {
    driver: Driver,
    lets: Definitions,
}

impl crate::tasks::Loaded for ForTasks {
    fn interp(&mut self) -> &mut Interp {
        &mut self.driver.interp
    }

    fn make(&mut self, stored: Sym) -> Result<(), Box<Diagnostic>> {
        self.driver.make(&self.lets, stored)
    }
}

fn load_for_tasks(p: &crate::tasks::Program, prepare: &dyn Fn(&mut Interp)) -> Option<Box<dyn crate::tasks::Loaded>> {
    let mut driver = Driver::new();
    driver.quiet = true;
    prepare(&mut driver.interp);
    let module = driver.load_source(&p.name, &p.src, p.path.clone(), &p.base)?;
    let lets = driver.definitions(&module);
    Some(Box::new(ForTasks { driver, lets }))
}

pub struct Driver {
    pub interp: Interp,
    modules: HashMap<UnitKey, Rc<Module>>,
    executed: HashSet<UnitKey>,
    /// The files being loaded, each one used by the one before.
    loading: Vec<(PathBuf, Rc<str>)>,
    /// The namespace of each file used with a name.
    namespaces: HashMap<PathBuf, u32>,
    units: u32,
    /// In the REPL, the files used with a name by earlier inputs.
    repl_modules: Vec<(Sym, UnitKey)>,
    pub color: bool,
    pub errors: usize,
    pub warnings: usize,
    /// In the REPL, names can be defined again.
    pub repl: bool,
    /// The values of the lines of a file are shown (`rythme steps`).
    pub shows_values: bool,
    /// The function defined by the previous REPL input: typing `fn fib(0) = 0`
    /// then `fn fib(n) = ...` gives one function with two definitions.
    last_repl_fn: Option<Rc<FnDef>>,
    /// The next source read has a tail from somewhere else (see
    /// [`source::add_with_tail`]): where it starts, and its name.
    pub tail: Option<(usize, String)>,
    /// Shows no message (the workers of tasks load the program again).
    pub quiet: bool,
    /// Counts the warnings without showing them (a program made by `rythme
    /// build` showed them to its author).
    pub hide_warnings: bool,
    /// `rythme run`: from an unknown function after a dot (W005) on, the
    /// warnings are shown just before the program writes or reads something:
    /// the same mistake may stop it first (E003), which is then said once.
    pub hold_warnings: bool,
    /// When `Some`, each `use` found: the file that has it, the path written
    /// and the file it names, as canonical paths (for `rythme build`).
    pub used: Option<Vec<(PathBuf, String, PathBuf)>>,
    /// With `shown`, each problem reported while loading (a problem of a used
    /// file is its own, not the program's).
    pub found: Vec<Found>,
    /// When `Some`, a problem already in it is counted but not shown again
    /// (`rythme check` of several files that use each other).
    pub shown: Option<Shown>,
    /// In the REPL, the session before the files read again after a change
    /// run: it comes back if they stop with an error.
    before: Option<Before>,
}

/// See `Driver::before`; `files`: the files read again.
struct Before {
    modules: HashMap<UnitKey, Rc<Module>>,
    executed: HashSet<UnitKey>,
    repl_modules: Vec<(Sym, UnitKey)>,
    names: crate::interp::Kept,
    files: String,
}

/// A problem of a file (see `Driver::found`).
pub struct Found {
    pub path: PathBuf,
    /// The file, as shown in messages.
    pub file: Rc<str>,
    pub severity: Severity,
    /// It was in `shown` already.
    pub again: bool,
}

impl Default for Driver {
    fn default() -> Self {
        Self::new()
    }
}

impl Driver {
    pub fn new() -> Driver {
        Driver {
            interp: Interp::new(),
            modules: HashMap::new(),
            executed: HashSet::new(),
            loading: Vec::new(),
            namespaces: HashMap::new(),
            units: 0,
            repl_modules: Vec::new(),
            color: crate::diagnostic::use_color(),
            errors: 0,
            warnings: 0,
            repl: false,
            shows_values: false,
            last_repl_fn: None,
            tail: None,
            quiet: false,
            hide_warnings: false,
            hold_warnings: false,
            used: None,
            found: Vec::new(),
            shown: None,
            before: None,
        }
    }

    pub fn report(&mut self, d: &Diagnostic) {
        match d.severity {
            Severity::Error => self.errors += 1,
            Severity::Warning => self.warnings += 1,
        }
        if let Some(shown) = &mut self.shown {
            let loading = self.loading.last();
            let path = loading.map(|(p, _)| p.clone());
            let again = !shown.insert((path, d.code, d.span.map(|s| s.start), d.message.clone()));
            self.found.extend(loading.map(|(p, f)| Found { path: p.clone(), file: f.clone(), severity: d.severity, again }));
            if again {
                return;
            }
        }
        if self.quiet || self.hide_warnings && d.severity == Severity::Warning {
            return;
        }
        if self.hold_warnings && d.severity == Severity::Warning && (d.code == "W005" || crate::io::holding()) {
            crate::io::hold(d.span, format!("{}\n", d.render(self.color)));
            return;
        }
        if let Some(at) = d.span.filter(|_| d.code == "E003") {
            crate::io::forget_held(at);
        }
        crate::diagnostic::show(d, self.color);
    }

    pub fn parse(&mut self, name: &str, src: &str) -> Result<Vec<Item>, Box<Diagnostic>> {
        let file = match self.tail.take() {
            Some((at, tail)) => source::add_with_tail(name, src, at, &tail),
            None => source::add(name, src),
        };
        let lexed = lexer::lex(src, file)?;
        parser::parse(lexed)
    }

    /// Like `load_file`, but reads the file again even if it was loaded before
    /// (the REPL's `:load` after the file was edited).
    pub fn reload_file(&mut self, path: &Path) -> Option<Rc<Module>> {
        let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        self.modules.remove(&(canon.clone(), 0));
        self.executed.remove(&(canon, 0));
        self.load_file(path)
    }

    /// Parses and checks a program and the files it uses, reporting any problem.
    pub fn load_file(&mut self, path: &Path) -> Option<Rc<Module>> {
        if !self.repl && !self.quiet && self.loading.is_empty() {
            if let Ok(src) = read_source(path) {
                let base = path.parent().map(Path::to_path_buf).unwrap_or_default();
                let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
                let name = crate::standalone::shown(path);
                crate::tasks::set_program(Some(crate::tasks::Program { name, src, path: Some(canon), base, load: load_for_tasks }));
            }
        }
        self.load_unit(path, 0, false)
    }

    /// Parses and checks a file in the namespace `ns`; `used` when a `use`
    /// asks for it (its private names then stay its own).
    fn load_unit(&mut self, path: &Path, ns: u32, used: bool) -> Option<Rc<Module>> {
        let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let key = (canon.clone(), ns);
        if let Some(m) = self.modules.get(&key) {
            return Some(m.clone());
        }
        let src = match read_source(path) {
            Ok(s) => s,
            Err(d) => {
                self.report(&d);
                return None;
            }
        };
        let base = path.parent().map(Path::to_path_buf).unwrap_or_default();
        let shown = crate::standalone::shown(path);
        self.loading.push((canon.clone(), Rc::from(shown.as_str())));
        let m = self.load_in(&shown, &src, Some(canon), &base, ns, used);
        self.loading.pop();
        let m = m?;
        self.modules.insert(key, m.clone());
        Some(m)
    }

    /// Parses and checks source code. `base` is the folder used to find `use`d files.
    pub fn load_source(&mut self, name: &str, src: &str, path: Option<PathBuf>, base: &Path) -> Option<Rc<Module>> {
        if !self.quiet {
            let program = (!self.repl && self.tail.is_none()).then(|| crate::tasks::Program {
                name: name.to_string(),
                src: src.to_string(),
                path: path.clone(),
                base: base.to_path_buf(),
                load: load_for_tasks,
            });
            crate::tasks::set_program(program);
        }
        if !self.repl {
            return self.load_in(name, src, path, base, 0, false);
        }
        // A `use` typed again may read changed files again: when they have
        // errors, the session keeps what it had.
        let before = (self.modules.clone(), self.executed.clone());
        let repl_modules = self.repl_modules.clone();
        self.before = None;
        let m = self.load_in(name, src, path, base, 0, false);
        if m.is_none() {
            (self.modules, self.executed) = before;
            return None;
        }
        let mut again: Vec<Rc<str>> = Vec::new();
        for (key, old) in &before.0 {
            match self.modules.get(key) {
                Some(new) if Rc::ptr_eq(new, old) => {}
                Some(new) => again.push(new.file.clone()),
                // Forgotten, and no longer used by the new version: other files may use it.
                None => {
                    if before.1.contains(key) {
                        self.executed.insert(key.clone());
                    }
                    self.modules.insert(key.clone(), old.clone());
                }
            }
        }
        again.sort();
        again.dedup();
        if !again.is_empty() {
            let files = again.iter().map(|f| crate::project::shown(Path::new(&**f))).collect::<Vec<_>>().join(", ");
            out_line(&t!("(read again after a change: {files})", "(relu après un changement : {files})"));
            let (modules, executed) = before;
            self.before = Some(Before { modules, executed, repl_modules, names: self.interp.keep(), files });
        }
        m
    }

    /// In the REPL, `use geo` typed again after geo.ry (or a file it uses)
    /// was edited: forgets the changed files, so that they are read again.
    fn forget_changed(&mut self, key: &UnitKey) {
        let mut changed = HashMap::new();
        self.find_changed(key, &mut changed);
        for (k, _) in changed.into_iter().filter(|(_, changed)| *changed) {
            self.modules.remove(&k);
            self.executed.remove(&k);
        }
    }

    /// Has this loaded file changed since it was read, or a file it uses?
    fn find_changed(&self, key: &UnitKey, seen: &mut HashMap<UnitKey, bool>) -> bool {
        if let Some(known) = seen.get(key) {
            return *known;
        }
        let Some(m) = self.modules.get(key) else { return false };
        seen.insert(key.clone(), false);
        let mut changed = std::fs::read_to_string(&key.0).map_or(true, |src| crate::project::fingerprint(&src) != m.text);
        for k in &m.uses {
            changed |= self.find_changed(k, seen);
        }
        seen.insert(key.clone(), changed);
        changed
    }

    fn load_in(&mut self, name: &str, src: &str, path: Option<PathBuf>, base: &Path, ns: u32, used: bool) -> Option<Rc<Module>> {
        let mut items = match self.parse(name, src) {
            Ok(items) => items,
            Err(d) => {
                self.report(&d);
                return None;
            }
        };
        let mut deps: Vec<(UnitKey, Span)> = Vec::new();
        let mut named: Vec<(Sym, UnitKey)> = if self.repl { self.repl_modules.clone() } else { Vec::new() };
        let mut named_at: HashMap<Sym, (PathBuf, Rc<str>)> = HashMap::new();
        let mut uses: Vec<UnitKey> = Vec::new();
        let typed = self.repl && self.loading.is_empty();
        let mut ok = true;
        for item in &items {
            let Item::Use(u) = item else { continue };
            let Some(dep_path) = self.resolve_use(u, base) else {
                ok = false;
                continue;
            };
            // Modules are known by their canonical path; they are read through the
            // path written in the code (shorter in messages, and on Windows a
            // canonical path does not accept `/` in the paths joined to it).
            let dep = dep_path.canonicalize().unwrap_or_else(|_| dep_path.clone());
            if self.interp.sandboxed && !is_rythme_file(&dep) {
                self.report(&not_in_sandbox(u));
                ok = false;
                continue;
            }
            if let (Some(used), Some(from)) = (&mut self.used, &path) {
                used.push((from.clone(), u.path.to_string(), dep.clone()));
            }
            if let Some(i) = self.loading.iter().position(|(p, _)| *p == dep) {
                let chain: Vec<Rc<str>> = self.loading[i..].iter().map(|(_, f)| f.clone()).collect();
                self.report(&use_cycle(u, &chain));
                ok = false;
                continue;
            }
            let Some((n, nspan)) = u.name else {
                if typed {
                    self.forget_changed(&(dep.clone(), ns));
                }
                uses.push((dep.clone(), ns));
                match self.load_unit(&dep_path, ns, true) {
                    Some(_) => deps.push(((dep, ns), u.span)),
                    None => ok = false,
                }
                continue;
            };
            let shown: Rc<str> = Rc::from(dep_path.display().to_string());
            if let Some((other, other_shown)) = named_at.get(&n) {
                if *other != dep {
                    self.report(&same_module_name(n, nspan, other_shown, &shown));
                    ok = false;
                    continue;
                }
            }
            named_at.insert(n, (dep.clone(), shown));
            let next = self.namespaces.len() as u32 + 1;
            let dep_ns = *self.namespaces.entry(dep.clone()).or_insert(next);
            if typed {
                self.forget_changed(&(dep.clone(), dep_ns));
            }
            uses.push((dep.clone(), dep_ns));
            match self.load_unit(&dep_path, dep_ns, true) {
                Some(_) => {
                    named.retain(|(m, _)| *m != n);
                    named.push((n, (dep, dep_ns)));
                }
                None => ok = false,
            }
        }
        if !ok {
            return None;
        }
        let names: HashSet<Sym> = named.iter().map(|(n, _)| *n).collect();
        crate::modules::qualify(&mut items, &names);
        if !typed {
            // A file read again replaces its function: it does not add a definition to it.
            self.last_repl_fn = None;
        }
        let repl_fn = if self.repl { self.merge_repl_definitions(&mut items) } else { None };
        let mut know = Knowledge::from_interp(&self.interp);
        // What the files used with a name know: only built-ins (a copy, made
        // only when there are such files).
        let base_know = if named.is_empty() { None } else { Some(know.clone()) };
        let mut seen = HashSet::new();
        let mut origin: HashMap<Sym, Rc<str>> = HashMap::new();
        let mut twice = Vec::new();
        for (d, span) in &deps {
            let before = seen.clone();
            self.add_dep_knowledge(d, &mut know, &mut seen);
            // The same name from two used files: which one wins would depend on their order.
            for k in seen.difference(&before) {
                let Some(m) = self.modules.get(k) else { continue };
                for (s, _) in crate::modules::top_names(&m.items) {
                    if crate::modules::is_private(s) {
                        continue;
                    }
                    match origin.get(&s) {
                        Some(f) if **f != *m.file => twice.push(defined_twice(s, *span, f, &m.file)),
                        _ => {
                            origin.insert(s, m.file.clone());
                        }
                    }
                }
            }
        }
        for d in &twice {
            self.report(d);
        }
        if !twice.is_empty() {
            return None;
        }
        if let Some(base_know) = &base_know {
            for (n, key) in &named {
                self.add_module_knowledge(*n, key, base_know, &mut know);
            }
        }
        if !self.repl {
            crate::modules::name_promises(&mut items, &names, |s| know.globals.contains_key(&s));
        }
        crate::modules::name_jumps(&mut items, |s| know.globals.contains_key(&s));
        know.last_is_lost = path.is_some() && !self.repl && !self.shows_values;
        know.all_is_shown = self.shows_values;
        let mut diags = check::check(&items, &know, self.repl);
        // (Errors first: the last lines are perhaps not written yet.)
        if let Some(file) = path.as_ref().filter(|_| !used && !self.repl && !self.shows_values && !diags.iter().any(|d| d.is_error())) {
            diags.extend(check::main_never_called(&items).filter(|_| !used_nearby(file)));
        }
        if diags.iter().any(|d| matches!(d.code, "E003" | "E027")) {
            // A name defined by another file of the folder: say which one.
            let mut skip: Vec<PathBuf> = seen.iter().map(|(p, _)| p.clone()).collect();
            skip.extend(named.iter().map(|(_, (p, _))| p.clone()));
            skip.extend(path.clone());
            know.nearby = nearby_names(base, &skip);
            if !know.nearby.files.is_empty() {
                diags = check::check(&items, &know, self.repl);
            }
        }
        diags.sort_by_key(|d| (d.severity != Severity::Error, d.span.map(|s| (s.file, s.start))));
        let failed = diags.iter().any(|d| d.is_error());
        for d in &diags {
            self.report(d);
        }
        if failed {
            return None;
        }
        if self.repl {
            self.last_repl_fn = repl_fn;
            self.repl_modules = named.clone();
        }
        let unit = used.then(|| {
            self.units += 1;
            self.units
        });
        let deps = deps.into_iter().map(|(k, _)| k).collect();
        let text = if self.repl { crate::project::fingerprint(src) } else { String::new() };
        Some(Rc::new(Module { path, items, deps, named, ns, unit, file: Rc::from(name), uses, text }))
    }

    /// In the REPL, a lone `fn` with the same name and number of parameters as
    /// the function typed just before adds a definition to it instead of
    /// replacing it. Returns the function this input defines, if any.
    fn merge_repl_definitions(&mut self, items: &mut [Item]) -> Option<Rc<FnDef>> {
        let [Item::Stmt(Stmt::Fn(def))] = items else { return None };
        let Some(prev) = &self.last_repl_fn else { return Some(def.clone()) };
        // (With default values, a function has one definition: the last one typed.)
        if prev.name != def.name || prev.arity != def.arity || !prev.defaults().is_empty() || !def.defaults().is_empty() {
            return Some(def.clone());
        }
        let mut clauses = prev.clauses.clone();
        clauses.extend(def.clauses.iter().cloned());
        let merged = Rc::new(FnDef {
            name: def.name,
            clauses,
            arity: def.arity,
            doc: prev.doc.clone().or_else(|| def.doc.clone()),
            span: prev.span,
            is_async: prev.is_async || def.is_async,
        });
        let (name, n) = (def.name.map(|s| s.to_string()).unwrap_or_default(), merged.clauses.len());
        out_line(&t!(
            "(`{name}` now has {n} definitions, tried in order; :reset to start again)",
            "(`{name}` a maintenant {n} définitions, essayées dans l'ordre ; :reset pour recommencer)"
        ));
        *def = merged.clone();
        Some(merged)
    }

    /// Adds what a file used without a name defines (and the files it uses
    /// without a name), once each.
    fn add_dep_knowledge(&self, dep: &UnitKey, know: &mut Knowledge, seen: &mut HashSet<UnitKey>) {
        if !seen.insert(dep.clone()) {
            return;
        }
        if let Some(m) = self.modules.get(dep) {
            for d in &m.deps {
                self.add_dep_knowledge(d, know, seen);
            }
            know.add_used_items(&m.items, &m.file);
        }
    }

    /// Adds what the file used as `name` defines, known as `name.area`.
    fn add_module_knowledge(&self, name: Sym, key: &UnitKey, base: &Knowledge, know: &mut Knowledge) {
        let Some(m) = self.modules.get(key) else { return };
        let mut inside = base.clone();
        let mut seen = HashSet::new();
        for d in &m.deps {
            self.add_dep_knowledge(d, &mut inside, &mut seen);
        }
        inside.add_items(&m.items);
        let mut items: Vec<&[Item]> = vec![&m.items];
        for k in &seen {
            if let Some(dm) = self.modules.get(k) {
                items.push(&dm.items);
            }
        }
        know.add_module(name, m.file.clone(), &inside, &items);
    }

    fn resolve_use(&mut self, u: &Use, base: &Path) -> Option<PathBuf> {
        match find_use(u, base) {
            Ok(path) => Some(path),
            Err(d) => {
                self.report(&d);
                None
            }
        }
    }

    /// The public top-level names (and type names) of the files of namespace `ns`.
    fn namespace_names(&self, ns: u32) -> Vec<Sym> {
        let mut out = Vec::new();
        for ((_, n), m) in &self.modules {
            if *n != ns {
                continue;
            }
            let names = crate::modules::top_names(&m.items).into_iter().map(|(s, _)| s);
            out.extend(names.filter(|s| !crate::modules::is_private(*s)));
            out.extend(m.items.iter().filter_map(|it| if let Item::Type(t) = it { Some(t.name) } else { None }));
        }
        out
    }

    /// How the interpreter stores the top-level names of a file (see `compile::Names`).
    fn names_of(&self, m: &Module) -> crate::compile::Names {
        let mut map = SymMap::default();
        if m.ns != 0 {
            let prefix = m.ns.to_string();
            for s in self.namespace_names(m.ns) {
                map.insert(s, Sym::stored(&prefix, s));
            }
        }
        if let Some(unit) = m.unit {
            let prefix = format!("p{unit}");
            for (s, _) in crate::modules::top_names(&m.items) {
                if crate::modules::is_private(s) {
                    map.insert(s, Sym::stored(&prefix, s));
                }
            }
        }
        for (n, (_, ns)) in &m.named {
            let prefix = ns.to_string();
            for s in self.namespace_names(*ns) {
                map.insert(Sym::new(&format!("{n}.{s}")), Sym::stored(&prefix, s));
            }
        }
        Rc::new(map)
    }

    /// Runs a checked module, after the modules it uses.
    pub fn execute(&mut self, m: &Rc<Module>, mode: Mode) -> Result<Option<Value>, Reported> {
        self.prepare(m, mode)?;
        match self.interp.exec_items(&m.items, mode) {
            Ok(v) => Ok(v),
            Err(d) => {
                self.report(&d);
                Err(Reported)
            }
        }
    }

    /// Runs the modules that a checked module uses, and makes the interpreter
    /// ready to run its own items (`execute` without the items themselves).
    pub fn prepare(&mut self, m: &Rc<Module>, mode: Mode) -> Result<(), Reported> {
        let before = self.before.take();
        let done = self.run_used(m, mode);
        if let (Err(_), Some(before)) = (&done, before) {
            // The new version of a file stopped: the session keeps the old one.
            (self.modules, self.executed, self.repl_modules) = (before.modules, before.executed, before.repl_modules);
            self.interp.put_kept(before.names);
            let files = before.files;
            out_line(&t!("(the old version is kept: {files})", "(l'ancienne version est gardée : {files})"));
        }
        done?;
        if let Some(p) = &m.path {
            self.executed.insert((p.clone(), m.ns));
        }
        if !self.repl {
            self.interp.values.clear();
        }
        self.interp.names = self.names_of(m);
        let interp = &self.interp;
        crate::help::note_types(&m.items, |s| interp.stored(s));
        Ok(())
    }

    /// Runs the files that a checked module uses, those that did not run yet.
    fn run_used(&mut self, m: &Rc<Module>, mode: Mode) -> Result<(), Reported> {
        for dep in m.deps.iter().chain(m.named.iter().map(|(_, k)| k)) {
            if self.executed.contains(dep) {
                continue;
            }
            self.executed.insert(dep.clone());
            if let Some(dm) = self.modules.get(dep).cloned() {
                // A file changes its own names only, not those of a session.
                let session = std::mem::take(&mut self.interp.values);
                let done = self.execute(&dm, mode);
                self.interp.values = session;
                done?;
            }
        }
        Ok(())
    }

    /// Makes a checked module ready for its tasks: its types and functions
    /// are defined, and those of the files it uses, but no line of them runs.
    /// Gives the definitions of its top-level names (see [`Driver::make`]).
    pub fn definitions(&mut self, m: &Rc<Module>) -> Definitions {
        let mut lets = Definitions::default();
        self.define_only(m, &mut lets);
        lets
    }

    fn define_only(&mut self, m: &Rc<Module>, lets: &mut Definitions) {
        for dep in m.deps.iter().chain(m.named.iter().map(|(_, k)| k)) {
            if self.executed.insert(dep.clone()) {
                if let Some(dm) = self.modules.get(dep).cloned() {
                    self.define_only(&dm, lets);
                }
            }
        }
        self.interp.names = self.names_of(m);
        self.interp.define_items(&m.items);
        for (i, item) in m.items.iter().enumerate() {
            if let Item::Stmt(Stmt::Let(pat, _)) = item {
                let mut names = Vec::new();
                pat.bindings(&mut names);
                for (s, _) in names {
                    lets.0.insert(self.interp.stored(s), (m.clone(), i, self.interp.names.clone()));
                }
            }
        }
    }

    /// Runs the definition of the name `stored`, without showing anything.
    fn make(&mut self, lets: &Definitions, stored: Sym) -> Result<(), Box<Diagnostic>> {
        let Some((m, i, names)) = lets.0.get(&stored) else { return Ok(()) };
        let Item::Stmt(Stmt::Let(pat, e)) = &m.items[*i] else { return Ok(()) };
        let it = &mut self.interp;
        let around = std::mem::replace(&mut it.names, names.clone());
        let done = crate::io::captured_by(|| it.eval_top(e).and_then(|v| it.bind_global(pat, v))).0;
        it.names = around;
        done
    }

    /// Runs the collected tests and prints a summary. Returns true if all passed.
    pub fn run_tests(&mut self) -> bool {
        let (_, failed) = self.run_tests_counted();
        failed == 0
    }

    /// Runs the collected tests and prints a summary. Returns the number of
    /// tests and the number of failed ones (see [`crate::testing`]).
    pub fn run_tests_counted(&mut self) -> (usize, usize) {
        let options = crate::testing::Options { seed: self.interp.property_seed, ..Default::default() };
        crate::testing::run_and_summarize(self, &options)
    }

    /// The files loaded so far, as modules (the debugger finds its lines there).
    pub fn modules(&self) -> Vec<Rc<Module>> {
        self.modules.values().cloned().collect()
    }

    /// The files loaded so far: the program and the files it uses.
    pub fn loaded_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = self.modules.keys().map(|(p, _)| p.clone()).collect();
        files.sort();
        files.dedup();
        files
    }
}

/// The file named by `use`, looked for in the folder `base`, or an error
/// explaining that it is missing (also used by the language server).
pub fn find_use(u: &Use, base: &Path) -> Result<PathBuf, Box<Diagnostic>> {
    let (p, span) = (&*u.path, u.span);
    // In a program made by `rythme build`, the table of its files says.
    if let Some(found) = crate::standalone::resolve(p, base) {
        return Ok(found);
    }
    let mut path = join_use(base, p);
    if path.extension().is_none() {
        path.set_extension("ry");
    }
    if path.is_file() {
        return Ok(path);
    }
    // `use mathlib/vectors`: a file of a package of the project.
    if let Some(found) = crate::project::resolve_use(p, base, u.path_span) {
        return found;
    }
    for dir in [&path, &join_use(base, p)] {
        if dir.is_dir() {
            return Err(folder_error(dir).at(span).boxed());
        }
    }
    let shown = if u.short { p.trim_end_matches(".ry") } else { p };
    let mut d = Diagnostic::error("E017", t!("file `{p}` not found", "fichier `{p}` introuvable")).at(u.path_span).note(t!(
        "looked for: {}",
        "cherché : {}",
        path.display()
    ));
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let wanted = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    // `use model` in src/io/, for the file src/model.ry.
    if let Some(right) = crate::project::path_from(p, base) {
        let right = if u.short { format!("use {right}") } else { format!("use \"{right}.ry\"") };
        return Err(d
            .help(t!("this file is elsewhere: write `{right}`", "ce fichier est ailleurs : écrivez `{right}`"))
            .help(t!(
                "the path is relative to the folder of the file that contains `use`",
                "le chemin est relatif au dossier du fichier qui contient `use`"
            ))
            .boxed());
    }
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(if dir.as_os_str().is_empty() { Path::new(".") } else { &dir }) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.ends_with(".ry") {
                files.push(name);
            }
        }
    }
    files.sort();
    // In the form it was written: `use geometry` or `use "geometry.ry"`.
    let written = |f: &str| {
        let folder = shown.rsplit_once('/').map(|(d, _)| format!("{d}/")).unwrap_or_default();
        if u.short {
            format!("use {folder}{}", f.trim_end_matches(".ry"))
        } else {
            format!("use \"{folder}{f}\"")
        }
    };
    // (Not the file that contains this `use`.)
    let itself = source::get(span.file).and_then(|f| Path::new(&f.name).file_name().map(|n| n.to_string_lossy().to_string()));
    let others = files.iter().filter(|f| shown.contains('/') || itself.as_ref() != Some(f));
    // `use csv`: a library elsewhere, functions of the language here.
    let library = suggest::library_hint(shown).filter(|_| u.short);
    if let Some(h) = library {
        d = d.help(h);
    } else if let Some(best) = suggest::closest(&wanted, others.map(|s| s.as_str())) {
        let best = written(&best);
        d = d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?"));
    } else if !files.is_empty() {
        let list: Vec<String> = files.iter().take(8).map(|f| format!("`{f}`")).collect();
        let more = if files.len() > 8 { ", ..." } else { "" };
        d = d.note(t!("the Rythme files there are: {}{more}", "les fichiers Rythme de ce dossier sont : {}{more}", list.join(", ")));
    }
    d = d.help(t!(
        "the path is relative to the folder of the file that contains `use`",
        "le chemin est relatif au dossier du fichier qui contient `use`"
    ));
    if let Some(help) = crate::project::package_help(p, base) {
        d = d.help(help);
    }
    match crate::project::use_hint(p, base) {
        Some(Ok(help)) => d = d.help(help),
        Some(Err(note)) => d = d.note(note),
        None => {}
    }
    Err(d.boxed())
}

/// Is this the path of a Rythme file (`.ry`)?
pub(crate) fn is_rythme_file(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ry"))
}

/// The error for a `use` that names another file than a program, in the
/// sandbox: the errors of a file show its lines, and it may hold a secret.
fn not_in_sandbox(u: &Use) -> Diagnostic {
    let p = &u.path;
    Diagnostic::error(
        "E017",
        t!(
            "`{p}` is not a Rythme file: in the sandbox (`--sandbox`), `use` reads only files that end with `.ry`",
            "`{p}` n'est pas un fichier Rythme : dans le bac à sable (`--sandbox`), `use` ne lit que les fichiers qui finissent par `.ry`"
        ),
    )
    .at(u.path_span)
    .help(t!("run the program yourself: rythme file.ry", "lancez le programme vous-même : rythme fichier.ry"))
}

/// The error for a `use` when files use each other in a circle: `chain` is
/// the file used, then each file used by the one before, up to the file that
/// contains this `use`.
pub fn use_cycle(u: &Use, chain: &[Rc<str>]) -> Diagnostic {
    let d = match chain {
        [] | [_] => {
            let p = &u.path;
            Diagnostic::error("E017", t!("`{p}` uses itself", "`{p}` s'utilise lui-même"))
        }
        [first, .., last] => {
            let d =
                Diagnostic::error("E017", t!("`{last}` and `{first}` use each other", "`{last}` et `{first}` s'utilisent l'un l'autre"));
            if chain.len() > 2 {
                let circle: Vec<String> = chain.iter().chain([first]).map(|f| format!("`{f}`")).collect();
                d.note(t!("the circle: {}", "le cercle : {}", circle.join(" → ")))
            } else {
                d
            }
        }
    };
    d.at(u.span).help(t!(
        "files cannot use each other: move what both need into a third file, used by both",
        "des fichiers ne peuvent pas s'utiliser l'un l'autre : déplacez ce dont les deux ont besoin dans un troisième fichier, utilisé par les deux"
    ))
}

/// Two different files used with the same name.
fn same_module_name(n: Sym, span: Span, first: &str, second: &str) -> Diagnostic {
    Diagnostic::error(
        "E011",
        t!(
            "the name `{n}` is given to two files: `{first}` and `{second}`",
            "le nom `{n}` est donné à deux fichiers : `{first}` et `{second}`"
        ),
    )
    .at(span)
    .help(t!("give this one another name: `use ... as other_name`", "donnez un autre nom à celui-ci : `use ... as autre_nom`"))
}

/// A name defined by two files used without a name.
fn defined_twice(s: Sym, span: Span, first: &str, second: &str) -> Diagnostic {
    Diagnostic::error(
        "E011",
        t!(
            "`{s}` is defined by two used files: `{first}` and `{second}`",
            "`{s}` est défini par deux fichiers utilisés : `{first}` et `{second}`"
        ),
    )
    .at(span)
    .help(t!(
        "use the files with their names, without quotes, and write which one you mean: `use geometry`, then `geometry.{s}`",
        "utilisez les fichiers par leur nom, sans guillemets, et écrivez celui que vous voulez dire : `use geometrie`, puis `geometrie.{s}`"
    ))
}

/// Can `use name` (without quotes) name this file?
fn short_name(file: &str) -> Option<&str> {
    let stem = file.strip_suffix(".ry")?;
    let mut chars = stem.chars();
    let ok = chars.next().is_some_and(|c| c.is_lowercase() || c == '_')
        && stem.chars().all(|c| c.is_alphanumeric() || c == '_')
        && crate::lexer::lex(stem, u32::MAX).is_ok_and(|l| matches!(l.tokens.first().map(|t| &t.tok), Some(crate::lexer::Tok::Ident(_))));
    ok.then_some(stem)
}

/// Does another file around this one use it (`use shop`, `use "lib/shop"`)?
/// Its functions may then be called from there. In a project, a file that is
/// not its program is there to be used.
pub fn used_nearby(path: &Path) -> bool {
    let Some(stem) = path.file_stem().map(|s| s.to_string_lossy().to_string()) else { return false };
    let folder = |p: Option<&Path>| match p {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let here = folder(path.parent());
    if let Some(root) = crate::project::find_root(&here) {
        let entry = crate::manifest::load(&root).ok().and_then(|m| root.join(m.entry).canonicalize().ok());
        if entry.is_none() || entry != path.canonicalize().ok() {
            return true;
        }
    }
    let read =
        |dir: &Path| -> Vec<PathBuf> { std::fs::read_dir(dir).map(|es| es.flatten().map(|e| e.path()).collect()).unwrap_or_default() };
    let is_code = |p: &PathBuf| p.extension().is_some_and(|e| e == "ry");
    let uses = |p: PathBuf, name: &str| {
        let Ok(src) = std::fs::read_to_string(&p) else { return false };
        src.lines().any(|l| l.trim_start().strip_prefix("use ").is_some_and(|rest| rest.contains(name)))
    };
    // The folder, the one around it, and the folders of both.
    let full = here.canonicalize().ok();
    let around = full.as_deref().and_then(|p| p.parent().map(Path::to_path_buf));
    let mut dirs: Vec<PathBuf> = std::iter::once(here).chain(around).collect();
    for i in 0..dirs.len() {
        let inner = read(&dirs[i]).into_iter().filter(|p| p.is_dir()).take(64);
        dirs.extend(inner.collect::<Vec<_>>());
    }
    if dirs.iter().flat_map(|d| read(d)).filter(is_code).take(1000).any(|p| uses(p, &stem)) {
        return true;
    }
    // Higher, the path to this file has the name of its folder: `use pages/home`.
    let Some(full) = full else { return false };
    let Some(name) = full.file_name().map(|f| format!("{}/{stem}", f.to_string_lossy())) else { return false };
    full.ancestors().skip(2).take(4).any(|dir| {
        let (code, others): (Vec<PathBuf>, Vec<PathBuf>) = read(dir).into_iter().partition(is_code);
        // The folders beside the programs of this one.
        let inner = others.into_iter().filter(|p| !code.is_empty() && p.is_dir()).take(64).flat_map(|d| read(&d)).filter(is_code);
        code.iter().cloned().chain(inner).take(1000).any(|p| uses(p, &name))
    })
}

/// The public names defined by the Rythme files of the folder `base` (not
/// those of `skip`), with how to use each file: to say where an unknown
/// name is defined.
pub fn nearby_names(base: &Path, skip: &[PathBuf]) -> check::Nearby {
    let mut out = check::Nearby::default();
    let dir = if base.as_os_str().is_empty() { Path::new(".") } else { base };
    let Ok(entries) = std::fs::read_dir(dir) else { return out };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "ry")).collect();
    files.sort();
    for path in files.into_iter().take(64) {
        let canon = path.canonicalize().unwrap_or_else(|_| path.clone());
        if skip.contains(&canon) {
            continue;
        }
        let file = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        let Some(stem) = short_name(&file) else { continue };
        let Ok(src) = std::fs::read_to_string(&path) else { continue };
        let Ok(items) = lexer::lex(&src, u32::MAX).and_then(parser::parse) else { continue };
        let (stem, file): (Rc<str>, Rc<str>) = (Rc::from(stem), Rc::from(file));
        let mut names: Vec<Sym> = crate::modules::top_names(&items).into_iter().map(|(s, _)| s).collect();
        names.retain(|s| !crate::modules::is_private(*s));
        // A file with other lines than definitions is a program: its `name`
        // or its `total` is not what another program of the folder wants.
        let program = items.iter().any(|it| matches!(it, Item::Stmt(Stmt::Expr(_))));
        let mut values = Vec::new();
        for item in &items {
            match item {
                Item::Stmt(Stmt::Let(p, _)) if program => p.bindings(&mut values),
                Item::Type(t) => {
                    out.types.entry(t.name).or_insert_with(|| (stem.clone(), file.clone()));
                }
                _ => {}
            }
        }
        for s in &names {
            if !values.iter().any(|(v, _)| v == s) {
                out.names.entry(*s).or_insert_with(|| (stem.clone(), file.clone()));
            }
        }
        out.files.insert(Sym::new(&stem), (file, names));
    }
    out
}
