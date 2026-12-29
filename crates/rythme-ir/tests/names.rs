//! The names found by the HIR are those that `rythme` finds today
//! (`crates/rythme-vm/src/compile.rs`): the same functions, that take the same values from
//! those around them, and read the same names of the program.

mod common;

use std::collections::BTreeSet;

use rythme::ast::{Item, Stmt};
use rythme::compile::{self, FnCode};
use rythme_ir::hir::{Expr, FnId, Function, Kind, Module};

/// A function and those written in it: the parameters, the names taken.
type Shape = (usize, BTreeSet<String>);

fn of_vm(f: &FnCode, out: &mut Vec<Shape>) {
    out.push((f.arity, f.capture_names.iter().map(|s| s.to_string()).collect()));
    f.chunk.lambdas.iter().for_each(|(_, f)| of_vm(f, out));
    f.chunk.groups.iter().flat_map(|g| g.group.iter()).for_each(|f| of_vm(&f.code, out));
}

fn code(f: &Function) -> impl Iterator<Item = &Expr> {
    f.defaults.iter().chain(f.clauses.iter().flat_map(|c| c.guard.iter().chain([&c.body])))
}

fn of_hir(m: &Module, id: FnId, out: &mut Vec<Shape>, globals: &mut BTreeSet<String>) {
    let f = &m.fns[id.0 as usize];
    let taken = f.captures.iter().filter_map(|c| f.locals[c.1 .0 as usize].name);
    out.push((f.arity as usize, taken.map(|s| s.to_string()).collect()));
    code(f).for_each(|e| walk(m, e, out, globals));
}

fn walk(m: &Module, e: &Expr, out: &mut Vec<Shape>, globals: &mut BTreeSet<String>) {
    match e.kind {
        Kind::Closure(f) => of_hir(m, f, out, globals),
        Kind::Global(g, _) => drop(globals.insert(m.globals[g.0 as usize].stored.to_string())),
        _ => {}
    }
    e.each(&mut |x| walk(m, x, out, globals));
}

#[test]
fn the_same_names_as_the_virtual_machine() {
    common::with_stack(|| {
        let mut compared = 0;
        for path in common::programs() {
            let mut d = common::quiet();
            let Some(m) = d.load_file(&path) else { continue };
            let files = common::load::files(&mut d, &m);
            let forms = common::load::hir(&files, &rythme::interp::Interp::new()).expect("a form for every program");
            for (file, hir) in files.iter().zip(&forms) {
                let defs = file.module.items.iter().filter_map(|i| if let Item::Stmt(Stmt::Fn(def)) = i { Some(def) } else { None });
                let mut ids = hir.defs.iter().map(|d| d.1);
                for def in defs {
                    let id = ids.next().expect("a function");
                    if def.is_async {
                        // (Two functions: the task, then the one that starts it.)
                        ids.next().expect("a function");
                        if rythme::ast::promises(&def.clauses[0].body).next().is_some() {
                            continue;
                        }
                    }
                    let vm = compile::function(def, &file.names);
                    let (mut expected, mut got) = (Vec::new(), Vec::new());
                    let mut globals = BTreeSet::new();
                    of_vm(&vm, &mut expected);
                    of_hir(hir, id, &mut got, &mut globals);
                    expected.sort();
                    got.sort();
                    assert_eq!(got, expected, "{}: {:?}", path.display(), def.name);
                    let mut read = Vec::new();
                    vm.names(&mut read);
                    let read: BTreeSet<String> = read.iter().map(|s| s.to_string()).collect();
                    assert_eq!(globals, read, "{}: {:?}", path.display(), def.name);
                    compared += 1;
                }
            }
        }
        println!("{compared} functions compared");
        assert!(compared > 1000, "only {compared} functions");
    });
}
