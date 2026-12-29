//! What `help` says of the functions and types of the program: as they are
//! written, which its text says (`Info::sources`), read when it is asked.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;

use rythme::ast::{Expr, ExprKind, FnDef, Item, Stmt};
use rythme::check::each_inner;
use rythme::source::{self, Span};
use rythme::symbol::Sym;
use rythme::value::{Closure, CtorInfo, Rule, Value, Variant};
use rythme::{help, lexer, parser};

use crate::{abi, state};

#[derive(Default)]
struct Written {
    functions: HashMap<Span, Rc<FnDef>>,
    /// By the names that tell them apart.
    ctors: HashMap<Sym, Rc<CtorInfo>>,
}

thread_local! {
    static WRITTEN: OnceCell<Written> = const { OnceCell::new() };
}

/// The same value, whose function or constructor is as it is written.
pub fn known(v: Value) -> Value {
    WRITTEN.with(|w| {
        let w = w.get_or_init(read);
        let ctor = |c: &Rc<CtorInfo>| w.ctors.get(&c.id).unwrap_or(c).clone();
        match v {
            Value::Func(f) => match w.functions.get(&f.def.span) {
                Some(def) => {
                    let (code, captured, siblings) = (f.code.clone(), f.captured.clone(), f.siblings.clone());
                    Value::Func(Rc::new(Closure { def: def.clone(), code, captured, siblings }))
                }
                None => Value::Func(f),
            },
            Value::Ctor(c) => Value::Ctor(ctor(&c)),
            Value::Variant(v) => Value::Variant(Rc::new(Variant { ctor: ctor(&v.ctor), fields: v.fields.clone() })),
            v => v,
        }
    })
}

fn read() -> Written {
    let mut w = Written::default();
    for file in 0..state().info.sources.len() as u32 {
        let Some(text) = source::get(file).map(|f| f.text.clone()) else { continue };
        // (It was read when the program was built.)
        let Ok((items, _)) = lexer::lex(&text, file).and_then(parser::parse_with_layout) else { continue };
        for item in &items {
            match item {
                Item::Stmt(s) => w.statement(s),
                Item::Type(t) => {
                    for v in &t.variants {
                        let Some(c) = ctor(v.name, t.name) else { continue };
                        let info = CtorInfo {
                            type_name: t.name,
                            name: v.name,
                            id: Sym::new(&c.stored),
                            type_id: Sym::new(&c.type_stored),
                            fields: v.fields.clone(),
                            quick: v.fields.len(),
                            rule: t.rule.as_ref().map(|def| Rule { def: def.clone(), check: Value::Unit }),
                            index: c.index as usize,
                            doc: t.doc.clone(),
                        };
                        w.ctors.insert(info.id, Rc::new(info));
                    }
                }
                _ => {}
            }
        }
        let stored = |name: Sym| state().info.ctors.iter().find(|c| *c.name == *name.name()).map_or(name, |c| Sym::new(&c.stored));
        help::note_types(&items, stored);
    }
    w
}

fn ctor(name: Sym, of: Sym) -> Option<&'static abi::Ctor> {
    state().info.ctors.iter().find(|c| *c.name == *name.name() && *c.type_name == *of.name())
}

impl Written {
    fn statement(&mut self, s: &Stmt) {
        match s {
            Stmt::Fn(def) => self.function(def),
            Stmt::Let(_, e) | Stmt::Expr(e) => self.expression(e),
        }
    }

    fn function(&mut self, def: &Rc<FnDef>) {
        self.functions.insert(def.span, def.clone());
        for c in &def.clauses {
            c.defaults.iter().chain(&c.guard).chain([&c.body]).for_each(|e| self.expression(e));
        }
    }

    fn expression(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Lambda(def) => self.function(def),
            ExprKind::Block(all) => all.iter().for_each(|s| self.statement(s)),
            _ => each_inner(e, &mut |e| self.expression(e)),
        }
    }
}
