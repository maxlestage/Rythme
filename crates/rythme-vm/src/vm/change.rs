//! `p.x = 3`, `xs[0] = 9`, `grid[y][x] += 1` (`Op::Change`): a name gets its
//! value with another one for a part of it, as `p = {..p x: 3}` or
//! `xs = set_at(xs 0 9)` would. Everything is checked before anything
//! changes: after an error, the name has its old value. Then the lists, the
//! records and the dicts on the way to the part change where they are when
//! nothing else shares them, and are copied first when something does.

use std::rc::Rc;

use super::{ChangeSite, ChangeStep, ReplaceName};
use crate::ast::BinOp;
use crate::compile::Scope;
use crate::diagnostic::{Diagnostic, Fallible};
use crate::interp::{binop, float_op, index, int_op, resolve_index, Interp};
use crate::kinds;
use crate::source::Span;
use crate::value::Value;

/// The most common changes, at once: a part already there, on a way of lists
/// and of records that nothing else shares. `false`: nothing is done, the
/// change is made with every check, or says what is wrong.
fn change_alone(whole: &mut Value, site: &ChangeSite, regs: &mut [Value]) -> bool {
    let mut v = whole;
    for step in site.path.iter() {
        let next = match (v, step) {
            (Value::List(l), ChangeStep::Index(i, ..)) => match &regs[*i as usize] {
                Value::Int(n) => l.own_mut(*n),
                _ => None,
            },
            (Value::Record(r), ChangeStep::Field(name, _)) => Rc::get_mut(r).and_then(|r| Some(r.at_mut(r.position(name)?))),
            _ => None,
        };
        let Some(next) = next else { return false };
        v = next;
    }
    let value = &mut regs[site.value as usize];
    *v = match site.op {
        None if site.free => std::mem::replace(value, Value::Unit),
        None => value.clone(),
        Some((op, _)) => match item_op(op, v, value) {
            Some(new) => new,
            None => return false,
        },
    };
    true
}

/// `x op y` for two whole numbers or two `Float`s, when it is quick (`binop`
/// for the rest).
#[inline(always)]
pub(super) fn item_op(op: BinOp, x: &Value, y: &Value) -> Option<Value> {
    match (x, y) {
        (Value::Int(x), Value::Int(y)) => int_op(op, *x, *y),
        (Value::Float(x), Value::Float(y)) if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul) => {
            Some(Value::Float(float_op(op, *x, *y)))
        }
        _ => None,
    }
}

impl Interp {
    /// Runs an `Op::Change`, whose name is in the frame at `base` or among
    /// those of the program. `regs`: how many registers the frame has.
    #[inline(never)]
    pub(super) fn change(&mut self, site: &ChangeSite, base: usize, regs: usize) -> Fallible<()> {
        // The value leaves its name, alone if nothing else shares it.
        let mut whole = match site.name {
            ReplaceName::Local(slot) => std::mem::replace(&mut self.stack[base + slot as usize], Value::Unit),
            ReplaceName::Global(name) => match self.globals.container_mut(name) {
                Some(v) => std::mem::replace(v, Value::Unit),
                // An error to come, about this value or this name.
                None => match self.globals.get(&name) {
                    Some(v) => v.clone(),
                    None => return Err(self.unknown_name(name, &Scope::default(), site.from)),
                },
            },
        };
        let value = base + site.value as usize;
        let done = if change_alone(&mut whole, site, &mut self.stack[base..]) {
            Ok(())
        } else {
            // What earlier code left in the registers would count as another name
            // of the list, copied at each change (`if [xs] == ys then ...`).
            self.stack.reset(base + site.unused as usize, base + regs);
            self.change_part(&mut whole, site, base, value)
        };
        match site.name {
            ReplaceName::Local(slot) => self.stack[base + slot as usize] = whole,
            ReplaceName::Global(name) => {
                if let Some(v) = self.globals.part_mut(name) {
                    *v = whole;
                }
            }
        }
        done
    }

    /// The part of `whole` that `site` says gets its new value: everything is
    /// checked first, and what other values share is copied.
    fn change_part(&mut self, whole: &mut Value, site: &ChangeSite, base: usize, value: usize) -> Fallible<()> {
        let regs = &self.stack[base..];
        let new = match self.new_part(whole, site.from, &site.path, regs, site.op, &self.stack[value]) {
            Ok(Some(new)) => Ok(new),
            Ok(None) if site.free => Ok(std::mem::replace(&mut self.stack[value], Value::Unit)),
            Ok(None) => Ok(self.stack[value].clone()),
            Err(d) => Err(d),
        };
        new.map(|new| set_part(whole, &site.path, &self.stack[base..], new))
    }

    /// Checks that the part of `whole` (written at `from`) at the end of
    /// `path` can be changed, and gives its new value, computed from the old
    /// one with `op`; `None` without `op`: it is `value`. `regs[r]`: the
    /// index of the step `Index(r, ..)`.
    pub fn new_part(
        &self,
        whole: &Value,
        from: Span,
        path: &[ChangeStep],
        regs: &[Value],
        op: Option<(BinOp, Span)>,
        value: &Value,
    ) -> Fallible<Option<Value>> {
        let mut v = whole;
        let mut at = from;
        for (k, step) in path.iter().enumerate() {
            let last = k + 1 == path.len();
            let found = match step {
                ChangeStep::Field(name, span) => match v {
                    Value::Record(r) => match r.get(name) {
                        None if last && op.is_none() => return Ok(None),
                        None => return Err(self.field(v, name, *span).err().expect("no field")),
                        Some(x) => x,
                    },
                    _ => return Err(self.fixed_field(v, name, at, *span)),
                },
                ChangeStep::Index(r, idx, span) => {
                    let i = &regs[*r as usize];
                    let x = match (v, i) {
                        (Value::List(l), Value::Int(n)) => resolve_index(*n, l.len()).map(|i| &l.as_slice()[i]),
                        (Value::Record(r), Value::Text(k)) => r.get(k),
                        (Value::Dict(m), _) => {
                            let key = crate::builtins::dict_key(i, *idx)?;
                            m.get(key)
                        }
                        (Value::Text(_) | Value::Variant(_), _) => return Err(fixed(v, at, None)),
                        _ => None,
                    };
                    match x {
                        Some(x) => x,
                        None if last && op.is_none() && matches!((v, i), (Value::Record(_), Value::Text(_)) | (Value::Dict(_), _)) => {
                            return Ok(None);
                        }
                        None => return Err(no_part(v, i, *span, *idx)),
                    }
                }
            };
            at = match step {
                ChangeStep::Field(_, span) => from.to(*span),
                ChangeStep::Index(_, _, span) => *span,
            };
            v = found;
        }
        op.map(|(op, span)| binop(op, v, value, span)).transpose()
    }

    /// The error for `v.name = x` when `v` (at `at`) is not a record.
    fn fixed_field(&self, v: &Value, name: &str, at: Span, span: Span) -> Box<Diagnostic> {
        match v {
            Value::Dict(_) => dict_field(name, at, span),
            Value::Variant(var) if var.ctor.fields.iter().any(|f| &*f.name() == name) => fixed(v, at, Some(span)),
            _ => self.field(v, name, span).err().unwrap_or_else(|| fixed(v, at, None)),
        }
    }
}

/// The part of `whole` at the end of `path` becomes `new` (`new_part` said
/// that it can).
pub fn set_part(whole: &mut Value, path: &[ChangeStep], regs: &[Value], new: Value) {
    let mut v = whole;
    for (k, step) in path.iter().enumerate() {
        let last = k + 1 == path.len();
        v = match (v, step) {
            (Value::Record(r), step) => {
                let (name, text);
                let key: &str = match step {
                    ChangeStep::Field(k, _) => {
                        name = k;
                        name
                    }
                    ChangeStep::Index(i, ..) => match &regs[*i as usize] {
                        Value::Text(t) => {
                            text = t;
                            text
                        }
                        _ => unreachable!("the name of a field"),
                    },
                };
                let r = Rc::make_mut(r);
                match r.position(key) {
                    Some(i) => r.at_mut(i),
                    None => {
                        debug_assert!(last);
                        return r.set(Rc::from(key), new);
                    }
                }
            }
            (Value::List(l), ChangeStep::Index(i, ..)) => match &regs[*i as usize] {
                Value::Int(n) => l.at_mut(resolve_index(*n, l.len()).expect("an index in range")),
                _ => unreachable!("an index"),
            },
            (Value::Dict(m), ChangeStep::Index(i, ..)) => {
                let key = &regs[*i as usize];
                if last && !m.has(key) {
                    m.set(key.clone(), new);
                    return;
                }
                m.get_mut(key).expect("a key of the dict")
            }
            _ => unreachable!("a part checked before"),
        };
    }
    *v = new;
}

/// The error for `v[i] = x` or `v[i].y = x` when `v` has nothing at `i`: the
/// one of `v[i]`, without what only helps to read it.
fn no_part(v: &Value, i: &Value, span: Span, idx: Span) -> Box<Diagnostic> {
    let mut d = index(v, i, span, idx).err().expect("nothing there");
    if matches!((v, i), (Value::List(_), Value::Int(_) | Value::Big(_))) {
        d.helps.pop();
        d = d.help(add_help(kinds::written(Span { end: idx.start.saturating_sub(1).max(span.start), ..span }).as_deref())).boxed();
    }
    if matches!(v, Value::Record(_)) && !matches!(i, Value::Text(_) | Value::Symbol(_)) {
        d.helps = vec![dict_help()];
    }
    d
}

/// `scores = {}`, then `scores[3] = 1`.
pub fn dict_help() -> String {
    t!(
        "for keys that are not texts, use a dict: start with `dict()`, not `{{}}` (an empty record)",
        "pour des clés qui ne sont pas des textes, utilisez un dictionnaire : commencez par `dict()`, pas `{{}}` (un enregistrement vide)"
    )
}

/// `xs[len(xs)] = x` does not add an element.
pub fn add_help(list: Option<&str>) -> String {
    let xs = list.unwrap_or("xs");
    t!("to add an element at the end of a list, use `{xs} += [x]`", "pour ajouter un élément à la fin d'une liste, utilisez `{xs} += [x]`")
}

/// The error for a part of a value (at `at`) whose parts never change: a
/// text, or a value of a type with variants, by its field at `field`.
fn fixed(v: &Value, at: Span, field: Option<Span>) -> Box<Diagnostic> {
    let shown = v.describe();
    let whole = || t!("a part of {shown} cannot get a new value", "une partie de {shown} ne peut pas recevoir une nouvelle valeur");
    let (message, help) = match v {
        Value::Text(_) => (whole(), text_help()),
        Value::Variant(var) => (fixed_type(&var.ctor.type_name.name()), built_again(v, at, field).unwrap_or_else(parts_help)),
        _ => (whole(), parts_help()),
    };
    Diagnostic::error("E005", message).at(at).help(help).boxed()
}

pub fn fixed_type(ty: &str) -> String {
    t!(
        "a part of a value of type `{ty}` cannot get a new value",
        "une partie d'une valeur de type `{ty}` ne peut pas recevoir une nouvelle valeur"
    )
}

/// `i.qty = 2`: how to build `i` again, `Item(i.name 2)`.
fn built_again(v: &Value, at: Span, field: Option<Span>) -> Option<String> {
    let given = field.and_then(|f| {
        let file = crate::source::get(f.file)?;
        let line = file.text.get(f.end as usize..)?.lines().next()?;
        let new = line.trim_start().strip_prefix('=')?.trim();
        Some((kinds::written(at)?, kinds::written(f)?, new.to_string()))
    });
    match (given, v) {
        (Some((old, name, new)), Value::Variant(var)) if new.len() <= 40 && !new.contains('#') => {
            let fields: Vec<String> = var.ctor.fields.iter().map(|f| f.to_string()).collect();
            kinds::build_again(&var.ctor.type_name.name(), &var.ctor.name.name(), &fields, Some(&old), &[(name, new)])
        }
        _ => kinds::build_again_value(v),
    }
}

/// How to change a text.
pub fn text_help() -> String {
    t!(
        "a text is changed as a whole, for example `s = replace(s \"old\" \"new\")`",
        "un texte se change en entier, par exemple `s = replace(s \"ancien\" \"nouveau\")`"
    )
}

pub fn parts_help() -> String {
    t!(
        "the parts that can get a new value are the elements of a list, the fields of a record and the keys of a dict",
        "les parties qui peuvent recevoir une nouvelle valeur sont les éléments d'une liste, les champs d'un enregistrement et les clés d'un dictionnaire"
    )
}

/// `d.name = x`, `d` a dict (at `at`).
pub fn dict_field(name: &str, at: Span, span: Span) -> Box<Diagnostic> {
    let d = kinds::written(at).unwrap_or_else(|| "d".into());
    Diagnostic::error("E010", t!("a dict has no fields", "un dictionnaire n'a pas de champs"))
        .at(span)
        .label(t!("no field `{name}` here", "pas de champ `{name}` ici"))
        .help(t!("write its key in brackets: `{d}[\"{name}\"]`", "écrivez sa clé entre crochets : `{d}[\"{name}\"]`"))
        .boxed()
}
