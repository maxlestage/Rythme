//! The HIR of each file of a program that `rythme` loaded: what the driver of
//! the compiler will do one day (docs/architecture/MIGRATION.md).

use std::collections::HashSet;
use std::rc::Rc;

use rythme::ast::{Item, Stmt};
use rythme::builtins::BUILTINS;
use rythme::compile::Names;
use rythme::driver::{Driver, Module};
use rythme::interp::Interp;
use rythme::symbol::{Sym, SymMap};
use rythme::value::Value;
use rythme_ir::hir::{self, Native};
use rythme_ir::resolve::{Before, Env};
use rythme_ir::Unsupported;

/// A file of a program: a file it uses comes before it.
pub struct File {
    pub module: Rc<Module>,
    pub names: Names,
}

/// The files of the program `m`, in the order they run.
pub fn files(driver: &mut Driver, m: &Rc<Module>) -> Vec<File> {
    let modules = driver.modules();
    let mut order: Vec<Rc<Module>> = Vec::new();
    let mut todo = vec![(m.clone(), false)];
    while let Some((m, done)) = todo.pop() {
        if order.iter().any(|o| Rc::ptr_eq(o, &m)) {
            continue;
        }
        if done {
            order.push(m);
            continue;
        }
        todo.push((m.clone(), true));
        let used = m.deps.iter().chain(m.named.iter().map(|(_, k)| k));
        let used = used.filter_map(|(path, ns)| modules.iter().find(|x| x.path.as_ref() == Some(path) && x.ns == *ns));
        todo.extend(used.collect::<Vec<_>>().into_iter().rev().map(|m| (m.clone(), false)));
    }
    order
        .into_iter()
        .map(|module| {
            driver.definitions(&module);
            File { names: driver.interp.names.clone(), module }
        })
        .collect()
}

/// The names of the program that a file gives a value to, as they are stored.
fn given(f: &File) -> Vec<Sym> {
    let mut names = Vec::new();
    for item in &f.module.items {
        match item {
            Item::Type(t) => names.extend(t.variants.iter().map(|v| v.name)),
            Item::Stmt(Stmt::Fn(def)) => names.extend(def.name),
            Item::Stmt(Stmt::Let(p, _)) => {
                let mut bound = Vec::new();
                p.bindings(&mut bound);
                names.extend(bound.into_iter().map(|b| b.0));
            }
            _ => {}
        }
    }
    let stored = |s: Sym| f.names.get(&s).copied().unwrap_or(s);
    names.into_iter().map(stored).collect()
}

/// The HIR of each file; `fresh` is an interpreter that ran nothing.
pub fn hir(files: &[File], fresh: &Interp) -> Result<Vec<hir::Module>, Unsupported> {
    // In how many files each name gets a value.
    let mut times: SymMap<u32> = SymMap::default();
    let names: Vec<HashSet<Sym>> = files.iter().map(|f| given(f).into_iter().collect()).collect();
    names.iter().flatten().for_each(|s| *times.entry(*s).or_default() += 1);
    let mut has: HashSet<Sym> = HashSet::new();
    let mut out = Vec::new();
    for (file, names) in files.iter().zip(names) {
        let before = |s: Sym| match fresh.globals.get(&s) {
            _ if has.contains(&s) => Before::Value,
            Some(Value::Builtin(b)) if !times.contains_key(&s) => {
                let number = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
                BUILTINS
                    .iter()
                    .position(|x| x.name == b.name)
                    .map_or(Before::Value, |at| Before::Native(Native { at: number(at), min: number(b.min), max: number(b.max) }))
            }
            Some(_) => Before::Value,
            None => Before::Nothing,
        };
        let own = |s: Sym| times.get(&s) == Some(&1);
        out.push(rythme_ir::hir(&file.module.items, &Env { names: &file.names, before: &before, own: &own })?);
        has.extend(names);
    }
    Ok(out)
}
