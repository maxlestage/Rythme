//! A whole program: the MIR of its files, and what the messages need.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use rythme::ast::{Item, Stmt};
use rythme::driver::Driver;
use rythme::interp::Interp;
use rythme::value::Value;
use rythme_ir::mir::Module;
use rythme_ir::syntax::{source, Span, Sym};

use crate::{load, NotYet};

/// The files are in the order they run: a file it uses comes before it.
pub struct Program {
    pub modules: Vec<Module>,
    /// Every file read: its name and its text. The places of the MIR are in them.
    pub sources: Vec<(String, String)>,
    /// For each module, the names that its lines give, and where.
    pub given: Vec<Vec<(Sym, Span)>>,
    /// The names that have a value before the first line: `pi`, functions of
    /// the language, constructors.
    pub before: Vec<(Sym, Option<f64>)>,
    /// For each function, how many values one call holds in the machine of
    /// `rythme`, which limits them too (see `facts`).
    pub held: HashMap<Sym, usize>,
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
    let modules = forms.iter().map(|hir| {
        let mut m = rythme_ir::mir(hir);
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
    let before = fresh.globals.iter().map(|(s, v)| (*s, if let Value::Float(x) = v { Some(*x) } else { None }));
    let held = driver.interp.globals.iter().filter_map(|(s, v)| match v {
        Value::Func(f) => Some((*s, f.code.chunk.regs)),
        _ => None,
    });
    Ok(Program {
        held: held.collect(),
        modules: modules.collect(),
        given: given.collect(),
        before: before.collect(),
        sources: (0..).map_while(source::get).map(|f| (f.name.clone(), f.text.to_string())).collect(),
    })
}
