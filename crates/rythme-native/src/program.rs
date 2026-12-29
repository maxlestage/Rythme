//! A whole program: the MIR of its files, and what the messages need.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use rythme::ast::{Item, Stmt};
use rythme::builtins::at_place;
use rythme::driver::Driver;
use rythme::interp::Interp;
use rythme::t;
use rythme::tasks::body_name;
use rythme::value::Value;
use rythme_ir::hir::Is;
use rythme_ir::mir::Module;
use rythme_ir::syntax::{source, Span, Sym};

use crate::abi::Ctor;
use crate::facts::Id;
use crate::functions::{self, Loops};
use crate::{load, NotYet};

/// The files are in the order they run: a file it uses comes before it.
pub struct Program {
    pub modules: Vec<Module>,
    /// The same as they were written, with what never runs: which names a task
    /// reads does not depend on what the passes see. Empty without tasks.
    pub written: Vec<Module>,
    /// Every file read: its name and its text. The places of the MIR are in them.
    pub sources: Vec<(String, String)>,
    /// For each module, the names that its lines give, and where.
    pub given: Vec<Vec<(Sym, Span)>>,
    /// The names that have a value before the first line: `pi`, functions of
    /// the language, constructors.
    pub before: Vec<(Sym, Option<f64>)>,
    /// For each module, what `functions` made of the calls of `map`...
    pub loops: Vec<Loops>,
    /// The constructors, those of the language first, and their numbers.
    pub ctors: Vec<Ctor>,
    /// The function of the condition (`where`) of each one.
    pub conditions: Vec<Option<Id>>,
    pub ctor: HashMap<Sym, usize>,
    /// The names that a line may give another value.
    pub changed: HashSet<Sym>,
}

/// Those of the language, in the order of `abi::CTORS`, and those of the types
/// of the program.
fn constructors(modules: &[Module]) -> Result<Vec<Ctor>, NotYet> {
    let language = |name: &str, type_name: &str, index: u32, field: Option<&str>| Ctor {
        name: name.into(),
        stored: name.into(),
        type_name: type_name.into(),
        type_stored: type_name.into(),
        index,
        fields: field.iter().map(|f| f.to_string()).collect(),
        rule: None,
        check: None,
    };
    let mut out = vec![
        language("None", "Option", 0, None),
        language("Some", "Option", 1, Some("value")),
        language("Ok", "Result", 0, Some("value")),
        language("Err", "Result", 1, Some("error")),
    ];
    for (m, t) in modules.iter().flat_map(|m| m.types.iter().map(move |t| (m, t))) {
        let rule = t.rule.map(|f| m.bodies[f.0 as usize].def.as_ref().expect("a function").span);
        for (index, (name, fields)) in (0..).zip(&t.variants) {
            let ctor = Ctor {
                name: name.shown().to_string(),
                stored: name.to_string(),
                type_name: t.name.shown().to_string(),
                type_stored: t.name.to_string(),
                index,
                fields: fields.iter().map(|f| f.to_string()).collect(),
                rule: rule.map(|s| (s.file, s.start, s.end)),
                check: None,
            };
            if out.iter().any(|c| c.stored == ctor.stored) {
                return Err(NotYet {
                    what: t!("two constructors named `{}`", "deux constructeurs nommés `{}`", ctor.name),
                    span: Span::default(),
                });
            }
            out.push(ctor);
        }
    }
    Ok(out)
}

/// The function of the condition (`where`) of each of these constructors.
fn conditions(modules: &[Module], ctor: &HashMap<Sym, usize>) -> Vec<Option<Id>> {
    let mut out = vec![None; ctor.len()];
    for (m, t) in modules.iter().enumerate().flat_map(|(m, module)| module.types.iter().map(move |t| (m, t))) {
        t.variants.iter().for_each(|v| out[ctor[&v.0]] = t.rule.map(|f| Id::Fn(m, f)));
    }
    out
}

/// Why there is no program.
#[derive(Debug)]
pub enum Failed {
    /// `rythme` refuses it, and has shown why.
    Shown,
    NotYet(NotYet),
}

/// Reads and checks the program of `path`, as `rythme` does.
pub fn load(driver: &mut Driver, path: &Path) -> Result<Program, Failed> {
    let main = driver.load_file(path).ok_or(Failed::Shown)?;
    let files = load::files(driver, &main);
    let fresh = Interp::new();
    let forms =
        load::hir(&files, &fresh).map_err(|rythme_ir::Unsupported(what, span)| Failed::NotYet(NotYet { what: what.to_string(), span }))?;
    let start = body_name(Sym::new("")).to_string();
    let tasks = forms.iter().flat_map(|f| &f.globals).any(|g| g.stored.to_string().starts_with(&start));
    let mut written = Vec::new();
    let modules = forms.iter().map(|hir| {
        let mut m = rythme_ir::mir(hir);
        written.extend(tasks.then(|| m.clone()));
        rythme_ir::pass::module(&mut m);
        // (In a release build too: a wrong form would make a wrong program.)
        if let Err(why) = rythme_ir::verify::mir(&m) {
            panic!("broken MIR: {why}");
        }
        m
    });
    let given = files.iter().map(|f| {
        let mut names = Vec::new();
        for item in &f.module.items {
            if let Item::Stmt(Stmt::Let(pattern, _)) = item {
                pattern.bindings(&mut names);
            }
        }
        let mut seen = HashSet::new();
        names.retain(|(s, _)| seen.insert(*s));
        names.into_iter().map(|(s, at)| (f.names.get(&s).copied().unwrap_or(s), at)).collect()
    });
    let changed = files.iter().flat_map(|f| {
        let changed = rythme::check::changed_values(&f.module.items);
        changed.into_iter().map(|s| f.names.get(&s).copied().unwrap_or(s))
    });
    let before = fresh.globals.iter().map(|(s, v)| (*s, if let Value::Float(x) = v { Some(*x) } else { None }));
    let mut modules: Vec<Module> = modules.collect();
    // How many files use each name of the program.
    let mut used: HashMap<Sym, usize> = HashMap::new();
    modules.iter().flat_map(|m| &m.globals).for_each(|g| *used.entry(g.stored).or_insert(0) += 1);
    let ctors = constructors(&modules).map_err(Failed::NotYet)?;
    let ctor: HashMap<Sym, usize> = ctors.iter().map(|c| Sym::new(&c.stored)).zip(0..).collect();
    let fields = |name: Sym| ctor.get(&name).map(|n| ctors[*n].fields.len()).filter(|n| *n > 0);
    let loops = modules.iter_mut().map(|m| functions::module(m, &|name| used.get(&name) == Some(&1), &fields)).collect();
    Ok(Program {
        loops,
        conditions: conditions(&modules, &ctor),
        ctors,
        ctor,
        modules,
        written,
        given: given.collect(),
        changed: changed.collect(),
        before: before.collect(),
        sources: (0..).map_while(source::get).map(|f| (f.name.clone(), f.text.to_string())).collect(),
    })
}

/// The functions of the language that go on after an error of a function of the
/// program, or have more to say of it.
const GO_ON: [&str; 4] = ["check_all", "serve", "play", "app"];

impl Program {
    /// Does it use one of `GO_ON`?
    pub fn goes_on(&self) -> bool {
        self.uses(|name| GO_ON.contains(&name))
    }

    /// Does some code stop without the program?
    pub fn stops(&self) -> bool {
        self.goes_on() || !self.written.is_empty()
    }

    /// Does it name such a function of the language?
    pub fn uses(&self, which: impl Fn(&str) -> bool) -> bool {
        self.modules.iter().flat_map(|m| &m.globals).any(|g| matches!(g.is, Is::Native(n) if which(at_place(n.at).name)))
    }
}
