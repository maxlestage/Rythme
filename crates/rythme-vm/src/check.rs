//! Checks a program before running it, to report as many mistakes as possible
//! at once: unknown names, wrong numbers of arguments, values defined twice,
//! forgotten cases in a `match`, unused variables...
//!
//! It also infers the types of expressions when they are certain (see
//! [`crate::types`]), to report operations that would fail every time they
//! run: `"3" * 2`, `len(5)`, a field that a record does not have...
//! When the checker is not sure, it says nothing.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::diagnostic::Diagnostic;
use crate::interp::{arity_error, Interp};
use crate::kinds::{self, Held};
use crate::source::Span;
use crate::suggest::{self, quotes_help};
use crate::symbol::{Sym, SymMap};
use crate::types::{self, Outcome, Ty, BOOL, DATA, DICT, FUNC, INT, LIST, NUMBER, OPTION, RECORD, RESULT, SET, SYMBOL, TEXT, UNIT};
use crate::value::{Record, Value};

mod annot;
mod assign;
mod indent;
mod kept;
mod lost;
mod needs;
mod promise;
mod reach;

pub use assign::{changed_values, code_changes, gives_values};
pub use lost::main_never_called;

/// The names, in the `name = value` written inside functions, blocks and
/// loops, that get a new value there, not their first one.
pub fn changed_sites(items: &[Item]) -> HashSet<Span> {
    assign::find(items, &|_| false, false).sites
}
mod spaces;
pub use annot::Written;
pub use needs::Signature;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GKind {
    Builtin,
    Func,
    Ctor,
    /// A constructor without fields, like `None`: a value, not a function.
    CtorValue,
    Value,
}

#[derive(Clone, Debug)]
pub struct GlobalInfo {
    pub kind: GKind,
    pub arity: Option<(usize, usize)>,
    /// Its signature: borrowed from `BUILTINS` for a built-in, which saves
    /// a copy of each at every start.
    pub sig: Cow<'static, str>,
    pub span: Option<Span>,
}

#[derive(Clone, Debug)]
pub struct CtorMeta {
    pub type_name: Sym,
    pub arity: usize,
    /// The names of its fields (`Circle(radius)`: `radius`).
    pub fields: Vec<Sym>,
}

/// The names of the types of Rythme's own values (see `type_of`).
const BUILTIN_TYPES: &[&str] = &["Unit", "Bool", "Int", "Float", "Text", "List", "Record", "Function", "Option", "Result"];

/// What is known before checking a module: built-ins, and what earlier code defined.
#[derive(Clone, Default)]
pub struct Knowledge {
    /// Keyed with the fast hasher of names: made with every built-in at each start.
    pub globals: SymMap<GlobalInfo>,
    pub ctors: HashMap<Sym, CtorMeta>,
    pub types: HashMap<Sym, Vec<Sym>>,
    /// The types of the values defined by the `use`d files, when certain.
    pub value_types: HashMap<Sym, Ty>,
    /// Names of types defined more than once (a file may define again a type
    /// of a used file, the REPL a type of an earlier line): values of either
    /// may have them.
    pub types_defined_again: HashSet<Sym>,
    /// The files used with a name (`use geometry`): what each one defines is
    /// known as `geometry.area`.
    pub modules: HashMap<Sym, ModuleMeta>,
    /// Private names (`_helper`) of the used files, with the file of each.
    pub private: HashMap<Sym, Rc<str>>,
    /// What the other files of the folder define, not used yet.
    pub nearby: Nearby,
    /// The functions and constructors defined before whose code writes
    /// types (`fn area(w: Int)`, `Circle(radius: Float)`).
    pub written: HashMap<Sym, Rc<Written>>,
    /// The types defined with parameters (`type Tree(a) = ...`): the names
    /// of their type variables.
    pub type_params: HashMap<Sym, Vec<Sym>>,
    /// Types whose parameters are not known: those of the earlier lines of
    /// the REPL, known only by the interpreter. Any written type arguments
    /// are accepted for them.
    pub params_unknown: HashSet<Sym>,
    /// The code is a file that runs on its own: nothing shows the value of
    /// its last line (the REPL and `rythme -e` do).
    pub last_is_lost: bool,
    /// The value of each line is shown (`rythme steps`).
    pub all_is_shown: bool,
}

/// The names of the other files of the folder, each with how to use its file
/// (`geometry`) and the name of the file (`geometry.ry`).
#[derive(Clone, Debug, Default)]
pub struct Nearby {
    pub names: HashMap<Sym, (Rc<str>, Rc<str>)>,
    pub types: HashMap<Sym, (Rc<str>, Rc<str>)>,
    /// The public names of each file, by how to use it.
    pub files: HashMap<Sym, (Rc<str>, Vec<Sym>)>,
}

/// What the checker knows of a file used with a name.
#[derive(Clone, Debug, Default)]
pub struct ModuleMeta {
    /// Its path, as shown in messages (`geometry.ry`).
    pub file: Rc<str>,
    /// The names it gives, in the order of the file.
    pub names: Vec<Sym>,
    /// Its private names (`_helper`).
    pub private: Vec<Sym>,
}

/// Does this type speak of a type defined with `type` (not Option or Result)?
fn has_own_data(t: &Ty) -> bool {
    match t {
        Ty::List(t) | Ty::Set(t) => has_own_data(t),
        Ty::Dict(k, v) => has_own_data(k) || has_own_data(v),
        Ty::Record(r) => r.fields.iter().any(|(_, t)| has_own_data(t)),
        Ty::Data(d) => {
            !matches!(&*d.name.name(), "Option" | "Result")
                || d.ctors.as_ref().is_some_and(|cs| cs.iter().any(|(_, fs)| fs.iter().any(has_own_data)))
        }
        _ => false,
    }
}

/// The type of a value that a program embedding Rythme defines: its
/// built-in functions take the number of arguments they say, and the
/// records it gives have exactly their fields. A function it adds under
/// the name of one of the language (`db.all`) is not the language's.
fn host_value_type(v: &Value) -> Ty {
    match v {
        Value::Builtin(b) if crate::builtins::lookup(b.name).is_some_and(|own| std::ptr::eq(own, *b)) => types::builtin_value(b),
        Value::Builtin(b) => Ty::func(Some((b.min, b.max)), Ty::Any, Some(Rc::from(b.sig))),
        Value::Record(r) => {
            Ty::Record(Rc::new(types::RecordTy { fields: r.iter().map(|(k, x)| (k.clone(), host_value_type(x))).collect(), exact: true }))
        }
        _ => Ty::Any,
    }
}

fn func_info(def: &FnDef) -> GlobalInfo {
    GlobalInfo { kind: GKind::Func, arity: Some(def.arities()), sig: def.signature().into(), span: Some(def.span) }
}

fn ctor_sig(name: Sym, fields: &[Sym]) -> String {
    let f: Vec<String> = fields.iter().map(|f| f.name().to_string()).collect();
    format!("{name}({})", f.join(" "))
}

impl Knowledge {
    pub fn from_interp(it: &Interp) -> Knowledge {
        let mut k = Knowledge::default();
        k.globals.reserve(it.globals.len());
        for (s, v) in it.globals.iter().filter(|(s, _)| !s.is_stored()) {
            let info = match v {
                Value::Builtin(b) => {
                    GlobalInfo { kind: GKind::Builtin, arity: Some((b.min, b.max)), sig: Cow::Borrowed(b.sig), span: None }
                }
                Value::Func(c) => {
                    if let Some(w) = Written::of_fn(&c.def) {
                        k.written.insert(*s, Rc::new(w));
                    }
                    func_info(&c.def)
                }
                Value::Ctor(c) => GlobalInfo {
                    kind: GKind::Ctor,
                    arity: Some((c.fields.len(), c.fields.len())),
                    sig: ctor_sig(c.name, &c.fields).into(),
                    span: None,
                },
                Value::Variant(var) if var.fields.is_empty() && var.ctor.name == *s => {
                    GlobalInfo { kind: GKind::CtorValue, arity: None, sig: s.name().to_string().into(), span: None }
                }
                Value::Float(_) if &*s.name() == "pi" => {
                    GlobalInfo { kind: GKind::Builtin, arity: None, sig: Cow::Borrowed("pi"), span: None }
                }
                // A record given by a program that embeds Rythme (`db.all(q)`):
                // its fields are known, so a misspelled one is reported.
                Value::Record(_) => {
                    k.value_types.insert(*s, host_value_type(v));
                    GlobalInfo { kind: GKind::Value, arity: None, sig: Cow::Borrowed(""), span: None }
                }
                _ => GlobalInfo { kind: GKind::Value, arity: None, sig: Cow::Borrowed(""), span: None },
            };
            k.globals.insert(*s, info);
        }
        for (t, ctors) in it.types.iter().filter(|(t, _)| !t.is_stored()) {
            k.types.insert(*t, ctors.iter().map(|c| c.name).collect());
            k.params_unknown.insert(*t);
            for c in ctors {
                k.ctors.insert(c.name, CtorMeta { type_name: *t, arity: c.fields.len(), fields: c.fields.clone() });
            }
        }
        // A constructor defined again in the REPL belongs to its last type:
        // the one its name means now.
        for (s, v) in it.globals.iter().filter(|(s, _)| !s.is_stored()) {
            let c = match v {
                Value::Ctor(c) => c,
                Value::Variant(var) if var.fields.is_empty() => &var.ctor,
                _ => continue,
            };
            if c.name == *s {
                k.ctors.insert(c.name, CtorMeta { type_name: c.type_name, arity: c.fields.len(), fields: c.fields.clone() });
                // Its type was defined again without it: values of both remain.
                if !k.types.get(&c.type_name).is_some_and(|cs| cs.contains(&c.name)) {
                    k.types_defined_again.insert(c.type_name);
                }
            }
        }
        k
    }

    /// Adds the definitions of a used file, without running it; its private
    /// names (`_helper`) stay unknown, but are noted as private to `file`.
    pub fn add_used_items(&mut self, items: &[Item], file: &Rc<str>) {
        let mut own = Knowledge { private: HashMap::new(), ..self.clone() };
        own.add_items(items);
        for (s, _) in crate::modules::top_names(items) {
            if crate::modules::is_private(s) {
                own.globals.remove(&s);
                own.value_types.remove(&s);
                own.written.remove(&s);
                // A private name hides nothing of the file that uses it.
                if let Some(g) = self.globals.get(&s) {
                    own.globals.insert(s, g.clone());
                }
                if let Some(t) = self.value_types.get(&s) {
                    own.value_types.insert(s, t.clone());
                }
                if let Some(w) = self.written.get(&s) {
                    own.written.insert(s, w.clone());
                }
                own.private.insert(s, file.clone());
            }
        }
        let mut private = std::mem::take(&mut self.private);
        private.extend(own.private.drain());
        *self = Knowledge { private, ..own };
    }

    /// Adds what the file used as `name` defines, as `name.area`: `module`
    /// is what is known inside that file once its definitions are added,
    /// `items` the definitions of the file and of the files it uses without
    /// a name.
    pub fn add_module(&mut self, name: Sym, file: Rc<str>, module: &Knowledge, items: &[&[Item]]) {
        let q = |s: Sym| Sym::new(&format!("{name}.{s}"));
        let mut meta = ModuleMeta { file, names: Vec::new(), private: Vec::new() };
        for its in items {
            for (s, _) in crate::modules::top_names(its) {
                if crate::modules::is_private(s) {
                    meta.private.push(s);
                    continue;
                }
                if meta.names.contains(&s) {
                    continue;
                }
                let Some(g) = module.globals.get(&s) else { continue };
                meta.names.push(s);
                let mut g = g.clone();
                if g.kind != GKind::Value {
                    g.sig = format!("{name}.{}", g.sig).into();
                }
                self.globals.insert(q(s), g);
                match module.written.get(&s) {
                    Some(w) => {
                        let module = Some(w.module.unwrap_or(name));
                        self.written.insert(q(s), Rc::new(Written { name: format!("{name}.{}", w.name), module, ..(**w).clone() }))
                    }
                    None => self.written.remove(&q(s)),
                };
                match module.value_types.get(&s) {
                    Some(t) if !has_own_data(t) => self.value_types.insert(q(s), t.clone()),
                    _ => self.value_types.remove(&q(s)),
                };
                if let Some(c) = module.ctors.get(&s) {
                    let qt = q(c.type_name);
                    self.ctors.insert(q(s), CtorMeta { type_name: qt, arity: c.arity, fields: c.fields.clone() });
                    if let Some(cs) = module.types.get(&c.type_name) {
                        self.types.insert(qt, cs.iter().map(|c| q(*c)).collect());
                    }
                    match module.type_params.get(&c.type_name) {
                        Some(ps) => self.type_params.insert(qt, ps.clone()),
                        None => self.type_params.remove(&qt),
                    };
                    if module.params_unknown.contains(&c.type_name) {
                        self.params_unknown.insert(qt);
                    } else {
                        self.params_unknown.remove(&qt);
                    }
                }
            }
        }
        self.modules.insert(name, meta);
    }

    /// Adds the definitions of a module, without running it.
    pub fn add_items(&mut self, items: &[Item]) {
        // A used file runs completely before the file that uses it: the
        // types of its values are known from its own code.
        let inferred = top_level_types(items, self);
        for item in items {
            match item {
                Item::Stmt(Stmt::Fn(def)) => {
                    if let Some(n) = def.name {
                        self.value_types.remove(&n);
                        self.globals.insert(n, func_info(def));
                        match Written::of_fn(def) {
                            Some(w) => self.written.insert(n, Rc::new(w)),
                            None => self.written.remove(&n),
                        };
                    }
                }
                Item::Stmt(Stmt::Let(p, _)) => {
                    let mut b = Vec::new();
                    p.bindings(&mut b);
                    for (s, sp) in b {
                        self.written.remove(&s);
                        // Defined by two files: the value depends on the order they run in.
                        let again = self.globals.contains_key(&s);
                        match inferred.get(&s) {
                            Some(t) if !again => self.value_types.insert(s, t.without_results()),
                            _ => self.value_types.remove(&s),
                        };
                        self.globals.insert(s, GlobalInfo { kind: GKind::Value, arity: None, sig: Cow::Borrowed(""), span: Some(sp) });
                    }
                }
                Item::Type(t) => {
                    if self.types.contains_key(&t.name) {
                        self.types_defined_again.insert(t.name);
                    }
                    self.types.insert(t.name, t.variants.iter().map(|v| v.name).collect());
                    set_params(&mut self.type_params, &mut self.params_unknown, t);
                    for v in &t.variants {
                        self.value_types.remove(&v.name);
                        self.ctors.insert(v.name, CtorMeta { type_name: t.name, arity: v.fields.len(), fields: v.fields.clone() });
                        self.globals.insert(v.name, ctor_info(v));
                        match Written::of_variant(v) {
                            Some(w) => self.written.insert(v.name, Rc::new(w)),
                            None => self.written.remove(&v.name),
                        };
                    }
                }
                _ => {}
            }
        }
    }
}

/// Notes the parameters of a type defined in the code: known from now on.
fn set_params(params: &mut HashMap<Sym, Vec<Sym>>, unknown: &mut HashSet<Sym>, t: &TypeDef) {
    unknown.remove(&t.name);
    if t.params.is_empty() {
        params.remove(&t.name);
    } else {
        params.insert(t.name, t.params.iter().map(|(p, _)| *p).collect());
    }
}

fn ctor_info(v: &VariantDef) -> GlobalInfo {
    if v.fields.is_empty() {
        GlobalInfo { kind: GKind::CtorValue, arity: None, sig: v.name.name().to_string().into(), span: Some(v.span) }
    } else {
        GlobalInfo { kind: GKind::Ctor, arity: Some((v.fields.len(), v.fields.len())), sig: v.signature().into(), span: Some(v.span) }
    }
}

/// Checks a module. Returns errors and warnings (errors prevent running).
pub fn check(items: &[Item], know: &Knowledge, repl: bool) -> Vec<Diagnostic> {
    analyze(items, know, repl, false).diagnostics
}

/// What checking a module finds.
pub struct Analysis {
    /// Errors and warnings.
    pub diagnostics: Vec<Diagnostic>,
    /// The signatures inferred for its functions (top-level and local), by
    /// the place of their definition ([`FnDef::span`]), when asked for.
    pub signatures: HashMap<Span, Signature>,
    /// The types inferred for the names it defines, by place, when asked for
    /// (see [`check_with_types`]).
    pub types: HashMap<Span, Ty>,
}

/// Checks a module, and infers the signatures of its functions if `signatures`.
pub fn analyze(items: &[Item], know: &Knowledge, repl: bool, signatures: bool) -> Analysis {
    analyze_all(items, know, repl, signatures, false)
}

/// Checks a module; infers the signatures of its functions if `signatures`,
/// and the types of the names it defines if `types` (the language server
/// asks for both).
pub fn analyze_all(items: &[Item], know: &Knowledge, repl: bool, signatures: bool, types: bool) -> Analysis {
    let mut c = Checker::new(items, know, repl);
    c.infer(items);
    if signatures {
        c.needs.signatures = Some(HashMap::new());
    }
    if types {
        // Only the last walk counts: the types of the top-level names are known by then.
        c.name_types = Some(HashMap::new());
    }
    c.diags.extend(crate::removed::found(items));
    c.walk(items);
    c.lost_values(items);
    c.top_signatures();
    c.diags.iter_mut().for_each(crate::fix::complete);
    crate::hints::default_values(&mut c.diags);
    crate::hints::said_once(&mut c.diags);
    Analysis { diagnostics: c.diags, signatures: c.needs.signatures.unwrap_or_default(), types: c.name_types.unwrap_or_default() }
}

/// The signatures inferred for the functions of a module, by the place of
/// their definition: `fn area(side: Int|Float) -> Int|Float`.
pub fn signatures(items: &[Item], know: &Knowledge) -> HashMap<Span, Signature> {
    analyze(items, know, false, true).signatures
}

/// Checks a module like `check`, and also gives the type inferred for each
/// name it defines, by the place where the name is written: values, local
/// names, names given by a pattern, parameters, and functions (their type
/// tells what they give back). The language server shows them in the editor.
/// A name defined in code that is walked several times (a function given to
/// `map` and called elsewhere) gets the type that holds every time. Only what
/// is certain is useful: `Ty::is_known` says when a type says something.
///
/// Parameters get the type the checker gives them while checking the body
/// (`Any`); what the code needs of them is in the signatures of [`analyze`].
pub fn check_with_types(items: &[Item], know: &Knowledge, repl: bool) -> (Vec<Diagnostic>, HashMap<Span, Ty>) {
    let a = analyze_all(items, know, repl, false, true);
    (a.diagnostics, a.types)
}

/// The types inferred for the top-level names of a module, without checking
/// it. The tests use it to verify that every value a program computes has
/// the type inferred for it.
#[doc(hidden)]
pub fn top_level_types(items: &[Item], know: &Knowledge) -> HashMap<Sym, Ty> {
    let mut c = Checker::new(items, know, false);
    c.infer_types(items);
    c.gtypes
}

/// How many times the module may be walked to infer the types of its
/// top-level definitions, before what still changes is given up.
const MAX_ROUNDS: usize = 12;

struct Local {
    sym: Sym,
    span: Span,
    used: bool,
    warn: bool,
    /// For a local function: its number of parameters and signature.
    info: Option<GlobalInfo>,
    ty: Ty,
    /// For a local function: its definition.
    def: Option<Rc<FnDef>>,
    /// A parameter of a function being checked (or another name for it):
    /// the depth of that function, and the number of the parameter.
    param: Option<(usize, usize)>,
}

enum Res {
    Local(Option<GlobalInfo>, Option<Rc<FnDef>>),
    Global(GlobalInfo),
    Unknown,
}

/// A function, or a test, being checked.
struct Running {
    /// What it may give before its last line, with `return` or `?`.
    early: Ty,
    /// What its `?` may give.
    tries: Ty,
    /// What each `return` gives, and where.
    returns: Vec<(Span, Ty)>,
    /// Where its names start in `scopes`.
    scope: usize,
    /// Its name (none: a function without a name, or a test).
    name: Option<Sym>,
    /// It is a test.
    test: bool,
    /// Where it may first leave with an `Err(...)`.
    fails: Option<Span>,
    /// How many loops were around it: they are not its own.
    loops: usize,
}

struct Checker<'a> {
    /// How many loops of the function being checked are around this place.
    loops: usize,
    know: &'a Knowledge,
    own: HashMap<Sym, GlobalInfo>,
    ctors: HashMap<Sym, CtorMeta>,
    /// For each field name, the kinds of the values built by the constructors
    /// that have it (see `need_field`): made when needed from `ctors`, and
    /// forgotten when `ctors` changes.
    field_kinds: Option<SymMap<types::Kinds>>,
    types: HashMap<Sym, Vec<Sym>>,
    /// Top-level values already defined at this point of the file.
    defined: HashSet<Sym>,
    scopes: Vec<Vec<Local>>,
    /// The names that get a new value after their first one.
    assigned: assign::Assigned,
    fn_depth: usize,
    diags: Vec<Diagnostic>,
    repl: bool,
    /// Names bound by a record pattern under the field's own name (`{age}`).
    field_binds: HashSet<Span>,
    /// Field names written in the records of this module (for `record.f()`).
    record_fields: HashSet<Rc<str>>,
    /// Types of the top-level values and functions of this module.
    gtypes: HashMap<Sym, Ty>,
    /// The definitions of the top-level functions of this module.
    fn_defs: HashMap<Sym, Rc<FnDef>>,
    /// The functions (and tests) being checked, innermost last.
    running: Vec<Running>,
    /// The names that the `name = value` being checked gives.
    giving: Vec<Sym>,
    /// The name being looked for is the function of a call.
    called: bool,
    /// The type written for the result of the function being checked.
    written_result: Option<Ty>,
    /// Where the names given by `name = value` in blocks are; those whose
    /// block is over, with how many functions were being checked; and those
    /// already said to be lost.
    block_names: HashSet<Span>,
    /// Those written `name = value`, not in a pattern.
    plain_names: HashSet<Span>,
    gone: Vec<(Sym, Span, usize)>,
    /// Those of a `for`, with a first value of the same kind (`0`).
    loop_names: HashMap<Span, &'static str>,
    /// `MAX = 3`: the capitalized names that were meant to name a value,
    /// and where the first one is, already refused.
    capitals: HashMap<Sym, Span>,
    lost_names: HashSet<Sym>,
    lost_spans: HashSet<Span>,
    /// The names already said to have no value yet, and where.
    without_value: HashMap<Sym, Span>,
    /// For each block being checked, the functions and names it defines, to
    /// explain a name used before the line that defines it.
    block_defs: Vec<Vec<(Sym, Span, bool)>>,
    /// May the code just checked stop with an error (`assert`, `?`, an
    /// index, a function of the program...)? For tests.
    may_fail: bool,
    /// How many `fold` functions are being checked inside each other.
    folds: usize,
    /// The calls to a built-in function without effect, and whether what it
    /// gives is of the kind of its first argument (`push(xs 4)`).
    pure_calls: HashMap<Span, (&'static str, bool)>,
    /// The names that the file defines, anywhere: they may hide a built-in function.
    bound: HashSet<Sym>,
    /// The kinds of the names that get new values, for warnings only.
    kept: kept::Kept,
    /// What a call to a function may lose, by the place of its definition.
    ends: HashMap<Span, lost::Ends>,
    /// What each `return` of the last function checked gives, and where.
    returned: Vec<(Span, Ty)>,
    /// The last line of a file is being checked (see `lost_failure`).
    last_line: bool,
    /// What the functions do through those they call (see [`reach`]).
    reach: reach::Reach,
    /// Names of types defined more than once: their constructors may be those of any of them.
    types_defined_again: HashSet<Sym>,
    /// The types of the built-in functions used as values, computed once.
    builtin_types: HashMap<&'static str, Ty>,
    /// What the parameters of the functions must be (see [`needs`]).
    needs: needs::Needs,
    /// The types of the names defined, by place, when asked (`check_with_types`).
    name_types: Option<HashMap<Span, Ty>>,
    /// The functions and constructors of this module whose code writes types.
    own_written: HashMap<Sym, Rc<Written>>,
    /// The type variables of the types with parameters, those of this
    /// module included (see [`Knowledge::type_params`]).
    type_params: HashMap<Sym, Vec<Sym>>,
    /// Types whose parameters are not known (see [`Knowledge::params_unknown`]).
    params_unknown: HashSet<Sym>,
}

/// Built-in functions that only compute a value: no effect, no function of
/// the program called, and no error for arguments of the right kinds (a
/// line may call `sqrt(x)` or `int(t)` only to stop on a bad value).
const WITHOUT_EFFECT: &[&str] = &[
    "len",
    "upper",
    "lower",
    "capitalize",
    "trim",
    "split",
    "join",
    "contains",
    "starts_with",
    "ends_with",
    "chars",
    "lines",
    "is_digit",
    "is_letter",
    "is_space",
    "parse_int",
    "parse_float",
    "parse_json",
    "text",
    "type_of",
    "sin",
    "cos",
    "tan",
    "exp",
    "is_even",
    "is_odd",
    "first",
    "last",
    "get",
    "push",
    "reverse",
    "unique",
    "slice",
    "zip",
    "enumerate",
    "index_of",
    "is_empty",
    "keys",
    "values",
    "entries",
    "put",
    "remove",
    "unwrap_or",
    "is_some",
    "is_none",
    "is_ok",
    "is_err",
    "ok_or",
];

/// The built-in functions whose second argument is a regex.
const TAKE_A_REGEX: &[&str] =
    &["matches", "find_first", "find_all", "captures", "captures_all", "named_captures", "split_by", "replace_all"];

impl<'a> Checker<'a> {
    fn new(items: &[Item], know: &'a Knowledge, repl: bool) -> Checker<'a> {
        let mut c = Checker {
            loops: 0,
            know,
            own: HashMap::new(),
            ctors: know.ctors.clone(),
            field_kinds: None,
            types: know.types.clone(),
            defined: HashSet::new(),
            scopes: Vec::new(),
            assigned: assign::find(items, &|s| know.globals.get(&s).is_some_and(|g| g.kind == GKind::Value), repl),
            fn_depth: 0,
            diags: Vec::new(),
            repl,
            field_binds: HashSet::new(),
            record_fields: HashSet::new(),
            gtypes: HashMap::new(),
            fn_defs: HashMap::new(),
            running: Vec::new(),
            giving: Vec::new(),
            called: false,
            written_result: None,
            block_names: HashSet::new(),
            plain_names: HashSet::new(),
            gone: Vec::new(),
            loop_names: HashMap::new(),
            capitals: HashMap::new(),
            lost_names: HashSet::new(),
            lost_spans: HashSet::new(),
            without_value: HashMap::new(),
            block_defs: Vec::new(),
            may_fail: false,
            folds: 0,
            pure_calls: HashMap::new(),
            bound: lost::bound_names(items),
            kept: kept::Kept::default(),
            ends: HashMap::new(),
            returned: Vec::new(),
            last_line: false,
            reach: reach::Reach::default(),
            types_defined_again: know.types_defined_again.clone(),
            builtin_types: HashMap::new(),
            needs: needs::Needs::default(),
            name_types: None,
            own_written: HashMap::new(),
            type_params: know.type_params.clone(),
            params_unknown: know.params_unknown.clone(),
        };
        for item in items {
            match item {
                Item::Stmt(s) => fields_in_stmt(s, &mut c.record_fields),
                Item::Test(_, body, _) => fields_in_expr(body, &mut c.record_fields),
                _ => {}
            }
        }
        for item in items {
            if let Item::Stmt(Stmt::Let(p, _)) = item {
                c.note_capital(p);
            }
        }
        c.diags.append(&mut c.assigned.diags);
        if !repl {
            c.kept = kept::find(items, &c.assigned, &|s| c.surely_builtin(s).is_some());
        }
        c.collect(items);
        c
    }

    // ----- top level ---------------------------------------------------

    fn collect(&mut self, items: &[Item]) {
        let mut first: HashMap<Sym, Span> = HashMap::new();
        let mut type_first: HashMap<Sym, Span> = HashMap::new();
        for item in items {
            match item {
                Item::Stmt(Stmt::Fn(def)) => {
                    if let Some(n) = def.name {
                        if self.declare_global(n, def.span, func_info(def), &mut first) {
                            self.gtypes.insert(n, Ty::func(Some(def.arities()), Ty::Never, Some(def.signature().into())));
                            self.fn_defs.insert(n, def.clone());
                            if let Some(w) = Written::of_fn(def) {
                                self.own_written.insert(n, Rc::new(w));
                            }
                        }
                    }
                }
                Item::Stmt(Stmt::Let(p, _)) => {
                    let mut b = Vec::new();
                    p.bindings(&mut b);
                    for (s, sp) in b {
                        let info = GlobalInfo { kind: GKind::Value, arity: None, sig: Cow::Borrowed(""), span: Some(sp) };
                        if self.declare_global(s, sp, info, &mut first) {
                            // A value that changes may be anything.
                            let t = if self.assigned.globals.contains(&s) { Ty::Any } else { Ty::Never };
                            self.gtypes.insert(s, t);
                        }
                    }
                }
                Item::Type(t) => {
                    let name = t.name.name();
                    if BUILTIN_TYPES.contains(&&*name) {
                        self.diags.push(
                            Diagnostic::error("E011", t!("the type `{name}` is part of Rythme", "le type `{name}` fait partie de Rythme"))
                                .at(t.span)
                                .help(t!("give your type another name", "donnez un autre nom à votre type")),
                        );
                        continue;
                    }
                    if let Some(prev) = type_first.get(&t.name) {
                        if !self.repl {
                            self.diags.push(
                                Diagnostic::error("E011", t!("the type `{}` is already defined", "le type `{}` est déjà défini", t.name))
                                    .at(t.span)
                                    .secondary(*prev, t!("first defined here", "défini une première fois ici"))
                                    .help(t!("give it another name", "donnez-lui un autre nom")),
                            );
                        }
                        continue;
                    }
                    type_first.insert(t.name, t.span);
                    if self.know.types.contains_key(&t.name) {
                        self.types_defined_again.insert(t.name);
                    }
                    for v in &t.variants {
                        let mut seen: HashSet<Sym> = HashSet::new();
                        for f in &v.fields {
                            if !seen.insert(*f) {
                                self.diags.push(
                                    Diagnostic::error(
                                        "E011",
                                        t!("the field `{f}` appears twice in `{}`", "le champ `{f}` apparaît deux fois dans `{}`", v.name),
                                    )
                                    .at(v.span),
                                );
                            }
                        }
                        self.declare_global(v.name, v.span, ctor_info(v), &mut first);
                        self.ctors.insert(v.name, CtorMeta { type_name: t.name, arity: v.fields.len(), fields: v.fields.clone() });
                        self.field_kinds = None;
                        if let Some(w) = Written::of_variant(v) {
                            self.own_written.insert(v.name, Rc::new(w));
                        }
                    }
                    self.types.insert(t.name, t.variants.iter().map(|v| v.name).collect());
                    set_params(&mut self.type_params, &mut self.params_unknown, t);
                }
                _ => {}
            }
        }
    }

    /// A name given to a used file cannot name anything else: `geo.x`
    /// always means `x` of that file.
    fn hides_module(&mut self, s: Sym, span: Span) {
        let Some(m) = self.know.modules.get(&s) else { return };
        let file = &m.file;
        self.diags.push(
            Diagnostic::error("E011", t!("`{s}` is already the name of the file `{file}`", "`{s}` est déjà le nom du fichier `{file}`"))
                .at(span)
                .help(t!(
                    "choose another name here, or give the file another one: `use ... as other_name`",
                    "choisissez un autre nom ici, ou donnez-en un autre au fichier : `use ... as autre_nom`"
                )),
        );
    }

    /// Returns false if the name was already defined.
    fn declare_global(&mut self, s: Sym, span: Span, info: GlobalInfo, first: &mut HashMap<Sym, Span>) -> bool {
        self.hides_module(s, span);
        if !self.repl {
            if let Some(prev) = first.get(&s) {
                // `total = 0`, then `total = total + 1`: a new value for the same name.
                if info.kind == GKind::Value && self.own.get(&s).is_some_and(|g| g.kind == GKind::Value) {
                    return false;
                }
                let mut d = Diagnostic::error("E011", t!("`{s}` is already defined", "`{s}` est déjà défini"))
                    .at(span)
                    .label(t!("defined again here", "défini à nouveau ici"))
                    .secondary(*prev, t!("first defined here", "défini une première fois ici"));
                d = if matches!(info.kind, GKind::Ctor | GKind::CtorValue) {
                    d.help(t!(
                        "a constructor belongs to a single type: rename one of them",
                        "un constructeur appartient à un seul type : renommez l'un des deux"
                    ))
                } else if info.kind == GKind::Func {
                    d.help(t!(
                        "to give several definitions to a function (one per case), write them one right after the other",
                        "pour donner plusieurs définitions à une fonction (une par cas), écrivez-les les unes juste après les autres"
                    ))
                } else {
                    d.help(t!("choose another name for one of them", "choisissez un autre nom pour l'un des deux"))
                };
                self.diags.push(d);
                return false;
            }
            if let Some(g) = self.know.globals.get(&s) {
                match g.kind {
                    // The functions of windows (`label`, `row`, `line`, `play`...) came
                    // after 1.0 with common words: programs that already use them
                    // for their own things keep running without a warning.
                    GKind::Builtin if crate::builtins::lookup(&s.name()).is_some_and(|b| b.cat == crate::builtins::Category::Window) => {}
                    // A function given by the program that embeds Rythme (a
                    // web framework's `header`) may be defined again freely.
                    GKind::Builtin if g.arity.is_some() && builtin_name(g).is_none() => {}
                    GKind::Builtin => self.diags.push(
                        // `pi` is a value, not a function.
                        Diagnostic::warning("W003", match g.arity {
                            Some(_) => t!("`{s}` hides the built-in function `{s}`", "`{s}` masque la fonction intégrée `{s}`"),
                            None => t!("`{s}` hides the built-in value `{s}`", "`{s}` masque la valeur intégrée `{s}`"),
                        })
                        .at(span)
                            .help(t!(
                                "in this file, `{s}` will now mean your definition; choose another name to keep the built-in one",
                                "dans ce fichier, `{s}` désignera désormais votre définition ; choisissez un autre nom pour garder celle intégrée"
                            )),
                    ),
                    _ => {
                        let mut d = Diagnostic::error("E011", t!("`{s}` is already defined", "`{s}` est déjà défini")).at(span);
                        d = match g.span {
                            Some(prev) => d.secondary(prev, t!("first defined here", "défini une première fois ici")),
                            None => d.note(t!("`{s}` is part of Rythme", "`{s}` fait partie de Rythme")),
                        };
                        self.diags.push(d.help(t!("choose another name", "choisissez un autre nom")));
                        return false;
                    }
                }
            }
        }
        first.insert(s, span);
        self.own.insert(s, info);
        true
    }

    /// Infers the types of the top-level values and functions. They may use
    /// each other in any order, and functions may call themselves: starting
    /// from "no value" for all of them, the module is walked again and again
    /// until their types stop changing. Only the last walk reports problems.
    /// Then what the parameters of the functions must be.
    fn infer(&mut self, items: &[Item]) {
        self.infer_types(items);
        self.infer_needs(&callees_first(items));
    }

    fn infer_types(&mut self, items: &[Item]) {
        if self.gtypes.is_empty() {
            return;
        }
        let order = callees_first(items);
        let reported = self.diags.len();
        for attempt in 0..2 {
            let mut changed: Vec<Sym> = Vec::new();
            for _ in 0..MAX_ROUNDS {
                let before = self.gtypes.clone();
                for def in &order {
                    self.top_fn(def);
                }
                for item in items {
                    if let Item::Stmt(Stmt::Let(p, e)) = item {
                        self.top_let(p, e);
                    }
                }
                self.diags.truncate(reported);
                self.defined.clear();
                self.gone.clear();
                self.lost_names.clear();
                self.without_value.clear();
                changed = self.gtypes.iter().filter(|(s, t)| before.get(s) != Some(t)).map(|(s, _)| *s).collect();
                if changed.is_empty() {
                    return;
                }
            }
            // Rare: what still changes is given up (it may be anything), and
            // the others are inferred again from there.
            let give_up: Vec<Sym> = if attempt == 0 { changed } else { self.gtypes.keys().copied().collect() };
            for s in give_up {
                if let Some(t) = self.gtypes.get_mut(&s) {
                    *t = match t {
                        Ty::Func(f) => Ty::func(f.arity, Ty::Any, f.sig.clone()),
                        _ => Ty::Any,
                    };
                }
            }
        }
    }

    /// Records a type that a top-level name may have.
    fn set_global(&mut self, s: Sym, t: Ty) {
        if let Some(old) = self.gtypes.get_mut(&s) {
            *old = old.join(&t).limit();
        }
    }

    fn walk(&mut self, items: &[Item]) {
        // The value of the last expression is shown by the REPL and `rythme -e`;
        // the values of the other top-level expressions are lost.
        let last_expr = items.iter().rposition(|it| matches!(it, Item::Stmt(Stmt::Expr(_))));
        self.needs.reporting = true;
        self.find_reach(items);
        self.check_written_types(items);
        for (i, item) in items.iter().enumerate() {
            if let (Item::Stmt(s), Some(Item::Stmt(next))) = (item, items.get(i + 1)) {
                self.outside_else(s, indent::start_of(next));
            }
            if let Item::Stmt(Stmt::Expr(e)) = item {
                if Some(i) != last_expr && !has_effect(e, &|name| self.may_call(name), &self.assigned.sites) {
                    self.nothing_done(e);
                } else if Some(i) == last_expr && self.know.last_is_lost {
                    self.not_called(e);
                }
            }
            match item {
                Item::Stmt(Stmt::Fn(def)) => self.top_fn(def),
                Item::Stmt(Stmt::Let(p, e)) => self.top_let(p, e),
                Item::Stmt(Stmt::Expr(e)) => {
                    self.expr(e);
                    if Some(i) != last_expr {
                        self.lost_result(e);
                    } else if self.know.last_is_lost {
                        self.lost_failure(e);
                    }
                }
                Item::Test(_, body, span) => {
                    self.fn_depth += 1;
                    self.enter();
                    if let Some(f) = self.running.last_mut() {
                        f.test = true;
                    }
                    self.scopes.push(Vec::new());
                    self.may_fail = false;
                    let t = match &body.kind {
                        ExprKind::Block(stmts) => self.stmts(stmts),
                        _ => self.expr(body),
                    };
                    self.pop_scope();
                    // A `return false` makes it fail too.
                    let Running { early, loops, .. } = self.running.pop().expect("the test");
                    self.loops = loops;
                    self.forget_gone();
                    self.fn_depth -= 1;
                    self.test_checks_something(body, &t.join(&early), *span);
                }
                Item::Type(t) => self.type_rule(t),
                Item::Use(..) => {}
            }
        }
    }

    fn top_fn(&mut self, def: &FnDef) {
        let t = self.func(def, None);
        self.note_type(def.span, &t);
        if let Some(name) = def.name {
            // In the REPL, a function defined again in the same input replaces
            // the first definition: only the last one says what it is.
            let kept = self.fn_defs.get(&name).is_none_or(|d| std::ptr::eq(&**d, def));
            if kept && self.own.get(&name).is_some_and(|g| g.kind == GKind::Func) {
                self.set_global(name, t);
                self.narrow_top(name);
            }
        }
    }

    /// The value of `pattern = value`, before the names of the pattern have it.
    fn given(&mut self, p: &Pattern, e: &Expr) -> Ty {
        let mut names = Vec::new();
        p.bindings(&mut names);
        let around = std::mem::replace(&mut self.giving, names.iter().map(|(s, _)| *s).collect());
        let t = self.expr(e);
        // Read without a value (said there): not also "never used".
        for (s, at) in names {
            if !self.giving.contains(&s) {
                self.assigned.refused.insert(at);
            }
        }
        self.giving = around;
        t
    }

    /// `total += x` for a `total` without a value: it needs a first one, or
    /// it is another name, badly written.
    fn no_value_yet(&mut self, s: Sym, span: Span) {
        self.giving.retain(|n| *n != s);
        // Said once. (What is checked twice loses the messages of the first time.)
        if let Some(at) = self.without_value.get(&s) {
            if self.diags.iter().any(|d| d.code == "E003" && d.span == Some(*at)) {
                return;
            }
        }
        // `x =`, then `print(x)` on the line below: a line that is not finished.
        if let Some(d) = crate::mistakes::unfinished_line(s, span) {
            if !self.diags.iter().any(|o| o.code == d.code && o.span == d.span) {
                self.diags.push(d);
            }
            return;
        }
        self.without_value.insert(s, span);
        let values = self.scopes.iter().flatten().filter(|l| l.info.is_none()).map(|l| l.sym);
        let values: Vec<Rc<str>> = values.chain(self.defined.iter().copied()).filter(|v| *v != s).map(|v| v.name()).collect();
        let mut d = no_value_yet(s, span);
        if let Some(best) = suggest::closest(&s.name(), values.iter().map(|v| &**v)) {
            d = d.note(t!("if you meant `{best}`, write that name instead", "si vous vouliez dire `{best}`, écrivez plutôt ce nom"));
        }
        self.diags.push(d);
    }

    /// `sum = sum(xs)` at the top level: `sum` is the name of the file there.
    fn hidden_by_its_line(&mut self, s: Sym, span: Span) {
        self.giving.retain(|n| *n != s);
        self.diags.push(
            Diagnostic::error(
                "E003",
                t!(
                    "on this line, `{s}` is already the new name, which has no value yet",
                    "sur cette ligne, `{s}` est déjà le nouveau nom, qui n'a pas encore de valeur"
                ),
            )
            .at(span)
            .label(t!("used here", "utilisé ici"))
            .help(t!(
                "choose another name, so that `{s}` keeps its meaning, like\n  my_{s} = ...",
                "choisissez un autre nom, pour que `{s}` garde son sens, comme\n  mon_{s} = ..."
            )),
        );
    }

    fn top_let(&mut self, p: &Pattern, e: &Expr) {
        let t = self.given(p, e);
        let t = self.written_value(p, e, &t);
        if self.capital_name(p, e) {
            return;
        }
        self.pattern(p);
        self.let_pattern(p, e, &t);
        let mut b = Vec::new();
        p.bindings(&mut b);
        let mut tys = Vec::new();
        self.binding_types(p, &t, &mut tys);
        self.check_duplicates(&b, Some(p.span));
        for ((s, sp), t) in b.into_iter().zip(tys) {
            self.note_type(sp, &t);
            self.defined.insert(s);
            if self.own.get(&s).is_some_and(|g| g.kind == GKind::Value) {
                self.set_global(s, t);
            }
        }
    }

    /// A line that only calls a built-in function without effect, like
    /// `push(list 4)`, does nothing: values never change.
    fn lost_result(&mut self, e: &Expr) {
        self.lost_result_among(e, &mut Vec::new());
    }

    /// `hidden`: the names of the cases of `match` around it, which are not
    /// those to change.
    fn lost_result_among(&mut self, e: &Expr, hidden: &mut Vec<(Sym, Span)>) {
        // The value of a branch is lost with the one of the whole.
        match &e.kind {
            ExprKind::If(_, yes, no) => {
                self.lost_result_among(yes, hidden);
                return self.lost_result_among(no, hidden);
            }
            ExprKind::Match(_, arms) => {
                for a in arms {
                    let around = hidden.len();
                    a.pat.bindings(hidden);
                    self.lost_result_among(&a.body, hidden);
                    hidden.truncate(around);
                }
                return;
            }
            ExprKind::Block(stmts) => {
                if let Some(Stmt::Expr(last)) = stmts.last() {
                    self.lost_result_among(last, hidden);
                }
                return;
            }
            _ => {}
        }
        let span = e.span;
        if self.last_line {
            return self.lost_call(e, hidden);
        }
        let Some((name, same_kind)) = self.pure_calls.remove(&span) else { return self.lost_call(e, hidden) };
        let sig = crate::builtins::lookup(name).map(|b| b.sig).unwrap_or(name);
        let changed = changed_name(e).filter(|(name, _)| same_kind && self.can_change(*name) && !hidden.iter().any(|(h, _)| h == name));
        self.diags.push(result_lost(name, sig, changed).at(span));
    }

    /// `if ready then "go"`: without an `else`, an `if` is only for what it
    /// does. A branch that only computes a value was meant to give it.
    fn value_without_else(&mut self, branch: &Expr, whole: Span) {
        // (`unless`, removed in Rythme 3.0, already has its error.)
        let word = |f: &crate::source::SourceFile| f.text.get(whole.start as usize..).is_some_and(|code| code.starts_with("unless"));
        if crate::source::get(whole.file).is_some_and(|f| word(&f)) {
            return;
        }
        let mut last = branch;
        while let ExprKind::Block(stmts) = &last.kind {
            let Some(Stmt::Expr(e)) = stmts.last() else { return };
            last = e;
        }
        if matches!(last.kind, ExprKind::Unit)
            // (An unknown name, with its own help.)
            || matches!(last.kind, ExprKind::Var(s) if &*s.name() == "pass" && !self.may_call("pass"))
            || has_effect(last, &|n| self.own.contains_key(&Sym::new(n)) || crate::builtins::lookup(n).is_some(), &self.assigned.sites)
        {
            return;
        }
        self.diags.push(
            Diagnostic::error("E019", t!("this `if` has no `else`", "ce `if` n'a pas de `else`"))
                .at(last.span)
                .label(t!("this value is only given in one case", "cette valeur n'est donnée que dans un cas"))
                .secondary(Span::new(whole.file, whole.start as usize, whole.start as usize + 2), t!("in this `if`", "dans ce `if`"))
                .help(t!(
                    "to give a value, `if` needs both cases:\n  if age >= 18 then \"adult\" else \"minor\"",
                    "pour donner une valeur, `if` a besoin des deux cas :\n  if age >= 18 then \"majeur\" else \"mineur\""
                )),
        );
    }

    /// A test fails when it stops with an error, or ends with `false`,
    /// `None` or `Err(...)`. One that can do none of these never fails.
    fn test_checks_something(&mut self, body: &Expr, t: &Ty, span: Span) {
        if self.may_fail || !t.is_known() || !t.never(BOOL | OPTION | RESULT) {
            return;
        }
        let at = match &body.kind {
            ExprKind::Block(stmts) => match stmts.last() {
                Some(Stmt::Expr(e)) => e.span,
                _ => span,
            },
            _ => body.span,
        };
        self.diags.push(
            Diagnostic::warning("W007", t!("this test can never fail", "ce test ne peut jamais échouer"))
                .at(at)
                .label(t!(
                    "its result, {}, is never compared with what is expected",
                    "son résultat, {}, n'est jamais comparé à ce qui est attendu",
                    what(None, t)
                ))
                .note(t!(
                    "a test fails only when it stops with an error, or ends with `false`, `None` or `Err(...)`;\nnothing in this one can",
                    "un test n'échoue que s'il s'arrête sur une erreur, ou s'il finit par `false`, `None` ou `Err(...)` ;\nrien dans celui-ci ne le peut"
                ))
                .help(t!(
                    "compare the result with what you expect: `assert_eq(actual expected)`",
                    "comparez le résultat avec ce que vous attendez : `assert_eq(obtenu attendu)`"
                )),
        );
    }

    // ----- scopes ------------------------------------------------------

    /// Records the type of the name written at `span`, for `check_with_types`.
    fn note_type(&mut self, span: Span, ty: &Ty) {
        if let Some(types) = &mut self.name_types {
            let t = match types.get(&span) {
                Some(old) => old.join(ty),
                None => ty.clone(),
            };
            types.insert(span, t);
        }
    }

    fn declare_local(&mut self, s: Sym, span: Span, warn: bool, ty: Ty) {
        self.declare_local_fn(s, span, warn, None, ty, None);
    }

    fn declare_local_fn(&mut self, s: Sym, span: Span, warn: bool, info: Option<GlobalInfo>, ty: Ty, def: Option<Rc<FnDef>>) {
        // A new value for a name that has one: nothing new to declare.
        if self.assigned.sites.contains(&span) {
            return;
        }
        // What is known of a name that changes is only known where it is
        // given: the checker knows nothing of it.
        let (info, ty, def) = if self.assigned.locals.contains(&span) { (None, Ty::Any, None) } else { (info, ty, def) };
        self.hides_module(s, span);
        let scope = self.scopes.last_mut().expect("scope");
        if let Some(prev) = scope.iter().find(|l| l.sym == s).map(|l| l.span) {
            self.diags.push(
                Diagnostic::error("E011", t!("`{s}` is already defined", "`{s}` est déjà défini"))
                    .at(span)
                    .label(t!("defined again here", "défini à nouveau ici"))
                    .secondary(prev, t!("first defined here", "défini une première fois ici"))
                    .help(t!("choose another name for one of them", "choisissez un autre nom pour l'un des deux")),
            );
            return;
        }
        // A local function gets its type once its body is checked (`set_local_type`).
        if info.is_none() {
            self.note_type(span, &ty);
        }
        let scope = self.scopes.last_mut().expect("scope");
        scope.push(Local { sym: s, span, used: false, warn, info, ty, def, param: None });
    }

    /// Gives its type to a local function, once its body is checked.
    fn set_local_type(&mut self, s: Sym, span: Span, ty: Ty) {
        self.note_type(span, &ty);
        if let Some(l) = self.scopes.last_mut().and_then(|scope| scope.iter_mut().rev().find(|l| l.sym == s && l.span == span)) {
            l.ty = ty;
        }
    }

    fn pop_scope(&mut self) {
        let Some(scope) = self.scopes.pop() else { return };
        let depth = self.running.len();
        for l in scope {
            if self.block_names.contains(&l.span) {
                self.gone.push((l.sym, l.span, depth));
            }
            let name = l.sym.name();
            if l.warn && !l.used && !name.starts_with('_') && !self.assigned.refused.contains(&l.span) && !self.lost_spans.contains(&l.span)
            {
                if let Some(d) = self.name_of_outside(l.sym, l.span).filter(|_| l.info.is_none()) {
                    self.diags.push(d);
                    continue;
                }
                // In `{name age} = person`, renaming `age` would read another field.
                let help = if self.field_binds.contains(&l.span) {
                    t!(
                        "remove `{name}` from the pattern, or write `{name}: _{name}` if this is on purpose",
                        "retirez `{name}` du motif, ou écrivez `{name}: _{name}` si c'est voulu"
                    )
                } else {
                    t!("remove it, or name it `_{name}` if this is on purpose", "supprimez-le, ou nommez-le `_{name}` si c'est voulu")
                };
                self.diags
                    .push(Diagnostic::warning("W001", t!("`{name}` is never used", "`{name}` n'est jamais utilisé")).at(l.span).help(help));
            }
        }
    }

    /// The names of a function are not those of a block around what follows it.
    fn forget_gone(&mut self) {
        let depth = self.running.len();
        self.gone.retain(|(.., d)| *d <= depth);
    }

    fn check_duplicates(&mut self, b: &[(Sym, Span)], whole: Option<Span>) -> Vec<bool> {
        let mut ok = Vec::with_capacity(b.len());
        for (i, (s, sp)) in b.iter().enumerate() {
            if let Some((_, prev)) = b[..i].iter().find(|(t, _)| t == s) {
                self.diags.push(
                    Diagnostic::error("E011", t!("`{s}` appears twice in this pattern", "`{s}` apparaît deux fois dans ce motif"))
                        .at(*sp)
                        .secondary(*prev, t!("first here", "une première fois ici"))
                        .help(
                            crate::mistakes::repeated_type(*s)
                                .or_else(|| whole.and_then(crate::mistakes::parts_in_pattern))
                                .unwrap_or_else(|| {
                                    t!(
                                "use two different names, then compare them with `==` in a condition: `[a b] if a == b -> ...`",
                                "utilisez deux noms différents, puis comparez-les avec `==` dans une condition : `[a b] if a == b -> ...`"
                            )
                                }),
                        ),
                );
                ok.push(false);
            } else {
                ok.push(true);
            }
        }
        ok
    }

    /// Declares the names of a pattern that receives a value of type `ty`.
    fn bind_pattern(&mut self, p: &Pattern, warn: bool, ty: &Ty) {
        self.pattern(p);
        let mut b = Vec::new();
        p.bindings(&mut b);
        let mut tys = Vec::new();
        self.binding_types(p, ty, &mut tys);
        let ok = self.check_duplicates(&b, Some(p.span));
        for (((s, sp), ok), t) in b.into_iter().zip(ok).zip(tys) {
            if ok {
                self.declare_local(s, sp, warn, t);
            }
        }
    }

    /// A local name: marks it as used, and gives what it is.
    /// May `value.name` call something named `name`: a local name, or a
    /// global one (a function, or a value that may be one)?
    fn may_call(&self, name: &str) -> bool {
        let s = Sym::new(name);
        self.scopes.iter().flatten().any(|l| l.sym == s && !l.ty.never(FUNC))
            || self.own.get(&s).or_else(|| self.know.globals.get(&s)).is_some_and(|g| g.kind != GKind::Ctor && g.kind != GKind::CtorValue)
    }

    /// Not a name of the program that is surely a text, a number...
    fn may_be_function(&self, s: Sym) -> bool {
        match self.scopes.iter().flatten().rev().find(|l| l.sym == s) {
            Some(l) => !l.ty.is_known() || !l.ty.never(FUNC),
            None => {
                self.own.get(&s).is_none_or(|g| g.kind != GKind::Value)
                    || self.gtypes.get(&s).is_none_or(|t| !t.is_known() || !t.never(FUNC))
            }
        }
    }

    fn find_local(&mut self, s: Sym) -> Option<(Res, Ty)> {
        let l = self.scopes.iter_mut().rev().flat_map(|scope| scope.iter_mut().rev()).find(|l| l.sym == s)?;
        l.used = true;
        let r = (Res::Local(l.info.clone(), l.def.clone()), l.ty.clone());
        self.note_use(&r);
        Some(r)
    }

    fn resolve(&mut self, s: Sym, span: Span) -> (Res, Ty) {
        let called = std::mem::take(&mut self.called);
        if let Some(r) = self.find_local(s) {
            return r;
        }
        if let Some(g) = self.own.get(&s) {
            if g.kind == GKind::Value && self.fn_depth == 0 && !self.defined.contains(&s) && !self.repl {
                if g.span.is_some_and(|def| def.file == span.file && def.start <= span.start) {
                    if called && self.know.globals.contains_key(&s) {
                        self.hidden_by_its_line(s, span);
                    } else if called {
                        self.giving.retain(|n| *n != s);
                        self.unknown(s, span, called);
                    } else {
                        self.no_value_yet(s, span);
                    }
                    return (Res::Unknown, Ty::Never);
                }
                let mut d = Diagnostic::error("E003", t!("`{s}` is used before being defined", "`{s}` est utilisé avant d'être défini"))
                    .at(span)
                    .label(t!("used here", "utilisé ici"));
                if let Some(def) = g.span {
                    d = d.secondary(def, t!("defined later, here", "défini plus loin, ici"));
                }
                self.diags.push(d.help(t!("move the definition above this line", "déplacez la définition au-dessus de cette ligne")));
                return (Res::Unknown, Ty::Never);
            }
            let g = g.clone();
            let ty = self.own_type(s, &g);
            let r = (Res::Global(g), ty);
            self.note_use(&r);
            return r;
        }
        if let Some(g) = self.know.globals.get(&s) {
            let g = g.clone();
            let ty = self.known_type(s, &g);
            let r = (Res::Global(g), ty);
            self.note_use(&r);
            return r;
        }
        if let Some(m) = self.know.modules.get(&s) {
            let file = &m.file;
            let example = m.names.iter().find(|n| !n.is_ctor()).or(m.names.first()).map_or("name".into(), |n| n.to_string());
            self.diags.push(
                Diagnostic::error(
                    "E003",
                    t!("`{s}` is the name of the file `{file}`, not a value", "`{s}` est le nom du fichier `{file}`, pas une valeur"),
                )
                .at(span)
                .help(t!(
                    "write `{s}.` and the name of one of its definitions, like `{s}.{example}`",
                    "écrivez `{s}.` puis le nom d'une de ses définitions, comme `{s}.{example}`"
                )),
            );
            return (Res::Unknown, Ty::Never);
        }
        if called {
            // `length = length(xs)`: not the first value of `length`.
            self.giving.retain(|n| *n != s);
        }
        self.unknown(s, span, called);
        (Res::Unknown, Ty::Never)
    }

    /// Notes that the code uses something that may check a value: anything
    /// but plain data, constructors and built-in functions other than
    /// `assert`, `assert_eq`, `check_all` and `fail`.
    fn note_use(&mut self, (res, ty): &(Res, Ty)) {
        let plain = match res {
            Res::Global(g) if g.kind == GKind::Builtin => !matches!(builtin_name(g), Some("assert" | "assert_eq" | "check_all" | "fail")),
            Res::Global(g) if matches!(g.kind, GKind::Ctor | GKind::CtorValue) => true,
            _ => matches!(ty, Ty::Unit | Ty::Bool | Ty::Int | Ty::Float | Ty::Num | Ty::Text),
        };
        if !plain {
            self.may_fail = true;
        }
    }

    /// The type of a top-level name of this module.
    fn own_type(&self, s: Sym, g: &GlobalInfo) -> Ty {
        match g.kind {
            GKind::Ctor => self.ctor_fn_type(s),
            GKind::CtorValue => self.ctor_value_type(s),
            // A value that hides a built-in function (or, in the REPL, an
            // earlier value) is still the old one until its line has run.
            GKind::Value if self.know.globals.contains_key(&s) => Ty::Any,
            _ => self.gtypes.get(&s).cloned().unwrap_or(Ty::Any),
        }
    }

    /// The type of a name defined before this module (built-in, `use`d file, REPL).
    fn known_type(&mut self, s: Sym, g: &GlobalInfo) -> Ty {
        match g.kind {
            GKind::Builtin if g.arity.is_none() && g.sig == "pi" => Ty::Float,
            GKind::Builtin => match builtin_name(g).and_then(crate::builtins::lookup) {
                Some(b) => self.builtin_types.entry(b.name).or_insert_with(|| types::builtin_value(b)).clone(),
                None => Ty::Any,
            },
            GKind::Func => Ty::func(g.arity, Ty::Any, Some(Rc::from(&*g.sig))),
            GKind::Ctor => self.ctor_fn_type(s),
            GKind::CtorValue => self.ctor_value_type(s),
            GKind::Value => self.know.value_types.get(&s).cloned().unwrap_or(Ty::Any),
        }
    }

    fn ctor_fn_type(&self, c: Sym) -> Ty {
        match self.ctors.get(&c) {
            Some(m) => Ty::func(
                Some((m.arity, m.arity)),
                Ty::data(m.type_name, Some(vec![(c, vec![Ty::Any; m.arity])])),
                Some(ctor_sig(c, &m.fields).into()),
            ),
            None => Ty::Any,
        }
    }

    fn ctor_value_type(&self, c: Sym) -> Ty {
        match self.ctors.get(&c) {
            Some(m) => Ty::data(m.type_name, Some(vec![(c, Vec::new())])),
            None => Ty::Any,
        }
    }

    /// The names of the program, then the built-in ones.
    fn visible_names(&self) -> (Vec<Rc<str>>, Vec<Rc<str>>) {
        let (mut own, mut builtin) = self.top_names();
        builtin.extend([Rc::from("true"), Rc::from("false")]);
        own.extend(self.scopes.iter().flatten().map(|l| l.sym.name()));
        (own, builtin)
    }

    /// The same, without those of the functions and blocks around.
    fn top_names(&self) -> (Vec<Rc<str>>, Vec<Rc<str>>) {
        let own = self.own.keys().map(|s| s.name());
        let (builtin, used): (Vec<_>, Vec<_>) =
            self.know.globals.iter().partition(|(s, g)| g.kind == GKind::Builtin || is_builtin_ctor(**s));
        let names = |known: Vec<(&Sym, &GlobalInfo)>| known.into_iter().map(|(s, _)| s.name()).collect::<Vec<_>>();
        (own.chain(names(used)).collect(), names(builtin))
    }

    /// `geometry.area(2)` without `use geometry`, when the file is there.
    fn unused_file(&self, s: Sym, span: Span, d: &Diagnostic) -> Option<Diagnostic> {
        let (file, names) = self.know.nearby.files.get(&s)?;
        let x = crate::fix::word_after_dot(span).filter(|x| names.contains(&Sym::new(x)))?;
        let d = d.clone().help(t!(
            "add `use {s}` at the top of the file: `{x}` is defined in `{file}`, in this folder",
            "ajoutez `use {s}` en haut du fichier : `{x}` est défini dans `{file}`, dans ce dossier"
        ));
        Some(crate::fix::only_use(d, span, &s.name()))
    }

    /// The name `s` is defined by a file used with a name, or by another
    /// file of the folder: which one, and how to write it.
    fn defined_elsewhere(&self, s: Sym, span: Span, called: bool, d: &Diagnostic) -> Option<Diagnostic> {
        let name = s.name();
        let mut modules: Vec<(&Sym, &ModuleMeta)> = self.know.modules.iter().filter(|(_, m)| m.names.contains(&s)).collect();
        modules.sort_by_key(|(n, _)| n.name());
        if let Some((m, meta)) = modules.first() {
            let file = &meta.file;
            return Some(d.clone().help(t!(
                "`{name}` is defined in `{file}`: write `{m}.{name}`",
                "`{name}` est défini dans `{file}` : écrivez `{m}.{name}`"
            )));
        }
        let (stem, file) = self.know.nearby.names.get(&s)?;
        // A name of this file with nearly the same letters is what was meant.
        let near = |n: &Sym| suggest::nearly(&name, &n.name()) && n.is_ctor() == s.is_ctor() && (!called || self.may_call(&n.name()));
        if self.own.keys().any(near) || self.scopes.iter().flatten().any(|l| near(&l.sym)) {
            return None;
        }
        let d = d.clone().help(t!(
            "`{name}` is defined in `{file}`: add `use {stem}` at the top of the file, then write `{stem}.{name}`",
            "`{name}` est défini dans `{file}` : ajoutez `use {stem}` en haut du fichier, puis écrivez `{stem}.{name}`"
        ));
        Some(crate::fix::add_use(d, span, stem, &name))
    }

    /// `geo.x` where `geo` names a used file: `x` is private, or not there.
    fn unknown_in_module(&mut self, m: Sym, x: Sym, span: Span) -> bool {
        let Some(meta) = self.know.modules.get(&m) else { return false };
        let file = &meta.file;
        let d = if meta.private.contains(&x) {
            Diagnostic::error("E003", t!("`{x}` is private to the file `{file}`", "`{x}` est privé au fichier `{file}`"))
                .at(span)
                .label(t!("private", "privé"))
                .note(t!(
                    "a name starting with `_` can only be used in its own file",
                    "un nom qui commence par `_` ne s'utilise que dans son propre fichier"
                ))
                .help(t!(
                    "to use it from other files, rename it without `_` in `{file}`",
                    "pour l'utiliser depuis d'autres fichiers, renommez-le sans `_` dans `{file}`"
                ))
        } else {
            let mut d = Diagnostic::error("E003", t!("the file `{file}` has no `{x}`", "le fichier `{file}` n'a pas de `{x}`"))
                .at(span)
                .label(t!("not in `{file}`", "absent de `{file}`"));
            let candidates: Vec<Rc<str>> = meta.names.iter().filter(|n| n.is_ctor() == x.is_ctor()).map(|n| n.name()).collect();
            if meta.names.contains(&Sym::new(&format!("{x}?"))) {
                // `m.adult?` without `(` right after it: `?` is the operator.
                d = d.help(t!(
                    "`{m}.{x}?` is a function of `{file}`, but without `(` right after it, `?` is the operator: call it, `{m}.{x}?(...)`, or give it as `fn(v) = {m}.{x}?(v)`",
                    "`{m}.{x}?` est une fonction de `{file}`, mais sans `(` juste après, `?` est l'opérateur : appelez-la, `{m}.{x}?(...)`, ou donnez-la comme `fn(v) = {m}.{x}?(v)`"
                ));
            } else if let Some(best) = suggest::closest(&x.name(), candidates.iter().map(|n| &**n)) {
                d = crate::fix::guess(d.help(t!("did you mean `{m}.{best}`?", "vouliez-vous dire `{m}.{best}` ?")), span, &x.name(), &best);
            } else if meta.names.is_empty() {
                d = d.note(t!(
                    "`{file}` defines nothing that other files can use",
                    "`{file}` ne définit rien que d'autres fichiers puissent utiliser"
                ));
            } else {
                let list: Vec<String> = meta.names.iter().take(12).map(|n| format!("`{m}.{n}`")).collect();
                let more = if meta.names.len() > 12 { ", ..." } else { "" };
                d = d.note(t!("`{file}` gives: {}{more}", "`{file}` donne : {}{more}", list.join(", ")));
            }
            d
        };
        self.diags.push(d);
        true
    }

    /// `break` or `continue`, an unknown name here: outside of a loop, or
    /// where a value is expected.
    fn stray_jump(&mut self, s: Sym, span: Span) {
        let in_test = self.running.last().is_some_and(|f| f.test);
        if self.loops > 0 {
            let help = if crate::parser::jump_is_a_name(s, span.file) {
                t!(
                    "this file uses `{s}` as a name: give that name another one, then `{s}` alone on its line is about the loop",
                    "ce fichier utilise `{s}` comme nom : changez ce nom, puis `{s}` seul sur sa ligne concernera la boucle"
                )
            } else {
                t!(
                    "write `{s}` on its own line, or after `then`: `if x > 3 then {s}`",
                    "écrivez `{s}` sur sa propre ligne, ou après `then` : `if x > 3 then {s}`"
                )
            };
            self.diags.push(crate::parser::jump_alone(s, span).help(help));
            return;
        }
        let d = Diagnostic::error("E016", t!("`{s}` can only be used in a loop", "`{s}` ne peut être utilisé que dans une boucle"))
            .at(span)
            .label(t!("no loop around it", "pas de boucle autour"));
        self.diags.push(d.help(match (self.running.last().map(|f| f.name), &*s.name()) {
            (Some(None), "break") if !in_test => t!(
                "a function given to `each` or `map` cannot stop it: use a loop, which `break` leaves:\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end",
                "une fonction donnée à `each` ou à `map` ne peut pas l'arrêter : utilisez une boucle, que `break` quitte :\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end"
            ),
            (Some(None), _) if !in_test => t!(
                "in a function given to `each` or `map`, `return` goes on to the next element; or use a loop:\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end",
                "dans une fonction donnée à `each` ou à `map`, `return` passe à l'élément suivant ; ou utilisez une boucle :\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end"
            ),
            (Some(_), _) if !in_test => {
                t!("to leave the function, use `return`", "pour quitter la fonction, utilisez `return`")
            }
            _ => t!(
                "write it in the body of a `for` or of a `while`; elsewhere, put what may not run in an `if`",
                "écrivez-le dans le corps d'un `for` ou d'un `while` ; ailleurs, mettez dans un `if` ce qui peut ne pas s'exécuter"
            ),
        }));
    }

    /// `called`: it is the function of a call (what a line or a block gave to
    /// such a name was not a function: this says nothing of it).
    fn unknown(&mut self, s: Sym, span: Span, called: bool) {
        if let Some((m, x)) = s.split_module() {
            if self.unknown_in_module(m, x, span) {
                return;
            }
        }
        let name = s.name();
        if let Some(file) = self.know.private.get(&s) {
            self.diags.push(
                Diagnostic::error("E003", t!("`{name}` is private to the file `{file}`", "`{name}` est privé au fichier `{file}`"))
                    .at(span)
                    .label(t!("private", "privé"))
                    .note(t!(
                        "a name starting with `_` can only be used in its own file",
                        "un nom qui commence par `_` ne s'utilise que dans son propre fichier"
                    )),
            );
            return;
        }
        if !called && (self.giving.contains(&s) || self.without_value.contains_key(&s)) {
            self.no_value_yet(s, span);
            return;
        }
        // `MAX = 3`, refused: said there.
        if self.capitals.contains_key(&s) {
            return;
        }
        if crate::parser::is_jump(s) {
            self.stray_jump(s, span);
            return;
        }
        // `next`, in Ruby.
        if &*name == "next" && self.loops > 0 && !called {
            let help = t!("in Rythme, this is called `{rythme}`", "en Rythme, cela s'appelle `{rythme}`", rythme = "continue");
            let d = Diagnostic::error("E003", t!("unknown name `{name}`", "nom inconnu `{name}`")).at(span);
            self.diags.push(crate::fix::guess(d.label(t!("not defined", "non défini")).help(help), span, &name, "continue"));
            return;
        }
        // Given in a block that is over: it was a name of that block.
        if let Some(&(_, at, _)) = self.gone.iter().rev().find(|(n, at, _)| *n == s && at.start < span.start && !called) {
            if self.lost_names.contains(&s) {
                return;
            }
            if let Some(first) = self.loop_names.get(&at) {
                self.diags.push(
                    Diagnostic::error("E003", t!("unknown name `{name}`", "nom inconnu `{name}`"))
                        .at(span)
                        .label(t!("not defined here", "non défini ici"))
                        .secondary(at, t!("a name of this loop only", "un nom de cette boucle seulement"))
                        .help(t!(
                            "to keep the last `{name}`, give another name a first value before the loop, like `last_{name} = {first}`,\nthen write `last_{name} = {name}` in the loop",
                            "pour garder le dernier `{name}`, donnez une première valeur à un autre nom avant la boucle, comme `dernier_{name} = {first}`,\npuis écrivez `dernier_{name} = {name}` dans la boucle"
                        )),
                );
                return;
            }
            // Used, but too late: not also "never used".
            self.diags.retain(|d| d.code != "W001" || d.span != Some(at));
            self.diags.push(
                Diagnostic::error("E003", t!("unknown name `{name}`", "nom inconnu `{name}`"))
                    .at(span)
                    .label(t!("not defined here", "non défini ici"))
                    .secondary(at, t!("a name of this block only", "un nom de ce bloc seulement"))
                    .help(first_value_help(s)),
            );
            return;
        }
        // Defined further down in a block around it: say so first.
        let later = self.block_defs.iter().rev().flatten().find(|(n, at, _)| *n == s && at.start > span.start).copied();
        // Defined by a file used with a name, or by another file of the folder.
        if later.is_none() {
            let d = Diagnostic::error("E003", t!("unknown name `{name}`", "nom inconnu `{name}`"))
                .at(span)
                .label(t!("not defined here", "non défini ici"));
            if let Some(d) = self.unused_file(s, span, &d).or_else(|| self.defined_elsewhere(s, span, called, &d)) {
                self.diags.push(d);
                return;
            }
        }
        let mut d =
            Diagnostic::error("E003", t!("unknown name `{name}`", "nom inconnu `{name}`")).at(span).label(t!("not defined", "non défini"));
        // Defined further down in a block around it: say so, not what other languages call it.
        if let Some((_, at, is_fn)) = later {
            d = d.secondary(at, t!("defined here, further down", "défini ici, plus bas")).help(if is_fn {
                t!(
                    "in a block, a function can be used only after it, unless they are written one after the other with nothing between them: move `{name}` up, next to the function that uses it",
                    "dans un bloc, une fonction ne s'utilise qu'après elle, sauf si elles sont écrites l'une après l'autre sans rien entre elles : remontez `{name}`, à côté de la fonction qui l'utilise"
                )
            } else {
                t!(
                    "in a block, a name can be used only after the line that defines it: move `{name} = ...` up",
                    "dans un bloc, un nom ne s'utilise qu'après la ligne qui le définit : remontez `{name} = ...`"
                )
            });
        } else {
            let (own, builtin) = self.visible_names();
            // May it be a text without its quotes?
            let text = !called && crate::fix::may_be_text(span);
            let same = |names: &[Rc<str>]| names.iter().filter(|n| suggest::other_case(&name, n)).min().cloned();
            // `print(str 5)`: a call without its parentheses.
            let call = if called { None } else { crate::fix::call_of(span) };
            let rythme = suggest::rythme_name(&name).filter(|n| *n != "+" && crate::builtins::removed(n).is_none());
            // (`print(somme)`: not the function `sum`, which nothing calls here;
            // nor `max` for `x > maximum`.)
            let not_meant = !called && (text || suggest::names_a_value(&name)) && suggest::rythme_name(&name).is_some();
            let hint = match (rythme, call) {
                (Some(n), Some(value)) if not_meant => {
                    Some(t!("in Rythme, write `{new}`", "en Rythme, écrivez `{new}`", new = format!("{n}({value})")))
                }
                _ => suggest::alias_hint(&name).filter(|_| !not_meant),
            };
            // (`Map()` in JavaScript: not the function `map`.)
            let hint = hint.or_else(|| (&*name == "Map" && crate::fix::followed_by(span, "()")).then(|| suggest::alias_hint("hashmap"))?);
            let kind = |n: &&Rc<str>| Sym::new(n).is_ctor() == s.is_ctor() && (!called || self.may_be_function(Sym::new(n)));
            // (Nor `char` for `print(chat)`, `max` for `3 * tax` or `Some` for
            // `print(Rome)`; a longer name is not close to a function by chance.)
            let given = name.chars().count() >= 5 && crate::fix::any_value_fits(span);
            let function = |n: &str| crate::builtins::lookup(n).is_some() || matches!(n, "Some" | "Ok" | "Err");
            let meant = |n: &&Rc<str>| kind(n) && (called || given || !function(n));
            // (`print(MAX)`: not the function `max` either.)
            if let Some(best) = same(&own).or_else(|| same(&builtin).filter(|n| hint.is_none() && (called || !function(n)))) {
                d = crate::fix::guess(d.help(other_case(&best)), span, &name, &best);
            } else if let Some(h) = hint {
                d = d.help(h);
                if text && not_meant {
                    d = d.help(quotes_help(&name));
                }
            } else if let Some(best) =
                suggest::closest_name(&name, own.iter().filter(kind).map(|n| &**n), builtin.iter().filter(meant).map(|n| &**n))
            {
                d = crate::fix::guess(d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?")), span, &name, &best);
                if text && (best == "None" || function(&best)) {
                    d = d.help(quotes_help(&name));
                }
            } else if s.is_ctor() && text {
                d = crate::fix::guess(d.help(quotes_help(&name)), span, &name, &format!("\"{name}\""));
            } else if s.is_ctor() && crate::fix::followed_by(span, ".") {
                // `System.out.println(x)`: the last name says what it does.
                let last = crate::fix::last_after_dots(span).unwrap_or_default();
                d.helps.extend(match (crate::builtins::lookup(&last), suggest::rythme_name(&last)) {
                    (Some(b), _) => {
                        Some(t!("in Rythme, this is called `{rythme}`", "en Rythme, cela s'appelle `{rythme}`", rythme = b.name))
                    }
                    (None, Some(_)) => suggest::alias_hint(&last),
                    _ => None,
                });
            } else if s.is_ctor() {
                d = d.help(t!(
                    "to create your own kind of value, define a type: `type Name = {name}(field) | Other`",
                    "pour créer votre propre sorte de valeur, définissez un type : `type Nom = {name}(champ) | Autre`"
                ));
            } else {
                if text {
                    d = crate::fix::guess(d.help(quotes_help(&name)), span, &name, &format!("\"{name}\""));
                }
                d = d.help(t!(
                    "define it before using it: `{name} = ...` or `fn {name}(...) = ...`",
                    "définissez-le avant de l'utiliser : `{name} = ...` ou `fn {name}(...) = ...`"
                ));
            }
        }
        self.diags.push(d);
    }

    // ----- functions and statements -----------------------------------

    /// Checks a function and gives its type. `params`: the types of the
    /// values it receives, when they are known for sure (a function written
    /// in place for `map`, or called right where it is written).
    fn func(&mut self, def: &FnDef, params: Option<&[Ty]>) -> Ty {
        // Checked again with the arguments of a call: only the definitions that match them speak.
        let quiet = self.take_quiet();
        self.fn_depth += 1;
        self.enter();
        if let Some(f) = self.running.last_mut() {
            f.name = def.name;
        }
        self.need_enter(def.arity);
        let mut ret = Ty::Never;
        let mut catch_all: Option<Span> = None;
        let mut reported_unreachable = false;
        let name = def.name.map(|n| n.to_string()).unwrap_or_default();
        // The types of the parameters, when the caller knows them; they reach
        // `check_with_types` (and the editor's hints) through `declare_local`.
        // Without them, the types written for the parameters, if any.
        let ptys: Vec<Ty> = (0..def.arity)
            .map(|i| match params.and_then(|p| p.get(i)) {
                Some(t) if t.is_known() => t.clone(),
                _ => self.written_param(def, i).unwrap_or(Ty::Any),
            })
            .collect();
        let param_ty = |i: usize| ptys.get(i).cloned().unwrap_or(Ty::Any);
        let speaks = !quiet && self.needs.specializing == 0;
        for (ci, clause) in def.clauses.iter().enumerate() {
            if let (Some(prev), false) = (catch_all, reported_unreachable) {
                reported_unreachable = true;
                self.diags.push(
                    Diagnostic::warning(
                        "W004",
                        t!("this definition of `{name}` can never be used", "cette définition de `{name}` ne peut jamais être utilisée"),
                    )
                    .at(clause.span)
                    .secondary(
                        prev,
                        t!("this definition already accepts every argument", "cette définition accepte déjà tous les arguments"),
                    )
                    .help(t!(
                        "definitions are tried in order: put the most general one last",
                        "les définitions sont essayées dans l'ordre : mettez la plus générale en dernier"
                    )),
                );
            } else if catch_all.is_none() {
                // An earlier definition already accepts all these arguments.
                let earlier = def.clauses[..ci]
                    .iter()
                    .find(|c| c.guard.is_none() && c.params.iter().zip(&clause.params).all(|(q, p)| self.covers(q, p)));
                // Ranges, for a function of one parameter.
                let ranges = || -> Option<Diagnostic> {
                    let [p] = clause.params.as_slice() else { return None };
                    let before: Vec<&Pattern> = def.clauses[..ci]
                        .iter()
                        .filter(|c| c.guard.is_none())
                        .filter_map(|c| match c.params.as_slice() {
                            [q] => Some(q),
                            _ => None,
                        })
                        .collect();
                    range_warning(&before, p, Some(&name))
                };
                if let Some(prev) = earlier {
                    self.diags.push(
                        Diagnostic::warning(
                            "W004",
                            t!(
                                "this definition of `{name}` can never be used",
                                "cette définition de `{name}` ne peut jamais être utilisée"
                            ),
                        )
                        .at(clause.span)
                        .secondary(
                            prev.span,
                            t!("this definition already accepts these arguments", "cette définition accepte déjà ces arguments"),
                        )
                        .help(t!(
                            "definitions are tried in order: remove this one, or change its patterns",
                            "les définitions sont essayées dans l'ordre : supprimez celle-ci, ou changez ses motifs"
                        )),
                    );
                } else if let Some(d) = ranges() {
                    self.diags.push(d);
                }
            }
            if clause.guard.is_none()
                && clause.params.iter().enumerate().all(|(i, p)| self.catches_all(p, &param_ty(i)))
                && catch_all.is_none()
            {
                catch_all = Some(clause.span);
            }
            // The names of the definition before this one are not here.
            let depth = self.running.len();
            self.gone.retain(|(.., d)| *d < depth);
            self.scopes.push(Vec::new());
            self.need_clause(&clause.params);
            let reported = self.diags.len();
            let mut b = Vec::new();
            let mut tys = Vec::new();
            let mut matches = true;
            for (i, p) in clause.params.iter().enumerate() {
                let t = param_ty(i);
                if let (Some(given), true) = (params.and_then(|g| g.get(i)), speaks) {
                    self.written_received(p, given);
                }
                self.pattern(p);
                p.bindings(&mut b);
                self.binding_types(p, &t, &mut tys);
                if !self.can_match(p, &t, true) {
                    matches = false;
                    if quiet {
                        continue;
                    }
                    self.diags.push(
                        Diagnostic::error(
                            "E006",
                            t!(
                                "this function receives {}, which never matches this pattern",
                                "cette fonction reçoit {}, qui ne correspond jamais à ce motif",
                                what(None, &t)
                            ),
                        )
                        .at(p.span)
                        .label(t!("never matches", "ne correspond jamais"))
                        .help(pattern_help()),
                    );
                }
            }
            let ok = self.check_duplicates(&b, None);
            // Each default value (of a parameter that is a name) sees the
            // parameters before its own.
            let first = b.len() - clause.defaults.len();
            for (i, (((s, sp), ok), mut t)) in b.into_iter().zip(ok).zip(tys).enumerate() {
                if i >= first {
                    let at = clause.params.len() - clause.defaults.len() + i - first;
                    let value = self.default_value(&clause.params[at], &clause.defaults[i - first]);
                    // Checked with the arguments of a call that does not give it.
                    if params.is_some_and(|p| p.len() <= at) && !t.is_known() {
                        t = value;
                    }
                }
                if ok {
                    self.declare_local(s, sp, false, t);
                }
            }
            for (i, p) in clause.params.iter().enumerate() {
                if let PatKind::Bind(s) = p.kind {
                    self.mark_param(s, p.span, i);
                }
            }
            if let Some(g) = &clause.guard {
                let start = self.need_guard_start();
                let t = self.expr(g);
                self.condition(g, &t);
                self.require(g, BOOL);
                self.need_guard_end(start, &clause.params);
            }
            let result = clause.ret.as_ref().map(|t| self.written(t, &annot::Vars::new(), None));
            let around = std::mem::replace(&mut self.written_result, result);
            let body = match &clause.body.kind {
                ExprKind::Block(stmts) => self.stmts(stmts),
                _ => self.expr(&clause.body),
            };
            self.written_result = around;
            if matches {
                if speaks {
                    self.written_body(def, &clause.body, &body);
                }
                ret = ret.join(&body);
            } else if quiet {
                self.diags.truncate(reported);
            }
            self.need_clause_end();
            self.pop_scope();
        }
        if def.arity == 1 && def.name.is_some() && !self.repl {
            let pats: Vec<&Pattern> = def.clauses.iter().filter(|c| c.guard.is_none()).map(|c| &c.params[0]).collect();
            let missing = self.missing(&pats);
            if !missing.is_empty() {
                let list: Vec<String> = missing.iter().map(|m| format!("`{m}`")).collect();
                self.diags.push(
                    Diagnostic::warning(
                        "W002",
                        t!("`{name}` does not handle every possible argument", "`{name}` ne traite pas tous les arguments possibles"),
                    )
                    .at(def.span)
                    .note(t!("not handled: {}", "non traité : {}", list.join(", ")))
                    .help(t!(
                        "add a definition for it, like `fn {name}({}) = ...`",
                        "ajoutez une définition pour ce cas, comme `fn {name}({}) = ...`",
                        missing[0]
                    )),
                );
            }
        }
        let Running { early, tries, returns, fails, loops, .. } = self.running.pop().expect("the function");
        self.loops = loops;
        self.note_ends(def, &ret, &tries, &returns, fails);
        self.forget_gone();
        if speaks {
            self.written_early(def, &tries);
            for (at, t) in &returns {
                self.written_return(def, *at, t);
            }
        }
        self.fn_depth -= 1;
        self.need_leave(def);
        let ret = self.with_written_result(def, ret.join(&early));
        // A call of an `async fn` gives a task, whose result is the body's.
        let ret = if def.is_async { Ty::task(ret) } else { ret };
        Ty::func(Some(def.arities()), ret, Some(def.signature().into()))
    }

    /// The default value of a parameter, computed only by the calls that do
    /// not give it.
    fn default_value(&mut self, p: &Pattern, value: &Expr) -> Ty {
        let before = self.ways();
        let t = self.expr(value);
        self.join_ways(before);
        self.written_value(p, value, &t)
    }

    /// Checks the statements of a block and gives the type of its value.
    fn stmts(&mut self, stmts: &[Stmt]) -> Ty {
        let defs = stmts
            .iter()
            .filter_map(|s| match s {
                Stmt::Fn(def) => def.name.map(|name| (name, def.span, true)),
                Stmt::Let(p, _) => match p.kind {
                    PatKind::Bind(name) => Some((name, p.span, false)),
                    _ => None,
                },
                Stmt::Expr(_) => None,
            })
            .collect();
        self.block_defs.push(defs);
        let t = self.block_stmts(stmts);
        self.block_defs.pop();
        t
    }

    fn block_stmts(&mut self, stmts: &[Stmt]) -> Ty {
        let n = stmts.len();
        let mut last = Ty::Unit;
        let mut stops = false;
        for (i, s) in stmts.iter().enumerate() {
            if let Some(next) = stmts.get(i + 1) {
                self.outside_else(s, indent::start_of(next));
            }
            match s {
                Stmt::Let(p, e) => {
                    last = Ty::Unit;
                    // A new value for a name that has one; a name that gets one later.
                    let again = self.assigned.sites.contains(&p.span);
                    let new = !again && !self.assigned.locals.contains(&p.span);
                    let mut names = Vec::new();
                    p.bindings(&mut names);
                    self.block_names.extend(names.into_iter().map(|(_, at)| at));
                    if matches!(p.kind, PatKind::Bind(_)) {
                        self.plain_names.insert(p.span);
                    }
                    if let (PatKind::Bind(name), ExprKind::Lambda(def), false) = (&p.kind, &e.kind, again) {
                        // `name = fn(...)` sees its own name, so that it can be recursive.
                        let info = GlobalInfo { sig: def.signature().replacen("fn(", &format!("{name}("), 1).into(), ..func_info(def) };
                        let first = Ty::func(Some(def.arities()), Ty::Any, Some(Rc::from(&*info.sig)));
                        self.declare_local_fn(*name, p.span, true, Some(info), first, Some(def.clone()));
                        self.forget_local(def);
                        let t = self.func(def, None);
                        let t = self.written_value(p, e, &t);
                        // (Nothing is known of a name that changes.)
                        if new {
                            self.note_local_signature(def, &t);
                            self.set_local_type(*name, p.span, t);
                        }
                    } else {
                        let t = self.given(p, e);
                        stops |= t == Ty::Never;
                        let t = self.written_value(p, e, &t);
                        if self.capital_name(p, e) {
                            continue;
                        }
                        self.let_pattern(p, e, &t);
                        // A value that does not match the pattern stops the program.
                        let k = self.pattern_kinds(p);
                        self.require(e, k);
                        self.bind_pattern(p, true, &t);
                        if new {
                            self.alias(p, e);
                        }
                    }
                }
                Stmt::Expr(e) => {
                    let t = self.expr(e);
                    stops |= t == Ty::Never;
                    // Only the last line of a block gives its value.
                    if i + 1 < n {
                        self.lost_value(e);
                    }
                    last = t;
                }
                Stmt::Fn(def) => {
                    last = Ty::Unit;
                    // Functions written one after the other see each other.
                    if i == 0 || !matches!(stmts[i - 1], Stmt::Fn(_)) {
                        for d in stmts[i..].iter().map_while(|s| if let Stmt::Fn(d) = s { Some(d) } else { None }) {
                            if let Some(name) = d.name {
                                let first = Ty::func(Some(d.arities()), Ty::Any, Some(d.signature().into()));
                                self.declare_local_fn(name, d.span, true, Some(func_info(d)), first, Some(d.clone()));
                            }
                            self.forget_local(d);
                        }
                    }
                    let t = self.func(def, None);
                    self.note_local_signature(def, &t);
                    if let Some(name) = def.name {
                        self.set_local_type(name, def.span, t);
                    }
                }
            }
        }
        if stops {
            Ty::Never
        } else {
            last
        }
    }

    /// `pattern = value`: the value must fit the pattern.
    fn let_pattern(&mut self, p: &Pattern, e: &Expr, t: &Ty) {
        if !self.catches_all(p, t) {
            self.may_fail = true;
        }
        if !t.is_known() || self.can_match(p, t, true) {
            return;
        }
        let msg = match literal(e) {
            Some(v) => {
                t!("the value {} does not match this pattern", "la valeur {} ne correspond pas à ce motif", v.describe())
            }
            None => t!("a value of type {} never matches this pattern", "une valeur de type {} ne correspond jamais à ce motif", t.name()),
        };
        let help = crate::mistakes::parts_in_pattern(p.span).unwrap_or_else(pattern_help);
        self.diags.push(Diagnostic::error("E006", msg).at(p.span).label(t!("never matches", "ne correspond jamais")).help(help));
    }

    // ----- expressions -------------------------------------------------

    /// Checks an expression and gives its type.
    fn expr(&mut self, e: &Expr) -> Ty {
        match &e.kind {
            ExprKind::Unit => Ty::Unit,
            ExprKind::Bool(_) => Ty::Bool,
            ExprKind::Int(_) | ExprKind::Big(_) => Ty::Int,
            ExprKind::Float(_) => Ty::Float,
            ExprKind::Text(_) => Ty::Text,
            ExprKind::Symbol(_) => Ty::Symbol,
            ExprKind::Template(parts) => {
                let mut stops = false;
                for p in parts {
                    if let TemplatePart::Expr(x) = p {
                        let t = self.expr(x);
                        stops |= t == Ty::Never;
                        self.shown_function(x, &t);
                    }
                }
                if stops {
                    Ty::Never
                } else {
                    Ty::Text
                }
            }
            ExprKind::Var(s) => {
                if &*s.name() == "_" {
                    self.diags.push(
                        Diagnostic::error("E001", t!("`_` can only be used in patterns", "`_` ne peut être utilisé que dans les motifs"))
                            .at(e.span)
                            .help(t!(
                                "`_` means \"anything, ignored\"; give the value a real name to use it",
                                "`_` signifie « n'importe quoi, ignoré » ; donnez un vrai nom à la valeur pour l'utiliser"
                            )),
                    );
                    return Ty::Never;
                }
                let (res, ty) = self.resolve(*s, e.span);
                if let Some(at) = e.value_elsewhere {
                    self.value_elsewhere(*s, e.span, &res, at);
                }
                ty
            }
            ExprKind::Ctor(s) => self.resolve(*s, e.span).1,
            ExprKind::List(items) => self.list(items),
            ExprKind::Record(items) => self.record(items),
            ExprKind::Lambda(def) => self.func(def, None),
            ExprKind::Call(callee, args) => self.call(callee, args, e.span),
            ExprKind::Method(recv, name, args, name_span) => self.method_call(e, recv, *name, args, *name_span),
            ExprKind::Field(obj, name, name_span) => {
                let t = self.expr(obj);
                self.need_field(obj, name);
                // Only a field the record surely has can be read without error.
                if !matches!(&t, Ty::Record(r) if r.get(name).is_some()) {
                    self.may_fail = true;
                }
                // `xs.sum`: without such a field, the function `sum`.
                let has = self.has_field(&t, name);
                if has != Some(true) && t != Ty::Never {
                    let sym = Sym::new(name);
                    if let Some((res, fty)) = self.lookup_method(sym).filter(|(_, fty)| !fty.never(FUNC)) {
                        if has == Some(false) {
                            return self.call_target(Some(sym), &res, fty, Some((obj, t)), &[], e.span);
                        }
                        self.lost_on_kept(obj, sym, &[], e.span);
                        return Ty::Any;
                    }
                }
                self.field(Some(obj), &t, name, *name_span)
            }
            ExprKind::Break | ExprKind::Continue => {
                if self.loops == 0 {
                    self.stray_jump(Sym::new(if matches!(e.kind, ExprKind::Break) { "break" } else { "continue" }), e.span);
                }
                Ty::Never
            }
            ExprKind::Change(c) => self.change(c),
            ExprKind::Promise(p) => self.promise(p),
            ExprKind::Index(a, b) => self.spaced_operation(a.span, b.span, spaces::Join::Bracket, |c| {
                let ta = c.expr(a);
                let tb = c.expr(b);
                c.may_fail = true;
                c.need_index(Some(a), &ta, b, &tb);
                c.index(e, a, &ta, b, &tb)
            }),
            ExprKind::Binary(BinOp::Sub, a, b, op_span) => {
                self.spaced_operation(a.span, b.span, spaces::Join::Minus, |c| c.binary(BinOp::Sub, a, b, *op_span))
            }
            ExprKind::Binary(op, a, b, op_span) => self.binary(*op, a, b, *op_span),
            ExprKind::Range(a, b) => {
                let ta = self.expr(a);
                let tb = self.expr(b);
                self.may_fail = true;
                if ta != Ty::Never && tb != Ty::Never {
                    self.require(a, INT);
                    self.require(b, INT);
                }
                self.range(e, a, &ta, b, &tb)
            }
            ExprKind::Unary(op, x) => {
                let t = self.expr(x);
                self.unary(e, *op, x, &t)
            }
            ExprKind::If(c, a, b) => {
                let tc = self.expr(c);
                let ok = self.condition(c, &tc);
                self.require(c, BOOL);
                if no_else(b) {
                    self.value_without_else(a, e.span);
                }
                // One of the two branches runs.
                let before = self.ways();
                let ta = self.expr(a);
                let after = self.set_ways(before);
                let tb = self.expr(b);
                self.join_ways(after);
                if tc == Ty::Never || !ok {
                    Ty::Never
                } else {
                    ta.join(&tb)
                }
            }
            ExprKind::Match(subject, arms) => {
                self.may_fail = true;
                self.match_expr(e, subject, arms)
            }
            ExprKind::For(list, body) => self.for_loop(list, body),
            ExprKind::While(c, body) => {
                let tc = self.expr(c);
                let ok = self.condition(c, &tc);
                self.require(c, BOOL);
                self.may_fail = true;
                // The body may not run at all.
                let before = self.ways();
                self.scopes.push(Vec::new());
                self.loop_body(body, None);
                self.pop_scope();
                let after = self.set_ways(before);
                self.join_ways(after);
                if tc == Ty::Never || !ok {
                    Ty::Never
                } else {
                    Ty::Unit
                }
            }
            ExprKind::Return(x) => {
                let t = self.expr(x);
                if self.fn_depth == 0 {
                    self.diags.push(
                        Diagnostic::error(
                            "E016",
                            t!("`return` can only be used inside a function", "`return` ne peut être utilisé que dans une fonction"),
                        )
                        .at(e.span)
                        .help(t!(
                            "outside of a function, the code runs to its last line: put what follows in an `if`",
                            "en dehors d'une fonction, le code s'exécute jusqu'à sa dernière ligne : mettez la suite dans un `if`"
                        )),
                    );
                } else {
                    self.leaves_early();
                    if let Some(f) = self.running.last_mut() {
                        if lost::may_be_err(&t) {
                            f.fails.get_or_insert(e.span);
                        }
                        f.early = f.early.join(&t);
                        f.returns.push((if matches!(x.kind, ExprKind::Unit) { e.span } else { x.span }, t));
                    }
                }
                Ty::Never
            }
            ExprKind::Block(stmts) => {
                self.scopes.push(Vec::new());
                let t = self.stmts(stmts);
                self.pop_scope();
                t
            }
            ExprKind::Try(x) => {
                let t = self.expr(x);
                self.may_fail = true;
                if t != Ty::Never {
                    self.require(x, OPTION | RESULT);
                    self.leaves_early();
                }
                // In `x??`, the inner `?` is already reported.
                if self.fn_depth == 0 && !matches!(x.kind, ExprKind::Try(_)) {
                    let mut d = Diagnostic::error(
                        "E016",
                        t!("`?` can only be used inside a function", "`?` ne peut être utilisé que dans une fonction"),
                    )
                    .at(e.span);
                    let path = lost::path_help(e, x, &t);
                    let is_path = path.is_some();
                    if let Some(path) = path {
                        d = d.help(path);
                    } else {
                        d = d.help(t!(
                            "outside of a function, handle the value with `match` or `unwrap_or`",
                            "en dehors d'une fonction, traitez la valeur avec `match` ou `unwrap_or`"
                        ));
                    }
                    self.diags.push(d);
                    // One error is enough: not also that the value is not an Option.
                    if is_path {
                        return Ty::Never;
                    }
                }
                self.question(e, x, &t)
            }
        }
    }

    /// `show [1 2]` or `show -1` at the start of a statement or a result,
    /// read as an index or a subtraction because the code gives `show` a value
    /// at `at` (see `parser::command_at`), while `show` is a function here
    /// (or an unknown name), not a value. Parentheses say what is meant. (A
    /// value that holds a function, `double = fn(v) = ...`, is a value here:
    /// its error says how to call it.)
    fn value_elsewhere(&mut self, s: Sym, span: Span, res: &Res, at: Span) {
        let value_here = match res {
            Res::Local(_, def) => def.is_none(),
            Res::Global(g) => g.kind == GKind::Value,
            Res::Unknown => false,
        };
        if value_here {
            return;
        }
        let index = crate::source::get(span.file)
            .and_then(|f| f.text.get(span.end as usize..).and_then(|rest| rest.trim_start().chars().next()))
            .is_some_and(|c| c == '[');
        let d = if index {
            Diagnostic::warning(
                "W011",
                t!("`{s} [...]` is read as an index, not as a call", "`{s} [...]` est lu comme un indice, pas comme un appel"),
            )
            .help(t!(
                "to call `{s}`, put its argument in parentheses: `{s}([...])`; for an index, write `{s}[...]` without a space",
                "pour appeler `{s}`, mettez son argument entre parenthèses : `{s}([...])` ; pour un indice, écrivez `{s}[...]` sans espace"
            ))
        } else {
            Diagnostic::warning(
                "W011",
                t!("`{s} -...` is read as a subtraction, not as a call", "`{s} -...` est lu comme une soustraction, pas comme un appel"),
            )
            .help(t!(
                "to call `{s}`, put its argument in parentheses: `{s}(-x)`; for a subtraction, write `{s} - x`",
                "pour appeler `{s}`, mettez son argument entre parenthèses : `{s}(-x)` ; pour une soustraction, écrivez `{s} - x`"
            ))
        };
        let label = match res {
            Res::Unknown => t!("`{s}` is not a value here", "`{s}` n'est pas une valeur ici"),
            _ => t!("`{s}` is a function here", "`{s}` est une fonction ici"),
        };
        self.diags.push(
            d.at(span)
                .label(label)
                .secondary(at, t!("because `{s}` is given a value here", "parce que `{s}` reçoit une valeur ici"))
                .note(t!(
                    "a call without parentheses, like `{s} [1 2]` or `{s} -1`, is read so only when the file never gives `{s}` a value",
                    "un appel sans parenthèses, comme `{s} [1 2]` ou `{s} -1`, n'est lu ainsi que si le fichier ne donne jamais de valeur à `{s}`"
                )),
        );
    }

    /// `x?`: the value inside `Some(...)` or `Ok(...)`; `None` or `Err(...)`
    /// is returned by the function.
    fn question(&mut self, e: &Expr, x: &Expr, t: &Ty) -> Ty {
        match t {
            Ty::Never => Ty::Never,
            Ty::Any => {
                self.return_early(Ty::Any);
                Ty::Any
            }
            Ty::Data(d) if matches!(d.kind(), OPTION | RESULT) => {
                if let Some(f) = self.running.last_mut().filter(|_| lost::may_be_err(t)) {
                    f.fails.get_or_insert(e.span);
                }
                self.return_early(d.failure());
                d.payload()
            }
            _ => {
                self.diags.push(
                    Diagnostic::error(
                        "E016",
                        t!(
                            "`?` needs an Option or a Result, but got {}",
                            "`?` a besoin d'une Option ou d'un Result, mais a reçu {}",
                            what(Some(x), t)
                        ),
                    )
                    .at(e.span)
                    .help(lost::path_help(e, x, t).unwrap_or_else(|| {
                        t!(
                            "`?` takes the value out of `Some(x)` / `Ok(x)`, and returns `None` / `Err(e)` from the current function",
                            "`?` sort la valeur de `Some(x)` / `Ok(x)`, et renvoie `None` / `Err(e)` depuis la fonction en cours"
                        )
                    })),
                );
                Ty::Never
            }
        }
    }

    /// A `?` may give `t` back from the running function.
    fn return_early(&mut self, t: Ty) {
        if let Some(f) = self.running.last_mut() {
            f.early = f.early.join(&t);
            f.tries = f.tries.join(&t);
        }
    }

    fn enter(&mut self) {
        let scope = self.scopes.len();
        let loops = std::mem::take(&mut self.loops);
        self.running.push(Running {
            early: Ty::Never,
            tries: Ty::Never,
            returns: Vec::new(),
            scope,
            name: None,
            test: false,
            fails: None,
            loops,
        });
    }

    /// Does `name = value` change this name here, or make one of its own?
    fn can_change(&self, s: Sym) -> bool {
        match self.running.last() {
            Some(f) => self.scopes[f.scope..].iter().flatten().any(|l| l.sym == s),
            None => self.repl || self.scopes.iter().flatten().any(|l| l.sym == s) || self.defined.contains(&s),
        }
    }

    fn list(&mut self, items: &[ListItem]) -> Ty {
        let values: Vec<&Expr> = items
            .iter()
            .map(|it| match it {
                ListItem::One(x) | ListItem::Spread(x) => x,
            })
            .collect();
        self.sequence_spaces(&values);
        let mut elem = Ty::Never;
        let mut stops = false;
        for it in items {
            match it {
                ListItem::One(x) => {
                    let t = self.expr(x);
                    stops |= t == Ty::Never;
                    elem = elem.join(&t);
                }
                ListItem::Spread(x) => {
                    let t = self.expr(x);
                    stops |= t == Ty::Never;
                    self.require(x, LIST);
                    if !matches!(t, Ty::List(_)) {
                        self.may_fail = true;
                    }
                    if t.never(LIST) {
                        self.spread_error(x, &t, true, None);
                        stops = true;
                    }
                    elem = elem.join(&t.elem());
                }
            }
        }
        if stops {
            Ty::Never
        } else {
            Ty::list(elem)
        }
    }

    fn record(&mut self, items: &[RecordItem]) -> Ty {
        let mut seen: HashMap<Rc<str>, Span> = HashMap::new();
        let mut fields: Vec<(Rc<str>, Ty)> = Vec::new();
        let mut exact = true;
        let mut stops = false;
        let set = |fields: &mut Vec<(Rc<str>, Ty)>, k: &Rc<str>, t: Ty| match fields.iter_mut().find(|(f, _)| f == k) {
            Some(f) => f.1 = t,
            None => fields.push((k.clone(), t)),
        };
        for it in items {
            match it {
                RecordItem::Field(k, ks, x) => {
                    if let Some(prev) = seen.get(k) {
                        self.diags.push(
                            Diagnostic::error("E011", t!("the field `{k}` appears twice", "le champ `{k}` apparaît deux fois"))
                                .at(*ks)
                                .secondary(*prev, t!("first here", "une première fois ici")),
                        );
                    }
                    seen.insert(k.clone(), *ks);
                    let t = self.expr(x);
                    stops |= t == Ty::Never;
                    set(&mut fields, k, t);
                }
                RecordItem::Spread(x) => {
                    let t = self.expr(x);
                    self.require(x, RECORD);
                    match &t {
                        Ty::Never => stops = true,
                        Ty::Record(r) => {
                            if !r.exact {
                                // It may have other fields, replacing the ones above.
                                exact = false;
                                fields.iter_mut().for_each(|f| f.1 = Ty::Any);
                            }
                            for (k, ft) in &r.fields {
                                set(&mut fields, k, ft.clone());
                            }
                        }
                        t if t.never(RECORD) => {
                            let new: Vec<(String, &Expr)> = items
                                .iter()
                                .filter_map(|it| if let RecordItem::Field(k, _, x) = it { Some((k.to_string(), x)) } else { None })
                                .collect();
                            let help = self.build_again(t, x, &new);
                            self.spread_error(x, t, false, help);
                            stops = true;
                        }
                        _ => {
                            exact = false;
                            self.may_fail = true;
                            fields.iter_mut().for_each(|f| f.1 = Ty::Any);
                        }
                    }
                }
            }
        }
        if stops {
            Ty::Never
        } else {
            Ty::record(fields, exact)
        }
    }

    fn spread_error(&mut self, x: &Expr, t: &Ty, list: bool, help: Option<String>) {
        let expected = if list { t!("a list", "une liste") } else { t!("a record", "un enregistrement") };
        let mut d = Diagnostic::error(
            "E005",
            t!("`..` expects {expected} here, but got {}", "`..` attend {expected} ici, mais a reçu {}", what(Some(x), t)),
        )
        .at(x.span);
        d.helps.extend(help);
        if let Some(held) = Held::of_type(t, Some(x)) {
            d = d.help(held.help(if list { LIST } else { 0 }));
        }
        self.diags.push(d);
    }

    /// `{..i qty: 2}` or `put(i "qty" 2)` where `i` is a value of a type of
    /// the program (see `kinds::build_again`).
    fn build_again(&self, t: &Ty, old: &Expr, new: &[(String, &Expr)]) -> Option<String> {
        let Ty::Data(d) = t else { return None };
        if t.kinds() != DATA {
            return None;
        }
        let ctors: Vec<Sym> = match &d.ctors {
            Some(cs) => cs.iter().map(|(c, _)| *c).collect(),
            None => self.types.get(&d.name)?.clone(),
        };
        let new: Vec<(String, String)> = new.iter().map(|(k, x)| Some((k.clone(), kinds::written(x.span)?))).collect::<Option<_>>()?;
        let old = kinds::simple(old);
        // The first constructor that has these fields.
        ctors.iter().find_map(|c| {
            let fields: Vec<String> = self.ctors.get(c)?.fields.iter().map(|f| f.to_string()).collect();
            kinds::build_again(&d.name.shown().to_string(), &c.shown().to_string(), &fields, old.as_deref(), &new)
        })
    }

    fn call(&mut self, callee: &Expr, args: &[Expr], span: Span) -> Ty {
        self.spaced_value(callee.span, span, spaces::Join::Paren);
        self.sequence_spaces(&args.iter().collect::<Vec<_>>());
        match &callee.kind {
            ExprKind::Var(s) | ExprKind::Ctor(s) if &*s.name() != "_" => {
                self.called = true;
                let (res, ty) = self.resolve(*s, callee.span);
                self.needs.callee = self.tracked(callee);
                self.call_target(Some(*s), &res, ty, None, args, span)
            }
            ExprKind::Int(_)
            | ExprKind::Big(_)
            | ExprKind::Float(_)
            | ExprKind::Text(_)
            | ExprKind::Template(_)
            | ExprKind::Bool(_)
            | ExprKind::List(_)
            | ExprKind::Record(_) => {
                let d = Diagnostic::error("E009", t!("this value is not a function", "cette valeur n'est pas une fonction"))
                    .at(callee.span)
                    .label(t!("cannot be called", "ne peut pas être appelé"));
                let d = match &callee.kind {
                    ExprKind::Int(_) | ExprKind::Big(_) | ExprKind::Float(_) => d.help(t!(
                        "to multiply, write `*` explicitly: `2 * (x + 1)`",
                        "pour multiplier, écrivez `*` explicitement : `2 * (x + 1)`"
                    )),
                    ExprKind::Text(_) | ExprKind::Template(_) | ExprKind::List(_) => d.help(t!(
                        "to take one element, use brackets: `x[0]`; between two values, a `,` may be missing",
                        "pour prendre un élément, utilisez des crochets : `x[0]` ; entre deux valeurs, il manque peut-être une `,`"
                    )),
                    ExprKind::Record(_) => {
                        d.help(t!("to read a field, use a dot: `person.name`", "pour lire un champ, utilisez un point : `personne.nom`"))
                    }
                    _ => d,
                };
                self.diags.push(d);
                for a in args {
                    self.expr(a);
                }
                Ty::Never
            }
            // A function called right where it is written (`x |> fn(v) = ...`)
            // receives exactly these arguments.
            ExprKind::Lambda(def) => {
                let tys: Vec<Ty> = args.iter().map(|a| self.expr(a)).collect();
                if !def.takes(args.len()) {
                    self.func(def, None);
                    let (min, max) = def.arities();
                    self.diags.push(*arity_error("fn", &def.signature(), min, max, args.len(), span, Some(def.span)));
                    return Ty::Never;
                }
                let t = self.func(def, Some(&tys));
                if tys.contains(&Ty::Never) {
                    return Ty::Never;
                }
                let (needs, exits) = self.needs.last.clone();
                for (a, k) in args.iter().zip(needs) {
                    self.require(a, k);
                }
                if exits {
                    self.may_stop();
                }
                t.ret()
            }
            _ => {
                let ty = self.expr(callee);
                self.may_fail = true;
                self.call_target(None, &Res::Unknown, ty, None, args, span)
            }
        }
    }

    /// A call, once the function is known: `f(args)`, or `x.f(args)` with the
    /// receiver `x` given first.
    fn call_target(&mut self, name: Option<Sym>, res: &Res, fty: Ty, first: Option<(&Expr, Ty)>, args: &[Expr], span: Span) -> Ty {
        let callee = self.needs.callee.take();
        let builtin = match res {
            Res::Global(g) if g.kind == GKind::Builtin => builtin_name(g),
            _ => None,
        };
        let exprs: Vec<&Expr> = first.as_ref().map(|(e, _)| *e).into_iter().chain(args.iter()).collect();
        let pre: Vec<Ty> = first.map(|(_, t)| t).into_iter().collect();
        let tys = self.args(builtin, &exprs, pre);
        let n = tys.len();
        // `map(xs async fn(x) = x)`: an unknown name, said there, not an argument too many.
        if exprs.iter().any(|e| matches!(e.kind, ExprKind::Var(s) if &*s.name() == "async")) && tys.contains(&Ty::Never) {
            return Ty::Never;
        }
        let arity_ok = match (name, res) {
            (Some(name), Res::Global(g) | Res::Local(Some(g), _)) if g.kind != GKind::Value => self.check_arity(name, g, n, span),
            _ => self.check_value_arity(name, &fty, n, span),
        };
        if !arity_ok {
            self.arguments_help(&exprs, span);
            let kinds: Vec<types::Kinds> = tys.iter().map(Ty::kinds).collect();
            if let (Some(help), Some(d)) = (builtin.and_then(|b| kinds::too_many(b, &exprs, &kinds)), self.diags.last_mut()) {
                d.helps.insert(0, help);
            }
        }
        if !arity_ok || fty == Ty::Never || tys.contains(&Ty::Never) {
            return Ty::Never;
        }
        let def = match (name, res) {
            (Some(s), Res::Global(g)) if g.kind == GKind::Func && self.own.contains_key(&s) => self.fn_defs.get(&s).cloned(),
            (_, Res::Local(_, def)) => def.clone(),
            _ => None,
        };
        // The types written for the parameters: an argument that does not fit is the error.
        let written = if builtin.is_none() { self.written_of(name, res, def.as_deref()) } else { None };
        let (wrong, vars) = match &written {
            Some(w) if w.params.len() >= n => self.written_args(w, &exprs, &tys),
            _ => (false, HashMap::new()),
        };
        // A pattern that no definition matches is the error, if there is one.
        if !wrong
            && !def.as_ref().is_some_and(|d| d.takes(n) && !self.some_clause_accepts(d, &tys))
            && self.need_call(name, res, builtin, callee, &exprs, &tys, span)
        {
            return Ty::Never;
        }
        if let Some(b) = builtin {
            let t = self.builtin_result(b, &exprs, &tys, span);
            if t != Ty::Never {
                self.callbacks(b, &exprs, &tys);
                self.wrapped_value(b, &exprs);
                if WITHOUT_EFFECT.contains(&b) || self.changes_nothing(b, &exprs) {
                    self.pure_calls.insert(span, (b, tys.first().is_none_or(|a| !a.is_known() || a.kinds() & t.kinds() != 0)));
                }
            }
            if !(WITHOUT_EFFECT.contains(&b) || matches!(b, "print" | "debug" | "help")) {
                self.may_fail = true;
            }
            return t;
        }
        match &fty {
            Ty::Func(f) => {
                if let (Some(c), Res::Global(g)) = (name, res) {
                    if g.kind == GKind::Ctor {
                        return match self.ctors.get(&c) {
                            Some(m) => {
                                // A field whose value is not known has the type written for it.
                                let fields = match self.written_fields(c, n) {
                                    Some(ws) => tys.into_iter().zip(ws).map(|(t, w)| if t.is_known() { t } else { w }).collect(),
                                    None => tys,
                                };
                                Ty::data(m.type_name, Some(vec![(c, fields)]))
                            }
                            None => f.ret.clone(),
                        };
                    }
                }
                if let Some(def) = def {
                    if !wrong && def.takes(n) && !self.some_clause_accepts(&def, &tys) {
                        self.no_clause(&def, &exprs, &tys, span);
                        return Ty::Never;
                    }
                }
                match &written {
                    Some(w) => self.written_result(w, &vars, f.ret.clone()),
                    None => f.ret.clone(),
                }
            }
            Ty::Any => Ty::Any,
            t => {
                let (shown, msg) = match name {
                    Some(s) => (Some(s), t!("`{s}` is not a function", "`{s}` n'est pas une fonction")),
                    None => (None, t!("this value is not a function", "cette valeur n'est pas une fonction")),
                };
                let mut d = Diagnostic::error("E009", msg).at(span).label(t!("cannot be called", "ne peut pas être appelé"));
                if let Some(s) = shown {
                    d = d.note(t!("`{s}` is {}", "`{s}` est {}", what(None, t)));
                }
                self.diags.push(d);
                Ty::Never
            }
        }
    }

    /// Checks the arguments of a call and gives their types. A function
    /// written in place for a built-in function (`map(xs, fn(x) = ...)`)
    /// knows what it receives.
    fn args(&mut self, builtin: Option<&str>, exprs: &[&Expr], mut tys: Vec<Ty>) -> Vec<Ty> {
        let offset = tys.len();
        let mut later = Vec::new();
        for (i, a) in exprs.iter().enumerate().skip(offset) {
            if let (Some(b), ExprKind::Lambda(_)) = (builtin, &a.kind) {
                if types::callback(b, i, &[]).is_some() {
                    later.push(i);
                    tys.push(Ty::Any);
                    continue;
                }
            }
            // `upper = map(words upper)`: this `upper` is a function.
            let callback = builtin.and_then(|b| types::callback(b, i, &[]));
            // (`String` too, in `map(xs String)`.)
            self.called = matches!(a.kind, ExprKind::Var(_) | ExprKind::Ctor(_)) && callback.is_some();
            let from = self.diags.len();
            let t = self.expr(a);
            if let (Some(b), true, true) = (builtin, self.diags.len() > from, callback.is_some_and(|c| c.params.len() == 1)) {
                self.wants_function(b, a, tys.first(), from);
            }
            tys.push(t);
        }
        let Some(b) = builtin else { return tys };
        for i in later {
            let ExprKind::Lambda(def) = &exprs[i].kind else { continue };
            let Some(mut cb) = types::callback(b, i, &tys) else {
                // What the function receives depends on what it is given (`filter`).
                tys[i] = self.func(def, None);
                if b == "each" {
                    self.return_in_each(def, exprs[0]);
                }
                continue;
            };
            if no_character_given(b, exprs) {
                cb.params.iter_mut().for_each(|p| *p = Ty::Never);
            }
            tys[i] = if def.arity != cb.params.len() {
                self.func(def, None)
            } else if matches!(b, "fold" | "scan") {
                self.fold_fn(def, &tys[1], &cb.params[1])
            } else {
                self.func(def, Some(&cb.params))
            };
            if b == "each" {
                self.return_in_each(def, exprs[0]);
            }
        }
        tys
    }

    /// `map(xs x * 2)`: the unknown name (said since `from`) is the parameter
    /// of a function that is not written. `first`: the type of the list.
    fn wants_function(&mut self, builtin: &str, a: &Expr, first: Option<&Ty>, from: usize) {
        let unknown = |d: &Diagnostic| {
            let at = d.span.filter(|at| d.code == "E003" && !crate::fix::followed_by(*at, "("))?;
            let file = crate::source::get(at.file)?;
            file.text.get(at.start as usize..at.end as usize).filter(|n| crate::fix::is_name(n)).map(str::to_string)
        };
        let names: Vec<Option<String>> = self.diags[from..].iter().map(unknown).collect();
        let Some(Some(name)) = names.first().cloned() else { return };
        if names.iter().any(|n| n.as_ref() != Some(&name)) {
            return;
        }
        let guessed =
            !self.diags[from].fixes.is_empty() || crate::fix::last_after_dots(a.span).is_none() && !self.diags[from].secondary.is_empty();
        let body = match &a.kind {
            // `sort_by(people age)`: a field of each one.
            ExprKind::Var(_) => {
                let Some(Ty::Record(r)) = first.map(Ty::elem) else { return };
                if r.get(&name).is_none() {
                    return;
                }
                let x = if name == "x" { "p" } else { "x" };
                self.diags[from].helps = vec![wants_function_help(builtin, x, &format!("{x}.{name}"))];
                self.diags[from].fixes.clear();
                return;
            }
            // Never a function.
            ExprKind::Binary(..) | ExprKind::Unary(..) | ExprKind::Template(_) => kinds::written(a.span),
            // Maybe one, of a name that is badly written.
            ExprKind::Field(..) | ExprKind::Method(..) if !guessed => kinds::written(a.span),
            ExprKind::Call(f, _) if !guessed && matches!(f.kind, ExprKind::Var(s) if self.is_builtin_here(s)) => kinds::written(a.span),
            _ => None,
        };
        let Some(body) = body else { return };
        self.diags.truncate(from + 1);
        let d = &mut self.diags[from];
        d.helps = vec![wants_function_help(builtin, &name, &body)];
        d.fixes.clear();
        d.secondary.clear();
    }

    /// The functions given to a built-in function must take what it gives
    /// them, and return what it needs.
    fn callbacks(&mut self, b: &str, exprs: &[&Expr], tys: &[Ty]) {
        if no_character_given(b, exprs) {
            return;
        }
        for (i, t) in tys.iter().enumerate() {
            let Some(cb) = types::callback(b, i, tys) else { continue };
            let Ty::Func(f) = t else { continue };
            // An empty list, `None` or `Err(...)`: the function is never called.
            if cb.params.contains(&Ty::Never) {
                continue;
            }
            let n = cb.params.len();
            if let Some((min, max)) = f.arity {
                if n < min || n > max {
                    self.diags.push(*crate::builtins::wrong_arity(b, n, min, max, exprs[i].span));
                    continue;
                }
            }
            if let Some(kinds) = cb.returns {
                if f.ret.never(kinds) {
                    // The error of the run time, when the function gives back its value.
                    let returned = what(None, &f.ret);
                    let mut d = *crate::builtins::wrong_return(b, kinds, &returned, exprs[i].span);
                    d.label = t!("returns {returned}", "renvoie {returned}");
                    self.diags.push(d);
                }
            }
        }
    }

    /// `fold(list, start, fn(total, x) = ...)`, and `scan`: the total starts
    /// as `start`, then is what the function gave back. Its type is found by
    /// trying again until it is stable.
    fn fold_fn(&mut self, def: &FnDef, start: &Ty, elem: &Ty) -> Ty {
        // Inside other `fold`s, the function would be checked too many times.
        if self.folds >= 2 {
            return self.func(def, Some(&[Ty::Any, elem.clone()]));
        }
        self.folds += 1;
        let mut total = start.clone();
        let reported = self.diags.len();
        let mut stable = false;
        for _ in 0..4 {
            let f = self.func(def, Some(&[total.clone(), elem.clone()]));
            self.diags.truncate(reported);
            let next = total.join(&f.ret()).limit();
            if next == total {
                stable = true;
                break;
            }
            total = next;
        }
        let t = self.func(def, Some(&[if stable { total } else { Ty::Any }, elem.clone()]));
        self.folds -= 1;
        t
    }

    /// `for x in xs do ... end`, checked as `each(xs fn(x) ... end)`, with
    /// the messages of `for` (the same as when it runs, see `builtins::for_items`).
    /// `for names in list do body end`: the body runs in the function the
    /// loop is in (its `?` and its `return` leave that function), with the
    /// names of the loop for each element.
    fn for_loop(&mut self, list: &Expr, body: &Expr) -> Ty {
        let ExprKind::Lambda(def) = &body.kind else { return Ty::Unit };
        let clause = &def.clauses[0];
        let t = self.expr(list);
        self.empty_range(list, &clause.params);
        self.may_fail = true;
        let tys = [t.clone(), Ty::Any];
        let mut never = t == Ty::Never;
        let sent = t.sent();
        if !never && sent.is_none() {
            if let Some(Outcome::Wrong { index: 0, expected }) = types::builtin_call("each", &tys) {
                let shown = what(Some(list), &t);
                let mut d = crate::builtins::wrong_argument("for", 0, expected, &shown, t.kinds(), list.span);
                if let Some(held) = Held::of_type(&t, Some(list)) {
                    held.argument(&mut d, "for", expected.kinds());
                }
                self.diags.push(*d);
                never = true;
            }
        }
        let wanted = match &t {
            Ty::Dict(..) => Some(2),
            Ty::List(_) | Ty::Set(_) => Some(1),
            _ if sent.is_some() => Some(1),
            _ => None,
        };
        if wanted.is_some_and(|n| n != def.arity) && !never {
            self.diags.push(*crate::builtins::for_names(wanted.unwrap_or(1), def.arity, clause.span));
            never = true;
        }
        // The names of the loop are the elements (the key and the value of a dict).
        let elems = match types::callback("each", 1, &tys) {
            _ if sent.is_some() => sent.into_iter().chain([Ty::Any]).take(def.arity).collect(),
            Some(cb) if cb.params.len() == def.arity && !never => cb.params,
            _ => vec![Ty::Any; def.arity],
        };
        // The body may not run at all.
        let before = self.ways();
        self.scopes.push(Vec::new());
        let (mut b, mut btys) = (Vec::new(), Vec::new());
        for (i, (p, elem)) in clause.params.iter().zip(&elems).enumerate() {
            let elem = if elem.is_known() { elem.clone() } else { self.written_param(def, i).unwrap_or(Ty::Any) };
            self.pattern(p);
            p.bindings(&mut b);
            self.binding_types(p, &elem, &mut btys);
        }
        let ok = self.check_duplicates(&b, None);
        for (((s, sp), ok), t) in b.into_iter().zip(ok).zip(btys) {
            if ok {
                self.block_names.insert(sp);
                self.loop_names.insert(sp, first_value(&t).unwrap_or("..."));
                self.declare_local(s, sp, false, t);
            }
        }
        self.invariant_names(&clause.params, &clause.body);
        self.loop_body(&clause.body, Some((def.arity, wanted.map_or(def.arity == 2, |n| n == 2))));
        self.pop_scope();
        let after = self.set_ways(before);
        self.join_ways(after);
        if never {
            Ty::Never
        } else {
            Ty::Unit
        }
    }

    /// The body of a loop, whose value nothing uses: its last line must do
    /// something too (`for x in xs do push(ys x)` loses each list).
    /// `names`, for a `for`: how many it has, and whether it goes through a dict.
    fn loop_body(&mut self, body: &Expr, names: Option<(usize, bool)>) {
        self.loops += 1;
        self.loop_lines(body, names);
        self.loops -= 1;
    }

    fn loop_lines(&mut self, body: &Expr, names: Option<(usize, bool)>) {
        let last = match &body.kind {
            ExprKind::Block(stmts) => {
                self.stmts(stmts);
                let Some(Stmt::Expr(e)) = stmts.last() else { return };
                e
            }
            _ => {
                self.expr(body);
                body
            }
        };
        if matches!(last.kind, ExprKind::Unit) {
            return;
        }
        self.lost_value(last);
        let given = given_last(last);
        let own = |s: Sym| names.is_some() && self.scopes.last().is_some_and(|names| names.iter().any(|l| l.sym == s));
        // (`push(ys x)`, whose `ys` is not a name of the loop, was meant to change it.)
        let changes = changed_name(given).is_some_and(|(s, _)| !own(s));
        let within = |a: Span, b: Span| a.file == b.file && b.start <= a.start && a.end <= b.end;
        let lost = |d: &Diagnostic| {
            (d.code == "E024" || d.code == "W008" && !changes) && d.span.is_some_and(|s| within(s, last.span) && within(given.span, s))
        };
        let Some(i) = self.diags.iter().position(lost) else { return };
        if let Some(h) = crate::hints::loop_as_value(body.span, last, given.span, names) {
            // (`total + x`, whose `total` is not a name of the loop: maybe `total += x`.)
            let adds =
                matches!(&given.kind, ExprKind::Binary(BinOp::Add | BinOp::Sub, l, ..) if matches!(l.kind, ExprKind::Var(s) if !own(s)));
            let d = &mut self.diags[i];
            d.helps.truncate(if adds && names.is_some() { d.helps.len().saturating_sub(1) } else { 0 });
            d.helps.push(h);
            d.fixes.clear();
            // (An `if` without `else` is right in this help.)
            self.diags.retain(|d| d.code != "E019" || d.span != Some(given.span));
        } else if matches!(&last.kind, ExprKind::Binary(_, l, ..) if matches!(l.kind, ExprKind::Var(s) if own(s))) {
            // (The next turn gives its name another value: `x += 1` would be lost too.)
            let d = &mut self.diags[i];
            d.helps.drain(..d.helps.len().saturating_sub(1));
        }
    }

    /// A line whose value nothing uses.
    fn lost_value(&mut self, e: &Expr) {
        if !has_effect(e, &|name| self.may_call(name), &self.assigned.sites) {
            self.nothing_done(e);
        }
        self.lost_result(e);
    }

    /// A line that changes nothing: its value is lost, or the names it gives
    /// (`if n > 1 then msg = "big" else msg = "small"`, for a new `msg`).
    fn nothing_done(&mut self, e: &Expr) {
        let mut names = Vec::new();
        new_names(e, &self.assigned.sites, &mut names);
        if names.is_empty() {
            let mut d = unused_value(e);
            if let Some(h) = self.function_help(e) {
                d.helps = vec![h];
            } else if let Some(h) = self.change_meant(e) {
                d.helps.insert(0, h);
            }
            self.diags.push(d);
            return;
        }
        // (A name of outside that a function cannot change: said there.)
        names.retain(|(_, at)| !self.assigned.refused.contains(at));
        let Some(&(s, at)) = names.first() else { return };
        for (s, at) in &names {
            self.lost_names.insert(*s);
            self.lost_spans.insert(*at);
        }
        // Said here, once.
        self.diags.retain(|d| d.code != "W001" || !names.iter().any(|(_, at)| d.span == Some(*at)));
        self.diags.push(
            Diagnostic::error(
                "E024",
                t!(
                    "`{s}` is a new name of this block, which ends without using it",
                    "`{s}` est un nouveau nom de ce bloc, qui se termine sans s'en servir"
                ),
            )
            .at(at)
            .label(t!("this value is lost", "cette valeur est perdue"))
            .help(self.outside(s).and_then(|_| self.give_back_help(s)).unwrap_or_else(|| first_value_help(s))),
        );
    }

    /// `total + x` alone on its line, for `total += x`, and `name == "Ada"`
    /// for `name = "Ada"`.
    fn change_meant(&self, e: &Expr) -> Option<String> {
        let ExprKind::Binary(op, l, r, _) = &e.kind else { return None };
        let ExprKind::Var(s) = l.kind else { return None };
        let sign = match op {
            BinOp::Add => "+=",
            BinOp::Sub => "-=",
            BinOp::Mul => "*=",
            BinOp::Div => "/=",
            BinOp::Eq => "=",
            _ => return None,
        };
        // (Not when the operation itself is an error: `names + 4`.)
        let (lk, rk) = (self.likely_kinds(l), self.likely_kinds(r));
        let works = lk & NUMBER != 0 && rk & NUMBER != 0 || *op == BinOp::Add && (text_and(lk, rk) || lk & LIST != 0 && rk & LIST != 0);
        if !(self.can_change(s) && (works || *op == BinOp::Eq && lk & !FUNC != 0)) {
            return None;
        }
        let value = kinds::written(r.span)?;
        Some(t!("to change `{s}`, write `{s} {sign} {value}`", "pour changer `{s}`, écrivez `{s} {sign} {value}`"))
    }

    /// The kinds that a value may be, as its code shows without checking it.
    fn likely_kinds(&self, e: &Expr) -> types::Kinds {
        match &e.kind {
            ExprKind::Int(_) | ExprKind::Float(_) => NUMBER,
            ExprKind::Text(_) | ExprKind::Template(_) => TEXT,
            ExprKind::List(..) => LIST,
            ExprKind::Var(s) => match self.scopes.iter().flatten().rev().find(|l| l.sym == *s) {
                Some(l) => l.ty.kinds(),
                None => self.gtypes.get(s).map_or(types::ALL, Ty::kinds),
            },
            _ => types::ALL,
        }
    }

    /// What a call to a built-in function gives; reports an argument it
    /// never accepts.
    fn builtin_result(&mut self, name: &str, exprs: &[&Expr], tys: &[Ty], span: Span) -> Ty {
        if name == "pow" && tys.len() == 2 {
            return self.arith(BinOp::Pow, Some(exprs[0]), &tys[0], Some(exprs[1]), &tys[1], span);
        }
        if name == "assert_eq" && tys.len() == 2 && tys[0].is_known() && tys[1].is_known() && !may_be_equal(&tys[0], &tys[1]) {
            self.never_equal_assertion(exprs, tys, span);
            return Ty::Never;
        }
        if name == "print" {
            for (e, t) in exprs.iter().zip(tys) {
                self.shown_function(e, t);
            }
        }
        match types::builtin_call(name, tys) {
            None => Ty::Any,
            Some(Outcome::Gives(t)) => {
                if crate::builtins::programs::options(name).is_some() {
                    return if self.command(name, exprs, tys, span) { t } else { Ty::Never };
                }
                self.regex_braces(name, exprs);
                if let Some(t) = self.regex_call(name, exprs) {
                    return t;
                }
                // `get(record "field")`: the type of the field.
                if let (Some(Ty::Record(r)), Some(ExprKind::Text(k))) = (tys.first(), exprs.get(1).map(|e| &e.kind)) {
                    if name == "get" {
                        return match r.get(k) {
                            Some(ft) => Ty::option(ft.clone()),
                            None if r.exact => Ty::data(Sym::new("Option"), Some(vec![(Sym::new("None"), Vec::new())])),
                            None => t,
                        };
                    }
                }
                t
            }
            Some(Outcome::Wrong { index, expected }) => {
                // The error the function stops with, hints included.
                let (got, shown) = (&tys[index], what(Some(exprs[index]), &tys[index]));
                let mut d = crate::builtins::wrong_argument(name, index, expected, &shown, got.kinds(), exprs[index].span);
                if let Some(held) = Held::of_type(got, Some(exprs[index])) {
                    held.argument(&mut d, name, expected.kinds());
                } else if let ("put", 0, [old, key, new]) = (name, index, exprs) {
                    if let ExprKind::Text(k) = &key.kind {
                        if let Some(help) = self.build_again(got, old, &[(k.to_string(), new)]) {
                            d.helps.insert(0, help);
                        }
                    }
                }
                self.diags.push(*d);
                Ty::Never
            }
        }
    }

    /// `run`, `ask`, `http_request`: an option that does not exist is an error
    /// (then: false), a command written for a shell a warning.
    fn command(&mut self, name: &str, exprs: &[&Expr], tys: &[Ty], span: Span) -> bool {
        use crate::builtins::programs;
        let (at, known) = programs::options(name).unwrap_or_default();
        if let Some(Ty::Record(r)) = tys.get(at) {
            if let Some((option, _)) = r.fields.iter().find(|(f, _)| r.exact && !known.contains(&&**f)) {
                self.diags.push(*programs::unknown_option(name, option, known, span));
                return false;
            }
        }
        if let (true, Some(Expr { kind: ExprKind::Text(command), span: at, .. })) = (name != "http_request", exprs.first()) {
            // (A function may be checked more than once.)
            let again = self.diags.iter().any(|d| d.code == "W014" && d.span == Some(*at));
            if let Some((word, help)) = programs::shell_word(name, command).filter(|_| !again) {
                self.diags.push(
                    Diagnostic::warning(
                        "W014",
                        t!("`{word}` is plain text in a command", "`{word}` est un simple texte dans une commande"),
                    )
                    .at(*at)
                    .help(help),
                );
            }
        }
        true
    }

    /// A regex written in the code is read before running: a mistake in it
    /// (or in the replacement of `replace_all`) is shown at its place, and
    /// `named_captures` gives a record with the names of its groups.
    fn regex_call(&mut self, name: &str, exprs: &[&Expr]) -> Option<Ty> {
        use crate::builtins::regex::{regex_error, replacement, span_in_text, Regex};
        if !TAKE_A_REGEX.contains(&name) {
            return None;
        }
        let at_place = |e: &Expr, source: &str, err, in_replacement| {
            let err: &crate::builtins::regex::RegexError = err;
            match span_in_text(e.span, err.at, err.len) {
                Some(span) => regex_error(err, source, in_replacement, span, true),
                None => regex_error(err, source, in_replacement, e.span, false),
            }
        };
        let e = exprs.get(1)?;
        let ExprKind::Text(pattern) = &e.kind else { return None };
        let re = match Regex::new(pattern) {
            Ok(re) => re,
            Err(err) => {
                self.diags.push(*at_place(e, pattern, &err, false));
                return Some(Ty::Never);
            }
        };
        if name == "replace_all" {
            if let Some(Expr { kind: ExprKind::Text(new), .. }) = exprs.get(2).copied() {
                if let Err(err) = replacement(new, &re) {
                    self.diags.push(*at_place(exprs[2], new, &err, true));
                    return Some(Ty::Never);
                }
            }
        }
        if name == "named_captures" && re.names().iter().any(Option::is_some) {
            let fields = re.names().iter().flatten().map(|n| (n.clone(), Ty::Text)).collect();
            return Some(Ty::option(Ty::record(fields, true)));
        }
        None
    }

    /// `assert_eq(actual expected)` with values of kinds that are never equal.
    fn never_equal_assertion(&mut self, exprs: &[&Expr], tys: &[Ty], span: Span) {
        let (a, b) = (tys[0].name(), tys[1].name());
        let mut d = Diagnostic::error(
            "E015",
            t!(
                "this assertion always fails: {a} and {b} are never equal",
                "cette assertion échoue toujours : {a} et {b} ne sont jamais égaux"
            ),
        )
        .at(span)
        .label(format!("{} ≠ {}", short(Some(exprs[0]), &tys[0]), short(Some(exprs[1]), &tys[1])));
        let wrapped = |t: &Ty| matches!(t.kinds(), OPTION | RESULT);
        d = if wrapped(&tys[0]) != wrapped(&tys[1]) {
            d.help(t!(
                "one value is inside an Option or a Result: compare it with `Some(...)` or `Ok(...)`,\nlike `assert_eq(parse_int(\"3\") Ok(3))`",
                "une valeur est dans une Option ou un Result : comparez-la avec `Some(...)` ou `Ok(...)`,\ncomme `assert_eq(parse_int(\"3\") Ok(3))`"
            ))
        } else {
            d.help(t!(
                "values of different kinds are never equal: Rythme never converts values to compare them",
                "des valeurs de natures différentes ne sont jamais égales : Rythme ne convertit jamais les valeurs pour les comparer"
            ))
        };
        self.diags.push(d);
    }

    /// A function shown in a text or printed appears as `<fn name>`: it was
    /// probably meant to be called.
    fn shown_function(&mut self, e: &Expr, t: &Ty) {
        let Ty::Func(f) = t else { return };
        if self.shown_after_block(e) {
            return;
        }
        let call = match (&e.kind, f.arity) {
            (ExprKind::Var(s), Some((0, _))) => format!("{s}()"),
            (ExprKind::Var(s) | ExprKind::Ctor(s), _) => format!("{s}(...)"),
            _ => "f(...)".to_string(),
        };
        let label = if matches!(e.kind, ExprKind::Ctor(_)) {
            t!("a constructor, shown as `<constructor ...>`", "un constructeur, affiché comme `<constructeur ...>`")
        } else {
            t!("a function, shown as `<fn ...>`", "une fonction, affichée comme `<fn ...>`")
        };
        self.diags.push(
            Diagnostic::warning("W009", t!("this shows a function, not a value", "ceci affiche une fonction, pas une valeur"))
                .at(e.span)
                .label(label)
                .help(t!("to show what it gives, call it: `{call}`", "pour afficher ce qu'elle donne, appelez-la : `{call}`")),
        );
    }

    /// `for x in xs do max = x end`, then `print(max)`: this is the built-in
    /// function again, not the value given in the block.
    fn shown_after_block(&mut self, e: &Expr) -> bool {
        let ExprKind::Var(s) = e.kind else { return false };
        let Some(&(_, at, _)) = self.gone.iter().rev().find(|(n, at, _)| *n == s && at.start < e.span.start) else { return false };
        if !self.is_builtin_here(s) {
            return false;
        }
        self.diags.retain(|d| d.code != "W001" || d.span != Some(at));
        self.diags.push(
            Diagnostic::warning("W009", t!("this shows a function, not a value", "ceci affiche une fonction, pas une valeur"))
                .at(e.span)
                .label(t!("a function, shown as `<fn ...>`", "une fonction, affichée comme `<fn ...>`"))
                .secondary(at, t!("a name of this block only", "un nom de ce bloc seulement"))
                .help(t!(
                    "after the block, `{s}` is the built-in function again. To keep a value, give another name a first value before the block, like\n  my_{s} = ...",
                    "après le bloc, `{s}` est de nouveau la fonction intégrée. Pour garder une valeur, donnez une première valeur à un autre nom avant le bloc, comme\n  mon_{s} = ..."
                )),
        );
        true
    }

    /// Does this name mean a built-in function here?
    fn is_builtin_here(&self, s: Sym) -> bool {
        !self.scopes.iter().flatten().any(|l| l.sym == s)
            && !self.own.contains_key(&s)
            && self.know.globals.get(&s).is_some_and(|g| g.kind == GKind::Builtin)
    }

    /// Can at least one definition of the function accept arguments of these types?
    fn some_clause_accepts(&self, def: &FnDef, tys: &[Ty]) -> bool {
        def.clauses.iter().any(|c| c.params.iter().zip(tys).all(|(p, t)| self.can_match(p, t, true)))
    }

    fn no_clause(&mut self, def: &FnDef, exprs: &[&Expr], tys: &[Ty], span: Span) {
        let name = def.name.map(|n| n.name().to_string()).unwrap_or_else(|| "fn".to_string());
        // Like the run time shows them when they are written in the code (`5`, `None`), or by their type.
        let shown: Vec<String> = exprs
            .iter()
            .zip(tys)
            .map(|(e, t)| match (&e.kind, literal(e)) {
                (_, Some(v)) => v.repr(),
                (ExprKind::Ctor(c), None) if matches!(t, Ty::Data(_)) => c.to_string(),
                _ => t.name(),
            })
            .collect();
        let mut d = Diagnostic::error(
            "E006",
            t!(
                "no definition of `{name}` accepts these arguments: {name}({})",
                "aucune définition de `{name}` n'accepte ces arguments : {name}({})",
                crate::value::join_written(&shown)
            ),
        )
        .at(span)
        .label(t!("called here", "appelée ici"));
        for clause in def.clauses.iter().take(4) {
            d = d.secondary(clause.span, t!("does not match", "ne correspond pas"));
        }
        self.diags.push(d.help(t!(
            "add a definition that handles this case, for example one that ends with a plain name or `_`",
            "ajoutez une définition qui traite ce cas, par exemple une qui se termine par un simple nom ou `_`"
        )));
    }

    /// `value.name(args)` calls the field `name` of a record, or else the
    /// function `name` with the value first.
    fn method_call(&mut self, e: &Expr, recv: &Expr, name: Sym, args: &[Expr], name_span: Span) -> Ty {
        self.spaced_value(name_span, e.span, spaces::Join::Paren);
        self.sequence_spaces(&args.iter().collect::<Vec<_>>());
        let rt = self.expr(recv);
        let field = match &rt {
            Ty::Record(r) => match r.get(&name.name()) {
                Some(t) => Some(Some(t.clone())),
                None if r.exact => Some(None),
                None => None,
            },
            Ty::Any | Ty::Never => None,
            _ => Some(None),
        };
        match field {
            // The field of the record.
            Some(Some(ft)) if ft.never(FUNC) => {
                for a in args {
                    self.expr(a);
                }
                self.diags.push(
                    Diagnostic::error("E009", t!("the field `{name}` is not a function", "le champ `{name}` n'est pas une fonction"))
                        .at(e.span)
                        .label(t!("cannot be called", "ne peut pas être appelé"))
                        .note(t!("`{name}` is {}", "`{name}` est {}", what(None, &ft)))
                        .help(t!(
                            "to read the field, write it without parentheses: `.{name}`",
                            "pour lire le champ, écrivez-le sans parenthèses : `.{name}`"
                        )),
                );
                Ty::Never
            }
            Some(Some(ft)) => {
                self.may_fail = true;
                self.call_target(None, &Res::Unknown, ft, None, args, e.span)
            }
            // Surely the function.
            Some(None) => match self.lookup_method(name) {
                Some((res, fty)) => self.call_target(Some(name), &res, fty, Some((recv, rt)), args, e.span),
                None => {
                    for a in args {
                        self.expr(a);
                    }
                    let fields: Vec<Rc<str>> = match &rt {
                        Ty::Record(r) => r.fields.iter().map(|(k, _)| k.clone()).collect(),
                        _ => Vec::new(),
                    };
                    self.unknown_method_of(name, name_span, &fields);
                    Ty::Never
                }
            },
            None => {
                let tys: Vec<Ty> = args.iter().map(|a| self.expr(a)).collect();
                self.lost_on_kept(recv, name, args, e.span);
                if let Some(b) = self.surely_builtin(name).filter(|_| !self.may_be_field(name)) {
                    self.wrapped_value(b, &[recv]);
                }
                if rt != Ty::Never && !tys.contains(&Ty::Never) {
                    let exprs: Vec<&Expr> = args.iter().collect();
                    self.need_method(recv, name, &exprs, &tys);
                }
                if rt == Ty::Never && is_path(recv) {
                    // An unknown name (`JSON.parse(t)`): said there, and enough.
                    self.find_local(name);
                } else if matches!(rt, Ty::Record(_)) {
                    // A record that may have more fields: `name` may be one of them.
                    self.lookup_method(name);
                } else {
                    self.method(name, args.len() + 1, e.span, name_span);
                }
                self.may_fail = true;
                if rt == Ty::Never {
                    Ty::Never
                } else {
                    Ty::Any
                }
            }
        }
    }

    /// The function called by `value.name(...)`, if there is one.
    fn lookup_method(&mut self, name: Sym) -> Option<(Res, Ty)> {
        if let Some(r) = self.find_local(name) {
            return Some(r);
        }
        let g = self.own.get(&name).or_else(|| self.know.globals.get(&name)).cloned()?;
        let ty = if self.own.contains_key(&name) { self.own_type(name, &g) } else { self.known_type(name, &g) };
        let r = (Res::Global(g), ty);
        self.note_use(&r);
        Some(r)
    }

    /// `value.name(args)` calls a record's field `name`, or the function `name`.
    fn method(&mut self, name: Sym, n: usize, span: Span, name_span: Span) {
        if self.find_local(name).is_some() {
            return;
        }
        // A record of this file has a field with this name: it may be what is called.
        let maybe_field = self.record_fields.contains(&*name.name());
        let g = self.own.get(&name).or_else(|| self.know.globals.get(&name)).cloned();
        match g {
            Some(g) if matches!(g.kind, GKind::Builtin | GKind::Func) => {
                if !maybe_field {
                    self.check_arity(name, &g, n, span);
                }
            }
            Some(_) => {}
            None if maybe_field => {}
            None => self.unknown_method(name, name_span),
        }
    }

    fn unknown_method(&mut self, name: Sym, name_span: Span) {
        self.unknown_method_of(name, name_span, &[]);
    }

    /// Like `unknown_method`, for a record with exactly these fields: the
    /// closest of them is suggested first.
    fn unknown_method_of(&mut self, name: Sym, name_span: Span, fields: &[Rc<str>]) {
        let shown = name.name();
        let mut d = Diagnostic::warning("W005", t!("there is no function named `{shown}`", "il n'existe pas de fonction nommée `{shown}`"))
            .at(name_span)
            .label(t!("unknown", "inconnue"));
        if let Some(best) = suggest::closest(&shown, fields.iter().map(|s| &**s)) {
            d = d.help(t!(
                "did you mean `.{best}`? (a field of this record)",
                "vouliez-vous dire `.{best}` ? (un champ de cet enregistrement)"
            ));
        } else if let Some(h) = suggest::method_hint(&shown) {
            d = d.help(h);
        } else {
            let (own, builtin) = self.top_names();
            if let Some(best) = suggest::closest_name(&shown, own.iter().map(|s| &**s), builtin.iter().map(|s| &**s)) {
                d = crate::fix::guess(d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?")), name_span, &shown, &best);
            }
        }
        self.diags.push(d.note(t!(
            "`value.{shown}(...)` calls `{shown}(value ...)`, or the field `{shown}` of a record",
            "`valeur.{shown}(...)` appelle `{shown}(valeur ...)`, ou le champ `{shown}` d'un enregistrement"
        )));
    }

    /// Returns false if the call surely fails.
    fn check_arity(&mut self, name: Sym, g: &GlobalInfo, n: usize, span: Span) -> bool {
        match g.kind {
            GKind::CtorValue => {
                self.diags.push(
                    Diagnostic::error("E009", t!("`{name}` is a value, not a function", "`{name}` est une valeur, pas une fonction"))
                        .at(span)
                        .help(t!("write `{name}` without parentheses", "écrivez `{name}` sans parenthèses")),
                );
                false
            }
            GKind::Value => true,
            _ => {
                if let Some((min, max)) = g.arity {
                    if n < min || n > max {
                        self.diags.push(*arity_error(&name.name(), &g.sig, min, max, n, span, g.span));
                        return false;
                    }
                }
                true
            }
        }
    }

    /// The number of arguments of a call to a function held by a value.
    fn check_value_arity(&mut self, name: Option<Sym>, t: &Ty, n: usize, span: Span) -> bool {
        let Ty::Func(f) = t else { return true };
        let Some((min, max)) = f.arity else { return true };
        if n >= min && n <= max {
            return true;
        }
        let shown = name.map(|s| s.name().to_string()).unwrap_or_else(|| "fn".into());
        let sig = f.sig.as_deref().map(|s| s.replacen("fn(", &format!("{shown}("), 1)).unwrap_or_else(|| format!("{shown}(...)"));
        self.diags.push(*arity_error(&shown, &sig, min, max, n, span, None));
        false
    }

    fn field(&mut self, obj: Option<&Expr>, t: &Ty, name: &str, span: Span) -> Ty {
        match t {
            Ty::Never => Ty::Never,
            Ty::Any => Ty::Any,
            Ty::Record(r) => match r.get(name) {
                Some(ft) => ft.clone(),
                None if r.exact => {
                    let mut d =
                        Diagnostic::error("E010", t!("this record has no field `{name}`", "cet enregistrement n'a pas de champ `{name}`"))
                            .at(span)
                            .label(t!("unknown field", "champ inconnu"));
                    if let Some(best) = suggest::closest(name, r.fields.iter().map(|(k, _)| &**k)) {
                        d = crate::fix::guess(d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?")), span, name, &best);
                    }
                    if r.fields.is_empty() {
                        d = d.note(t!("the record is empty: {{}}", "l'enregistrement est vide : {{}}"));
                    } else {
                        let keys: Vec<String> = r.fields.iter().take(12).map(|(k, _)| format!("`{k}`")).collect();
                        d = d.note(t!("its fields are: {}", "ses champs sont : {}", keys.join(", ")));
                    }
                    self.diags.push(d.help(t!(
                        "to get an Option instead of an error, use `get(record \"{name}\")`",
                        "pour obtenir une Option au lieu d'une erreur, utilisez `get(enregistrement \"{name}\")`"
                    )));
                    Ty::Never
                }
                None => Ty::Any,
            },
            Ty::Data(d) => self.data_field(obj, d, name, span),
            other => {
                let mut d = Diagnostic::error("E010", t!("{} has no fields", "{} n'a pas de champs", what(obj, other)))
                    .at(span)
                    .label(t!("no field `{name}` here", "pas de champ `{name}` ici"));
                if crate::builtins::removed(name).is_some() {
                    self.diags.push(crate::fix::removed_name(d, span, name));
                    return Ty::Never;
                }
                // `"Hello " . name`, as in PHP.
                if *other == Ty::Text {
                    let value = self.is_value(Sym::new(name));
                    if let Some((help, fix)) = crate::hints::joined_by_dot(span, value) {
                        self.diags.push(d.help(help).fix(fix));
                        return Ty::Never;
                    }
                }
                if let Some(h) = suggest::method_hint(name) {
                    d = d.help(h);
                    if let Some(new) = suggest::rythme_name(name).filter(|n| *n != "+" && crate::builtins::removed(n).is_none()) {
                        d = crate::fix::guess(d, span, name, new);
                    }
                    self.diags.push(d);
                    return Ty::Never;
                }
                // Neither a field nor a function: maybe a function with a close name.
                let funcs = self.own.iter().chain(self.know.globals.iter());
                let funcs = funcs.filter(|(s, g)| matches!(g.kind, GKind::Builtin | GKind::Func) && !s.is_stored());
                let (builtin, own): (Vec<_>, Vec<_>) = funcs.partition(|(_, g)| g.kind == GKind::Builtin);
                let names = |fs: Vec<(&Sym, &GlobalInfo)>| fs.into_iter().map(|(s, _)| s.name()).collect::<Vec<_>>();
                let (own, builtin) = (names(own), names(builtin));
                if let Some(best) = suggest::closest_name(name, own.iter().map(|s| &**s), builtin.iter().map(|s| &**s)) {
                    d = d.help(t!(
                        "did you mean `.{best}`? (`value.{best}` calls `{best}(value)`)",
                        "vouliez-vous dire `.{best}` ? (`valeur.{best}` appelle `{best}(valeur)`)"
                    ));
                    d = crate::fix::guess(d, span, name, &best);
                }
                self.diags.push(d);
                Ty::Never
            }
        }
    }

    /// Is this the name of a value of the program (not of a function)?
    fn is_value(&self, s: Sym) -> bool {
        match self.scopes.iter().flatten().rev().find(|l| l.sym == s) {
            Some(l) => l.info.is_none(),
            None => self.own.get(&s).is_some_and(|g| g.kind == GKind::Value),
        }
    }

    /// Does a value of type `t` have the field `name`? `None` when it may
    /// or may not.
    fn has_field(&self, t: &Ty, name: &str) -> Option<bool> {
        match t {
            Ty::Any | Ty::Never => None,
            Ty::Record(r) => match r.get(name) {
                Some(_) => Some(true),
                None if r.exact => Some(false),
                None => None,
            },
            Ty::Data(d) => {
                let ctors: Vec<Sym> = match &d.ctors {
                    Some(cs) => cs.iter().map(|(c, _)| *c).collect(),
                    None if self.types_defined_again.contains(&d.name) => return None,
                    None => self.types.get(&d.name)?.clone(),
                };
                let mut found = false;
                let field = Sym::new(name);
                for c in &ctors {
                    found |= self.ctors.get(c)?.fields.contains(&field);
                }
                // Some constructors have it: reading it is what is meant.
                (!ctors.is_empty()).then_some(found)
            }
            _ => Some(false),
        }
    }

    /// `value.name` on a value built with a constructor.
    fn data_field(&mut self, obj: Option<&Expr>, d: &types::DataTy, name: &str, span: Span) -> Ty {
        let ctors: Vec<(Sym, Option<Vec<Ty>>)> = match &d.ctors {
            Some(cs) => cs.iter().map(|(c, fs)| (*c, Some(fs.clone()))).collect(),
            None if self.types_defined_again.contains(&d.name) => return Ty::Any,
            None => self.types.get(&d.name).map(|cs| cs.iter().map(|c| (*c, None)).collect()).unwrap_or_default(),
        };
        let mut found = None;
        let mut names: Vec<Rc<str>> = Vec::new();
        for (c, fs) in &ctors {
            let Some(meta) = self.ctors.get(c) else { return Ty::Any };
            if let Some(i) = meta.fields.iter().position(|f| &*f.name() == name) {
                let t = fs.as_ref().and_then(|fs| fs.get(i).cloned()).unwrap_or(Ty::Any);
                found = Some(found.unwrap_or(Ty::Never).join(&t));
            }
            for f in &meta.fields {
                if !names.contains(&f.name()) {
                    names.push(f.name());
                }
            }
        }
        if let Some(t) = found {
            return t;
        }
        if ctors.is_empty() {
            return Ty::Any;
        }
        let tn = d.name;
        let mut diag = match ctors.as_slice() {
            [(c, _)] => Diagnostic::error("E010", t!("`{c}` has no field `{name}`", "`{c}` n'a pas de champ `{name}`")),
            _ => Diagnostic::error(
                "E010",
                t!("no variant of `{tn}` has a field `{name}`", "aucune variante de `{tn}` n'a de champ `{name}`"),
            ),
        }
        .at(span)
        .label(t!("unknown field", "champ inconnu"));
        if let Some(best) = suggest::closest(name, names.iter().map(|s| &**s)) {
            diag = crate::fix::guess(diag.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?")), span, name, &best);
        }
        let shown: Vec<String> = names.iter().map(|f| format!("`{f}`")).collect();
        diag = match (ctors.as_slice(), shown.is_empty()) {
            ([(c, _)], true) => diag.note(t!("`{c}` has no fields", "`{c}` n'a aucun champ")),
            ([(c, _)], false) => diag.note(t!("the fields of `{c}` are: {}", "les champs de `{c}` sont : {}", shown.join(", "))),
            (_, true) => diag.note(t!("the variants of `{tn}` have no fields", "les variantes de `{tn}` n'ont aucun champ")),
            (_, false) => diag.note(t!("their fields are: {}", "leurs champs sont : {}", shown.join(", "))),
        };
        // `person.name` where `person` is the Option that `find` gave.
        if let Some(held) = Held::of_type(&Ty::Data(Rc::new(d.clone())), obj) {
            self.diags.push(diag.help(held.help(0)));
            return Ty::Never;
        }
        self.diags.push(diag.help(t!(
            "a value of type `{tn}` may be another variant: use `match` to handle each case",
            "une valeur du type `{tn}` peut être une autre variante : utilisez `match` pour traiter chaque cas"
        )));
        Ty::Never
    }

    fn index(&mut self, e: &Expr, a: &Expr, ta: &Ty, b: &Expr, tb: &Ty) -> Ty {
        if *ta == Ty::Never || *tb == Ty::Never || self.bad_index(e.span, Some(a), ta, b, tb) {
            return Ty::Never;
        }
        match ta {
            Ty::List(t) => (**t).clone(),
            Ty::Dict(_, v) => (**v).clone(),
            Ty::Text => Ty::Text,
            Ty::Record(r) => {
                let ExprKind::Text(k) = &b.kind else { return Ty::Any };
                match r.get(k) {
                    Some(t) => t.clone(),
                    None if r.exact => {
                        let mut d =
                            Diagnostic::error("E010", t!("this record has no field `{k}`", "cet enregistrement n'a pas de champ `{k}`"))
                                .at(b.span);
                        if let Some(best) = suggest::closest(k, r.fields.iter().map(|(f, _)| &**f)) {
                            d = crate::fix::guess(d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?")), b.span, k, &best);
                        }
                        self.diags.push(d.help(t!(
                            "use `get(record key)` to receive an Option instead",
                            "utilisez `get(enregistrement clé)` pour obtenir une Option à la place"
                        )));
                        Ty::Never
                    }
                    None => Ty::Any,
                }
            }
            _ => Ty::Any,
        }
    }

    /// Does `a[b]` (at `span`) surely fail, whatever the element? It is said then.
    fn bad_index(&mut self, span: Span, a: Option<&Expr>, ta: &Ty, b: &Expr, tb: &Ty) -> bool {
        if ta.never(LIST | TEXT | RECORD | DICT) {
            let mut d =
                Diagnostic::error("E005", t!("cannot use `[...]` on {}", "impossible d'utiliser `[...]` sur {}", what(a, ta))).at(span);
            d.helps.extend(Held::of_type(ta, a).map(|h| h.help(if tb.only(INT) { LIST } else { 0 })));
            self.diags.push(d.help(t!(
                "`[...]` works on lists, texts, records and dicts",
                "`[...]` fonctionne sur les listes, les textes, les enregistrements et les dictionnaires"
            )));
            return true;
        }
        if ta.only(LIST | TEXT) && tb.never(INT) {
            let mut d = Diagnostic::error(
                "E005",
                t!(
                    "an index must be a whole number (Int), but got {}",
                    "un indice doit être un nombre entier (Int), mais a reçu {}",
                    what(Some(b), tb)
                ),
            )
            .at(b.span);
            if *tb == Ty::Float {
                d.helps.extend(kinds::whole_number(Some(b), None));
            } else if let Some(held) = Held::of_type(tb, Some(b)) {
                d = d.help(held.help(INT));
            }
            self.diags.push(d);
            return true;
        }
        if ta.only(RECORD) && tb.never(TEXT) {
            self.diags.push(
                Diagnostic::error(
                    "E005",
                    t!(
                        "the name of a field must be a text, but got {}",
                        "le nom d'un champ doit être un texte, mais a reçu {}",
                        what(Some(b), tb)
                    ),
                )
                .at(b.span)
                .help(match &b.kind {
                    ExprKind::Symbol(s) => {
                        let record = match a.map(|a| &a.kind) {
                            Some(ExprKind::Var(v)) => Some(v.name()),
                            _ => None,
                        };
                        crate::interp::symbol_field_help(&s.name(), record.as_deref())
                    }
                    _ => t!(
                        "read a field with `record[\"name\"]` or `record.name`",
                        "lisez un champ avec `enregistrement[\"nom\"]` ou `enregistrement.nom`"
                    ),
                }),
            );
            return true;
        }
        false
    }

    /// `p.x = 3`, `grid[y][x] += 1`: what is known of a name that changes is
    /// only its kind, which a new part never changes.
    fn change(&mut self, c: &Change) -> Ty {
        self.may_fail = true;
        let mut t = self.expr(&c.from);
        let mut at = c.from.span;
        let mut stops = t == Ty::Never;
        for (k, step) in c.path.iter().enumerate() {
            let (whole, last) = ((k == 0).then_some(&c.from), k + 1 == c.path.len());
            t = match step {
                Step::Field(name, span) => {
                    let t = self.changed_field(c, whole, &t, name, at, *span, last);
                    at = c.from.span.to(*span);
                    t
                }
                Step::Index(i, span) => {
                    let ti = self.expr(i);
                    stops |= ti == Ty::Never;
                    self.need_index(whole, &t, i, &ti);
                    let t = match &t {
                        _ if t == Ty::Never || ti == Ty::Never => Ty::Never,
                        _ if self.bad_index(*span, whole, &t, i, &ti) => {
                            // `scores = {}`, then `scores[3] = 1`.
                            if t.only(RECORD) && !matches!(i.kind, ExprKind::Symbol(_)) {
                                self.diags.last_mut().expect("just said").helps = vec![crate::vm::dict_help()];
                            }
                            Ty::Never
                        }
                        Ty::Text => {
                            self.diags.push(
                                Diagnostic::error(
                                    "E005",
                                    t!(
                                        "a part of a text cannot get a new value",
                                        "une partie d'un texte ne peut pas recevoir une nouvelle valeur"
                                    ),
                                )
                                .at(*span)
                                .help(crate::vm::text_help()),
                            );
                            Ty::Never
                        }
                        Ty::List(t) => (**t).clone(),
                        Ty::Dict(_, v) => (**v).clone(),
                        _ => Ty::Any,
                    };
                    at = *span;
                    t
                }
            };
            stops |= t == Ty::Never;
        }
        let value = self.expr(&c.value);
        if stops || value == Ty::Never {
            return Ty::Never;
        }
        match c.op {
            Some((op, sign)) if self.arith(op, None, &t, Some(&c.value), &value, sign) == Ty::Never => Ty::Never,
            _ => Ty::Any,
        }
    }

    /// The type of the field `name` of a value of type `t` (at `at`), which
    /// gets a new value (`last`), or whose part does.
    #[allow(clippy::too_many_arguments)]
    fn changed_field(&mut self, c: &Change, whole: Option<&Expr>, t: &Ty, name: &str, at: Span, span: Span, last: bool) -> Ty {
        match t {
            Ty::Never => Ty::Never,
            Ty::Any => Ty::Any,
            Ty::Record(r) => match r.get(name) {
                Some(t) => t.clone(),
                None if last && c.op.is_none() => Ty::Any,
                None => self.field(whole, t, name, span),
            },
            Ty::Dict(..) => {
                self.diags.push(*crate::vm::dict_field(name, at, span));
                Ty::Never
            }
            // A field of a value of a type of the program: a new value is built.
            Ty::Data(_) if t.kinds() == DATA && self.has_field(t, name) == Some(true) => {
                let new = [(name.to_string(), &c.value)];
                let help = whole.filter(|_| last && c.op.is_none()).and_then(|from| self.build_again(t, from, &new));
                self.diags.push(
                    Diagnostic::error("E005", crate::vm::fixed_type(&t.name())).at(at).help(help.unwrap_or_else(crate::vm::parts_help)),
                );
                Ty::Never
            }
            _ => self.field(whole, t, name, span),
        }
    }

    fn range(&mut self, e: &Expr, a: &Expr, ta: &Ty, b: &Expr, tb: &Ty) -> Ty {
        if *ta == Ty::Never || *tb == Ty::Never {
            return Ty::Never;
        }
        if !ta.never(INT) && !tb.never(INT) {
            return Ty::list(Ty::Int);
        }
        let got = if ta.is_known() && tb.is_known() {
            t!("{} and {}", "{} et {}", what(Some(a), ta), what(Some(b), tb))
        } else if ta.never(INT) {
            what(Some(a), ta)
        } else {
            what(Some(b), tb)
        };
        self.diags.push(
            Diagnostic::error(
                "E005",
                t!("a range needs whole numbers, but got {got}", "un intervalle a besoin de nombres entiers, mais a reçu {got}"),
            )
            .at(e.span)
            .help(
                if let Some((x, _)) = [(a, ta), (b, tb)].into_iter().find(|(_, t)| **t == Ty::Float) {
                    kinds::whole_number(Some(x), None)
                } else {
                    Held::of_type(ta, Some(a)).or_else(|| Held::of_type(tb, Some(b))).map(|h| h.help(INT))
                }
                .unwrap_or_else(|| {
                    t!("example: `1..10` is the list of the numbers from 1 to 10", "exemple : `1..10` est la liste des nombres de 1 à 10")
                }),
            ),
        );
        Ty::Never
    }

    fn unary(&mut self, e: &Expr, op: UnOp, x: &Expr, t: &Ty) -> Ty {
        if *t == Ty::Never {
            return Ty::Never;
        }
        self.require(x, if op == UnOp::Neg { NUMBER } else { BOOL });
        match op {
            UnOp::Neg => {
                if *t != Ty::Float {
                    self.may_fail = true;
                }
                if t.never(NUMBER) {
                    let mut d = Diagnostic::error("E005", t!("cannot use `-` on {}", "impossible d'utiliser `-` sur {}", what(Some(x), t)))
                        .at(e.span);
                    d.helps.extend(Held::of_type(t, Some(x)).map(|h| h.help(INT)));
                    self.diags.push(d);
                    return Ty::Never;
                }
                match t {
                    Ty::Int | Ty::Float => t.clone(),
                    _ => Ty::Num,
                }
            }
            UnOp::Not => {
                if self.condition(x, t) {
                    Ty::Bool
                } else {
                    Ty::Never
                }
            }
        }
    }

    /// A condition must be true or false. Returns false if it surely is not.
    fn condition(&mut self, e: &Expr, t: &Ty) -> bool {
        if !t.never(BOOL) {
            return true;
        }
        let mut d = Diagnostic::error(
            "E005",
            t!(
                "a condition must be `true` or `false`, but this is {}",
                "une condition doit être `true` ou `false`, mais ceci est {}",
                what(Some(e), t)
            ),
        )
        .at(e.span)
        .label(t!("not a Bool", "pas un Bool"));
        if t.only(NUMBER) {
            d = d.help(t!(
                "compare it explicitly, for example `x != 0` or `x > 0`",
                "comparez explicitement, par exemple `x != 0` ou `x > 0`"
            ));
        } else if t.only(LIST | TEXT | RECORD | DICT | SET) {
            d = d.help(t!(
                "to test if it is empty, use `is_empty(x)` or `not is_empty(x)`",
                "pour tester si c'est vide, utilisez `is_empty(x)` ou `not is_empty(x)`"
            ));
        } else if t.only(OPTION | RESULT | DATA) {
            d = d.help(t!(
                "use `is_some(x)`, `is_ok(x)`, or `match` to look inside",
                "utilisez `is_some(x)`, `is_ok(x)`, ou `match` pour regarder à l'intérieur"
            ));
        }
        self.diags.push(d);
        false
    }

    fn binary(&mut self, op: BinOp, l: &Expr, r: &Expr, op_span: Span) -> Ty {
        let lt = self.expr(l);
        // The right side of `and` and `or` runs only when needed.
        let before = matches!(op, BinOp::And | BinOp::Or).then(|| self.ways());
        let from = self.diags.len();
        let rt = self.expr(r);
        // `r == ("Paris" or "Rome")`: one mistake.
        if let Some(help) = kinds::compared_with_or(op, l, r).filter(|_| self.diags.len() > from) {
            self.diags.truncate(from + 1);
            self.diags[from].helps = vec![help];
        }
        if let Some(before) = before {
            self.require(r, BOOL);
            self.join_ways(before);
        }
        match op {
            BinOp::And | BinOp::Or => {
                self.require(l, BOOL);
                let left = self.condition(l, &lt);
                // The right side runs only when needed, but when it runs, it
                // must be a Bool too, even a call there (a tail call).
                if !self.condition(r, &rt) {
                    // `r == "Paris" or "paris"`.
                    if let (Some(help), Some(d)) = (kinds::repeat_comparison(op, l, r), self.diags.last_mut()) {
                        d.helps = vec![help];
                    }
                }
                if lt == Ty::Never || !left {
                    Ty::Never
                } else {
                    Ty::Bool
                }
            }
            _ if lt == Ty::Never || rt == Ty::Never => Ty::Never,
            BinOp::Eq | BinOp::Ne => {
                self.equality(op, l, &lt, r, &rt, op_span);
                Ty::Bool
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                // Lists may hold values that cannot be compared, decimals may be `nan`.
                if !matches!((&lt, &rt), (Ty::Int, Ty::Int) | (Ty::Text, Ty::Text) | (Ty::Bool, Ty::Bool)) {
                    self.may_fail = true;
                }
                self.need_comparable(l, &lt, r, &rt);
                if comparable(&lt, &rt) {
                    Ty::Bool
                } else {
                    self.op_error(op, Some(l), &lt, Some(r), &rt, op_span);
                    Ty::Never
                }
            }
            _ => self.arith(op, Some(l), &lt, Some(r), &rt, op_span),
        }
    }

    /// `+ - * / // % **`: what they give, or an error when they surely fail.
    fn arith(&mut self, op: BinOp, l: Option<&Expr>, lt: &Ty, r: Option<&Expr>, rt: &Ty, at: Span) -> Ty {
        if *lt == Ty::Never || *rt == Ty::Never {
            return Ty::Never;
        }
        self.need_arith(op, l, lt, r, rt);
        let (lk, rk) = (lt.kinds(), rt.kinds());
        let numbers = lk & NUMBER != 0 && rk & NUMBER != 0;
        let texts = op == BinOp::Add && text_and(lk, rk);
        let lists = op == BinOp::Add && lk & LIST != 0 && rk & LIST != 0;
        if !(numbers || texts || lists) {
            self.op_error(op, l, lt, r, rt, at);
            return Ty::Never;
        }
        // On numbers: a division by zero, or a whole number with too many digits.
        if numbers {
            self.may_fail = true;
        }
        let mut t = Ty::Never;
        if numbers {
            let int = |t: &Ty| *t == Ty::Int;
            let float = |t: &Ty| *t == Ty::Float;
            t = t.join(&match op {
                BinOp::Div => Ty::Float,
                _ if float(lt) || float(rt) => Ty::Float,
                // `2 ** -1` is 0.5.
                BinOp::Pow => Ty::Num,
                _ if int(lt) && int(rt) => Ty::Int,
                _ => Ty::Num,
            });
        }
        if texts {
            t = t.join(&Ty::Text);
        }
        if lists {
            t = t.join(&Ty::list(lt.elem().join(&rt.elem())));
        }
        t
    }

    /// `"in " + 2026 - 2010`: the `+` comes first, and gives a text.
    fn calculate_first(&self, op: BinOp, l: Option<&Expr>, r: Option<&Expr>) -> Option<String> {
        let (BinOp::Sub, ExprKind::Binary(BinOp::Add, a, b, _), Some(r)) = (op, &l?.kind, r) else { return None };
        let mut first = &**a;
        while let ExprKind::Binary(BinOp::Add, x, ..) = &first.kind {
            first = x;
        }
        let number = |e: &Expr| self.likely_kinds(e) & NUMBER != 0;
        if !matches!(first.kind, ExprKind::Text(_) | ExprKind::Template(_)) || !number(b) || !number(r) {
            return None;
        }
        let (a, b, r) = (kinds::written(a.span)?, kinds::written(b.span)?, kinds::simple(r)?);
        Some(t!(
            "the `+` comes first here and gives a text: put the calculation between parentheses, `{a} + ({b} - {r})`",
            "le `+` se fait d'abord ici et donne un texte : mettez le calcul entre parenthèses, `{a} + ({b} - {r})`"
        ))
    }

    /// The error of an operator that never works with these values, like
    /// the one the program would stop with.
    fn op_error(&mut self, op: BinOp, l: Option<&Expr>, lt: &Ty, r: Option<&Expr>, rt: &Ty, at: Span) {
        let sym = op.symbol();
        let (ln, rn) = (lt.name(), rt.name());
        let msg = match (lt.is_known(), rt.is_known()) {
            (true, true) => t!("cannot use `{sym}` with {ln} and {rn}", "impossible d'utiliser `{sym}` avec {ln} et {rn}"),
            (true, false) => t!("cannot use `{sym}` with {ln}", "impossible d'utiliser `{sym}` avec {ln}"),
            _ => t!("cannot use `{sym}` with {rn}", "impossible d'utiliser `{sym}` avec {rn}"),
        };
        let mut d = Diagnostic::error("E005", msg).at(at).label(format!("{} {sym} {}", short(l, lt), short(r, rt)));
        let text = |t: &Ty| *t == Ty::Text;
        let list = |t: &Ty| matches!(t, Ty::List(_));
        let num = |t: &Ty| matches!(t, Ty::Int | Ty::Float | Ty::Num);
        let dict_or_set = |t: &Ty| matches!(t, Ty::Dict(..) | Ty::Set(_));
        // `double -3`, where `double` is a value of the code: a subtraction (see `parser::command_at`).
        let spaced_minus = match (l, r) {
            (Some(Expr { kind: ExprKind::Var(name), span: ls, .. }), Some(re)) if op == BinOp::Sub && matches!(lt, Ty::Func(_)) => {
                (at.start > ls.end && at.end == re.span.start).then_some(*name)
            }
            _ => None,
        };
        // `count += 1`, without a first value: the function `count`.
        let counted = [(l, rt), (r, lt)].into_iter().find_map(|(e, other)| match e.map(|e| &e.kind) {
            Some(ExprKind::Var(s)) if self.giving.contains(s) && self.is_builtin_here(*s) => Some((*s, other)),
            _ => None,
        });
        let task = |t: &Ty| matches!(t, Ty::Data(d) if d.name == Sym::new("Task"));
        // Nothing says what the other side is, but only a number could go there.
        let maybe_num = |t: &Ty| num(t) || !t.is_known();
        let held = Held::of_type(lt, l).map(|h| (h, l, rt)).or_else(|| Held::of_type(rt, r).map(|h| (h, r, lt)));
        let is_held = held.is_some();
        let dates = kinds::date_type(lt)
            .zip(kinds::date_type(rt))
            .and_then(|(a, b)| kinds::dates(op, l.and_then(kinds::simple), r.and_then(kinds::simple), a || b));
        if task(lt) || task(rt) {
            d = d.help(t!(
                "this is a task, the call of an `async fn`: write `await` before it to use its result, like `await total(x) + 1`",
                "c'est une tâche, l'appel d'une `async fn` : écrivez `await` devant pour utiliser son résultat, comme `await total(x) + 1`"
            ));
        } else if let Some(name) = spaced_minus {
            d = d.help(t!(
                "`{name} -x` subtracts here; to call `{name}`, write `{name}(-x)`",
                "`{name} -x` soustrait ici ; pour appeler `{name}`, écrivez `{name}(-x)`"
            ));
        } else if let Some((s, other)) = counted {
            let first = first_value(other).unwrap_or(if op == BinOp::Add { "..." } else { "0" });
            d = d.help(t!(
                "`{s}` is a built-in function: first give a value to a name of your own, like\n  my_{s} = {first}",
                "`{s}` est une fonction intégrée : donnez d'abord une valeur à un nom à vous, comme\n  mon_{s} = {first}"
            ));
        } else if let Some((held, e, other)) = held {
            d = d.help(held.help(if other.is_known() { other.kinds() } else { 0 }));
            d.helps.extend(kinds::first_or_last(e));
        } else if let Some(help) = dates {
            d = d.help(help);
        } else if op == BinOp::Add && list(lt) && text(rt) {
            let name = l.filter(|l| matches!(l.kind, ExprKind::Var(_)) && kinds::changes_name(at)).and_then(kinds::simple);
            d = d.help(crate::interp::add_to_list(name, r.and_then(kinds::simple)));
            // `print(names + "!")`.
            if !kinds::changes_name(at) {
                d = d.help(crate::interp::value_in_text());
                if let (Some(l), Some(r @ Expr { kind: ExprKind::Text(_) | ExprKind::Template(_), .. })) = (l, r) {
                    d = crate::fix::concat(d, l.span, false, r.span);
                }
            }
        } else if matches!(op, BinOp::Add | BinOp::Sub) && dict_or_set(lt) && dict_or_set(rt) {
            d = d.help(t!(
                "to join two sets or two dicts, use `union(a b)`; to take one away from the other, `difference(a b)`",
                "pour réunir deux ensembles ou deux dictionnaires, utilisez `union(a b)` ; pour retirer l'un de l'autre, `difference(a b)`"
            ));
        } else if let Some(help) = self.calculate_first(op, l, r) {
            d = d.help(help);
        } else if op == BinOp::Add && (text(lt) || text(rt)) {
            d = d.help(crate::interp::value_in_text());
            if let (Some(l), Some(r)) = (l, r) {
                let is_text = |e: &Expr| matches!(e.kind, ExprKind::Text(_) | ExprKind::Template(_));
                if is_text(l) != is_text(r) {
                    d = crate::fix::concat(d, l.span, is_text(l), r.span);
                }
            }
        } else if op == BinOp::Mod && text(lt) {
            d = d.help(suggest::alias_hint("format").unwrap_or_default());
            if let (Some(l @ Expr { kind: ExprKind::Text(_), .. }), Some(r)) = (l, r) {
                d = crate::fix::percent(d, l.span, r.span);
            }
        } else if op == BinOp::Add && (list(lt) || list(rt)) {
            let name = l.filter(|l| matches!(l.kind, ExprKind::Var(_)) && kinds::changes_name(at)).and_then(kinds::simple);
            d = d.help(crate::interp::add_to_list(name, r.and_then(kinds::simple)));
        } else if op == BinOp::Mul && (text(lt) || list(lt)) && maybe_num(rt) {
            // A name most often holds what `input` gave: a number to convert.
            if text(lt) && !l.is_some_and(|l| matches!(l.kind, ExprKind::Text(_) | ExprKind::Template(_))) {
                d = d.help(crate::interp::convert_first());
            }
            d = d.help(crate::interp::repeat());
        } else if (text(lt) && maybe_num(rt)) || (maybe_num(lt) && text(rt)) {
            d = d.help(crate::interp::convert_first());
        }
        if !is_held && matches!(op, BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge) && lt.is_known() && rt.is_known() && ln != rn {
            d = d.help(t!("only values of the same kind can be compared", "seules des valeurs de même nature peuvent être comparées"));
        }
        self.diags.push(d);
    }

    /// `==` and `!=` never fail, but values of different kinds are never equal.
    fn equality(&mut self, op: BinOp, l: &Expr, lt: &Ty, r: &Expr, rt: &Ty, at: Span) {
        // A name that gets new values, all of kinds that are never equal to the other side.
        let (lt, rt) = (&self.kept_kind(l, lt), &self.kept_kind(r, rt));
        let (left, right) = (self.never_given(l, lt, r, rt), self.never_given(r, rt, l, lt));
        let lt = left.as_ref().map_or(lt, |(t, _)| t);
        let rt = right.as_ref().map_or(rt, |(t, _)| t);
        // `print(1 == "1")` shows on purpose that Rythme does not convert values.
        if !lt.is_known() || !rt.is_known() || (literal(l).is_some() && literal(r).is_some()) || may_be_equal(lt, rt) {
            return;
        }
        let (ln, rn) = (lt.name(), rt.name());
        let msg = if op == BinOp::Eq {
            t!(
                "this comparison is always false: {ln} and {rn} are never equal",
                "cette comparaison est toujours fausse : {ln} et {rn} ne sont jamais égaux"
            )
        } else {
            t!(
                "this comparison is always true: {ln} and {rn} are never equal",
                "cette comparaison est toujours vraie : {ln} et {rn} ne sont jamais égaux"
            )
        };
        let sym = op.symbol();
        let mut d = Diagnostic::warning("W006", msg).at(at).label(format!("{} {sym} {}", short(Some(l), lt), short(Some(r), rt)));
        let option = |t: &Ty| t.kinds() == OPTION;
        let text = |t: &Ty| *t == Ty::Text;
        let num = |t: &Ty| t.only(NUMBER);
        if option(lt) || option(rt) {
            d = d.help(t!(
                "to look inside an Option, use `match`, `unwrap_or(x default)` or `is_some(x)`",
                "pour regarder dans une Option, utilisez `match`, `unwrap_or(x defaut)` ou `is_some(x)`"
            ));
        } else if (text(lt) && num(rt)) || (num(lt) && text(rt)) {
            d = d.help(t!(
                "Rythme never converts values to compare them: convert one side first, with `text(x)` or `int(t)`",
                "Rythme ne convertit jamais les valeurs pour les comparer : convertissez d'abord un côté, avec `text(x)` ou `int(t)`"
            ));
        } else {
            d = d.help(t!(
                "values of different kinds are never equal: Rythme never converts values to compare them",
                "des valeurs de natures différentes ne sont jamais égales : Rythme ne convertit jamais les valeurs pour les comparer"
            ));
        }
        if let Some((t, given)) = left.or(right) {
            d = d.secondary(given, t!("here, it gets a value of type {}", "ici, il reçoit une valeur de type {}", t.name()));
        }
        self.diags.push(d);
    }

    fn match_expr(&mut self, e: &Expr, subject: &Expr, arms: &[Arm]) -> Ty {
        let st = self.expr(subject);
        let mut catch_all: Option<Span> = None;
        let mut reported = false;
        let mut result = Ty::Never;
        let mut any_matches = false;
        // Cases that never match the type of the value: reported unless no case matches at all.
        let mut dead: Vec<Diagnostic> = Vec::new();
        // The value goes to one of the cases, and only of the kinds it matches.
        let before = self.ways();
        let mut after: Option<Vec<types::Kinds>> = None;
        let subject_param = self.tracked(subject);
        if arms.iter().any(|a| matches!(&a.pat.kind, PatKind::Ctor(c, _) if matches!(&*c.name(), "Some" | "Ok"))) {
            self.never_wrapped(subject);
        }
        for (i, arm) in arms.iter().enumerate() {
            if let (Some(prev), false) = (catch_all, reported) {
                reported = true;
                self.diags.push(
                    Diagnostic::warning("W004", t!("this case can never be reached", "ce cas ne peut jamais être atteint"))
                        .at(arm.pat.span)
                        .secondary(prev, t!("this case already handles everything", "ce cas traite déjà tout"))
                        .help(t!("cases are tried in order: put `_` last", "les cas sont essayés dans l'ordre : mettez `_` en dernier")),
                );
            } else if catch_all.is_none() {
                if let Some(prev) = arms[..i].iter().find(|a| a.guard.is_none() && self.covers(&a.pat, &arm.pat)) {
                    self.diags.push(
                        Diagnostic::warning("W004", t!("this case can never be reached", "ce cas ne peut jamais être atteint"))
                            .at(arm.pat.span)
                            .secondary(prev.pat.span, t!("this case already handles these values", "ce cas traite déjà ces valeurs"))
                            .help(t!(
                                "a value goes to the first case that fits: remove this case, or change it",
                                "une valeur va au premier cas qui lui convient : supprimez ce cas, ou modifiez-le"
                            )),
                    );
                } else if let Some(d) =
                    range_warning(&arms[..i].iter().filter(|a| a.guard.is_none()).map(|a| &a.pat).collect::<Vec<_>>(), &arm.pat, None)
                {
                    self.diags.push(d);
                } else if !self.can_match(&arm.pat, &st, false) {
                    dead.push(
                        Diagnostic::warning("W004", t!("this case can never be reached", "ce cas ne peut jamais être atteint"))
                            .at(arm.pat.span)
                            .label(t!(
                                "a value of type {} never matches this pattern",
                                "une valeur de type {} ne correspond jamais à ce motif",
                                st.name()
                            ))
                            .secondary(subject.span, st.name())
                            .help(pattern_help()),
                    );
                }
            }
            if arm.guard.is_none() && self.catches_all(&arm.pat, &st) && catch_all.is_none() {
                catch_all = Some(arm.pat.span);
            }
            self.scopes.push(Vec::new());
            self.set_ways(before.clone());
            if subject_param.is_some() {
                let k = self.pattern_kinds(&arm.pat);
                self.require(subject, k);
            }
            self.bind_pattern(&arm.pat, true, &st);
            self.alias(&arm.pat, subject);
            if let Some(g) = &arm.guard {
                let t = self.expr(g);
                self.condition(g, &t);
                self.require(g, BOOL);
            }
            let body = self.expr(&arm.body);
            let way = self.ways();
            after = match (after, way) {
                (Some(a), Some(w)) => Some(a.into_iter().zip(w).map(|(x, y)| x | y).collect()),
                (a, w) => a.or(w),
            };
            if self.can_match(&arm.pat, &st, true) {
                any_matches = true;
                result = result.join(&body);
            }
            self.pop_scope();
        }
        if after.is_some() {
            self.set_ways(after);
        }
        if st.is_known() && !any_matches {
            self.diags.push(
                Diagnostic::error(
                    "E006",
                    t!("no case of this `match` handles {}", "aucun cas de ce `match` ne traite {}", what(Some(subject), &st)),
                )
                .at(subject.span)
                .label(t!("this value", "cette valeur"))
                .help(t!(
                    "add a case for this value, or a last case `_ -> ...` that handles everything else",
                    "ajoutez un cas pour cette valeur, ou un dernier cas `_ -> ...` qui traite tout le reste"
                )),
            );
            return Ty::Never;
        }
        self.diags.extend(dead);
        let pats: Vec<&Pattern> = arms.iter().filter(|a| a.guard.is_none()).map(|a| &a.pat).collect();
        let missing = self.missing(&pats);
        if !missing.is_empty() {
            let list: Vec<String> = missing.iter().map(|m| format!("`{m}`")).collect();
            self.diags.push(
                Diagnostic::warning("W002", t!("this `match` does not handle every case", "ce `match` ne traite pas tous les cas"))
                    .at(Span { end: subject.span.end, ..e.span })
                    .note(t!("not handled: {}", "non traité : {}", list.join(", ")))
                    .help(if missing[0] == "_" {
                        t!(
                            "add a last case `_ -> ...` for all the other values",
                            "ajoutez un dernier cas `_ -> ...` pour toutes les autres valeurs"
                        )
                    } else {
                        t!(
                            "add the missing cases, like `{} -> ...`, or a last case `_ -> ...`",
                            "ajoutez les cas manquants, comme `{} -> ...`, ou un dernier cas `_ -> ...`",
                            missing[0]
                        )
                    }),
            );
        }
        if st == Ty::Never {
            Ty::Never
        } else {
            result
        }
    }

    // ----- patterns ----------------------------------------------------

    /// Is this pattern, on the left of `=`, only an unknown capitalized name
    /// (`MAX`)? Then notes where the first one is.
    fn note_capital(&mut self, p: &Pattern) -> bool {
        match &p.kind {
            PatKind::Ctor(name, args) if args.is_empty() && !self.ctors.contains_key(name) && name.split_module().is_none() => {
                self.capitals.entry(*name).or_insert(p.span);
                true
            }
            _ => false,
        }
    }

    /// `MAX = 3`: the rule, said once for each name.
    fn capital_name(&mut self, p: &Pattern, e: &Expr) -> bool {
        let PatKind::Ctor(name, _) = &p.kind else { return false };
        if !self.note_capital(p) {
            return false;
        }
        if self.capitals.get(name) != Some(&p.span) {
            return true;
        }
        let shown = name.name();
        let mut low = if shown.chars().any(char::is_lowercase) {
            let mut rest = shown.chars();
            rest.next().into_iter().flat_map(char::to_lowercase).chain(rest).collect()
        } else {
            shown.to_lowercase()
        };
        // `max` is a function of Rythme, and `end` a word of the language.
        if crate::builtins::lookup(&low).is_some() || !crate::fix::is_name(&low) {
            low = t!("{low}_value", "valeur_{low}");
        }
        let value = crate::source::get(e.span.file)
            .and_then(|f| f.text.get(e.span.start as usize..e.span.end as usize).map(str::to_string))
            .filter(|v| e.span.start > p.span.end && v.len() <= 30 && !v.contains(['\n', '`']))
            .unwrap_or_else(|| "...".to_string());
        self.diags.push(
            Diagnostic::error(
                "E003",
                t!(
                    "`{shown}` cannot name a value: it starts with a capital letter",
                    "`{shown}` ne peut pas nommer une valeur : il commence par une majuscule"
                ),
            )
            .at(p.span)
            .label(t!("a capital letter", "une majuscule"))
            .help(t!(
                "a name for a value starts with a small letter: `{low} = {value}` (capitals are for types and their cases)",
                "un nom de valeur commence par une minuscule : `{low} = {value}` (les majuscules sont pour les types et leurs cas)"
            )),
        );
        true
    }

    fn pattern(&mut self, p: &Pattern) {
        match &p.kind {
            PatKind::Ctor(name, args) => {
                match self.ctors.get(name).cloned() {
                    None if name.split_module().is_some_and(|(m, x)| self.unknown_in_module(m, x, p.span)) => {}
                    None => {
                        let n = name.name();
                        let mut d = Diagnostic::error("E003", t!("unknown constructor `{n}`", "constructeur inconnu `{n}`"))
                            .at(p.span)
                            .label(t!("not defined", "non défini"));
                        let (builtin, own): (Vec<Sym>, Vec<Sym>) = self.ctors.keys().partition(|c| is_builtin_ctor(**c));
                        let same = own.iter().chain(&builtin).map(|c| c.name()).filter(|c| suggest::other_case(&n, c)).min();
                        let names = |cs: &[Sym]| cs.iter().map(|c| c.name()).collect::<Vec<_>>();
                        let (own, builtin) = (names(&own), names(&builtin));
                        if let Some(there) = self.defined_elsewhere(*name, p.span, false, &d) {
                            d = there;
                        } else if let Some(best) = same {
                            d = crate::fix::guess(d.help(other_case(&best)), p.span, &n, &best);
                        } else if let Some(h) = suggest::alias_hint(&n) {
                            d = d.help(h);
                        } else if let Some(best) = suggest::closest_name(&n, own.iter().map(|s| &**s), builtin.iter().map(|s| &**s)) {
                            d = crate::fix::guess(d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?")), p.span, &n, &best);
                        } else {
                            d = d.help(t!(
                                "constructors are defined with `type`: `type Name = {n}(field) | Other`",
                                "les constructeurs se définissent avec `type` : `type Nom = {n}(champ) | Autre`"
                            ));
                        }
                        self.diags.push(d);
                    }
                    Some(meta) if meta.arity != args.len() => {
                        let blanks = vec!["_"; meta.arity].join(" ");
                        let example = if meta.arity == 0 { name.to_string() } else { format!("{name}({blanks})") };
                        self.diags.push(
                            Diagnostic::error(
                                "E004",
                                t!(
                                    "`{name}` has {} field(s), but this pattern gives {}",
                                    "`{name}` a {} champ(s), mais ce motif en donne {}",
                                    meta.arity,
                                    args.len()
                                ),
                            )
                            .at(p.span)
                            .help(t!("write it like `{example}`", "écrivez-le comme `{example}`")),
                        );
                    }
                    _ => {}
                }
                for a in args {
                    self.pattern(a);
                }
            }
            PatKind::Range(lo, hi) if is_empty(*lo, *hi) => {
                self.diags.push(
                    Diagnostic::warning("W004", t!("this range never matches", "cet intervalle ne correspond jamais"))
                        .at(p.span)
                        .label(t!("no number goes from {lo} up to {hi}", "aucun nombre ne va de {lo} jusqu'à {hi}"))
                        .help(t!(
                            "a range goes from the smaller number to the larger one: `{hi}..{lo}`",
                            "un intervalle va du plus petit nombre au plus grand : `{hi}..{lo}`"
                        )),
                );
            }
            PatKind::List(ps, _) => ps.iter().for_each(|x| self.pattern(x)),
            PatKind::Record(fs) => {
                for (k, x) in fs {
                    if matches!(&x.kind, PatKind::Bind(s) if *s.name() == **k) {
                        self.field_binds.insert(x.span);
                    }
                    self.pattern(x);
                }
            }
            PatKind::Or(alts) => {
                let mut reported = false;
                for a in alts {
                    self.pattern(a);
                    let mut b = Vec::new();
                    a.bindings(&mut b);
                    if let (Some((s, sp)), false) = (b.first(), reported) {
                        reported = true;
                        self.diags.push(
                            Diagnostic::error(
                                "E001",
                                t!(
                                    "patterns joined with `|` cannot give names (here `{s}`)",
                                    "des motifs reliés par `|` ne peuvent pas donner de noms (ici `{s}`)"
                                ),
                            )
                            .at(*sp)
                            .help(t!("write separate cases instead", "écrivez plutôt des cas séparés")),
                        );
                    }
                }
            }
            _ => {}
        }
    }

    /// The types of the names a pattern gives, in the order of
    /// `Pattern::bindings`, when it receives a value of type `t`. A name
    /// that can never be given gets `Never`.
    fn binding_types(&self, p: &Pattern, t: &Ty, out: &mut Vec<Ty>) {
        match &p.kind {
            PatKind::Bind(_) => out.push(t.clone()),
            PatKind::Ctor(name, ps) => {
                let fields = self.ctor_fields(*name, ps.len(), t);
                for (q, f) in ps.iter().zip(fields) {
                    self.binding_types(q, &f, out);
                }
            }
            PatKind::List(ps, rest) => {
                let (elem, whole) = match t {
                    Ty::List(e) => ((**e).clone(), t.clone()),
                    t if t.never(LIST) => (Ty::Never, Ty::Never),
                    Ty::Never => (Ty::Never, Ty::Never),
                    _ => (Ty::Any, Ty::list(Ty::Any)),
                };
                for q in ps {
                    self.binding_types(q, &elem, out);
                }
                if let Some(Some(_)) = rest {
                    out.push(whole);
                }
            }
            PatKind::Record(fs) => {
                for (k, q) in fs {
                    let ft = match t {
                        Ty::Record(r) => match r.get(k) {
                            Some(ft) => ft.clone(),
                            None if r.exact => Ty::Never,
                            None => Ty::Any,
                        },
                        t if t.never(RECORD) => Ty::Never,
                        Ty::Never => Ty::Never,
                        _ => Ty::Any,
                    };
                    self.binding_types(q, &ft, out);
                }
            }
            PatKind::Prefix(_, rest) => {
                let rt = if t.never(TEXT) || *t == Ty::Never { Ty::Never } else { Ty::Text };
                self.binding_types(rest, &rt, out);
            }
            // Alternatives may not bind names; like `Pattern::bindings`, look at the first one.
            PatKind::Or(ps) => ps.iter().take(1).for_each(|q| self.binding_types(q, t, out)),
            _ => {}
        }
    }

    /// The types of the fields of a constructor pattern `name(...)`, for a
    /// value of type `t`.
    fn ctor_fields(&self, name: Sym, n: usize, t: &Ty) -> Vec<Ty> {
        let fields = match t {
            Ty::Data(d) if self.in_type(d.name, name) => match d.fields_of(&name.name(), n) {
                Some(fs) if fs.len() == n => fs,
                Some(_) => vec![Ty::Any; n],
                None => return vec![Ty::Never; n],
            },
            Ty::Any => vec![Ty::Any; n],
            _ => return vec![Ty::Never; n],
        };
        // A field whose type is not known has the type written for it, if any.
        match self.written_fields(name, n) {
            Some(ws) => fields.into_iter().zip(ws).map(|(t, w)| if t == Ty::Any { w } else { t }).collect(),
            None => fields,
        }
    }

    /// May `ctor` be one of the constructors of the type `type_name`?
    fn in_type(&self, type_name: Sym, ctor: Sym) -> bool {
        match self.types.get(&type_name) {
            _ if self.types_defined_again.contains(&type_name) => true,
            Some(cs) => cs.contains(&ctor),
            None => true,
        }
    }

    /// Can a value of type `t` match the pattern? Only false when surely not.
    /// `precise`: also use which constructors the value may have been built
    /// with (a `Circle(1.0)` never matches `Rect(w h)`); otherwise only the
    /// type matters.
    fn can_match(&self, p: &Pattern, t: &Ty, precise: bool) -> bool {
        match (&p.kind, t) {
            (_, Ty::Any | Ty::Never) | (PatKind::Wildcard | PatKind::Bind(_), _) => true,
            (PatKind::Or(alts), _) => alts.iter().any(|a| self.can_match(a, t, precise)),
            (PatKind::Unit, _) => !t.never(UNIT),
            (PatKind::Bool(_), _) => !t.never(BOOL),
            // `1` matches `1.0`, and `1.0` matches `1`.
            (PatKind::Int(_) | PatKind::Big(_) | PatKind::Float(_) | PatKind::Range(..), _) => !t.never(NUMBER),
            (PatKind::Text(_) | PatKind::Prefix(..), _) => !t.never(TEXT),
            (PatKind::Symbol(_), _) => !t.never(SYMBOL),
            (PatKind::Ctor(name, args), _) => {
                // An unknown constructor, or a wrong number of fields, is already an error.
                if self.ctors.get(name).is_none_or(|m| m.arity != args.len()) {
                    return true;
                }
                let Ty::Data(d) = t else { return false };
                if !self.in_type(d.name, *name) {
                    return false;
                }
                let fields = match &d.ctors {
                    None => return true,
                    Some(cs) => match cs.iter().find(|(c, _)| c == name) {
                        Some((_, fs)) => fs.clone(),
                        None if precise => return false,
                        None => return true,
                    },
                };
                fields.len() != args.len() || args.iter().zip(&fields).all(|(a, f)| self.can_match(a, f, precise))
            }
            // An empty list matches `[]` and `[..rest]`, whatever its elements.
            (PatKind::List(ps, _), Ty::List(e)) => ps.iter().all(|q| self.can_match(q, e, precise)),
            (PatKind::List(..), _) => false,
            (PatKind::Record(fs), Ty::Record(r)) => fs.iter().all(|(k, q)| match r.get(k) {
                Some(ft) => self.can_match(q, ft, precise),
                None => !r.exact,
            }),
            (PatKind::Record(_), _) => false,
        }
    }

    /// Does the pattern accept every value of type `t`?
    fn catches_all(&self, p: &Pattern, t: &Ty) -> bool {
        match &p.kind {
            PatKind::Wildcard | PatKind::Bind(_) => true,
            PatKind::Or(alts) => alts.iter().any(|a| self.catches_all(a, t)),
            PatKind::Unit => *t == Ty::Unit,
            // The only constructor of the type of the value.
            PatKind::Ctor(name, args) => match t {
                Ty::Data(d) => {
                    !self.types_defined_again.contains(&d.name)
                        && self.types.get(&d.name).is_some_and(|cs| cs.as_slice() == [*name])
                        && args.iter().all(|a| self.catches_all(a, &Ty::Any))
                }
                _ => false,
            },
            PatKind::Record(fs) => match t {
                Ty::Record(r) => fs.iter().all(|(k, q)| r.get(k).is_some_and(|ft| self.catches_all(q, ft))),
                _ => false,
            },
            _ => false,
        }
    }

    /// Does every value that matches `p` also match `q`? Answers false when
    /// not sure.
    fn covers(&self, q: &Pattern, p: &Pattern) -> bool {
        match (&q.kind, &p.kind) {
            (PatKind::Wildcard | PatKind::Bind(_), _) => true,
            (_, PatKind::Or(alts)) => alts.iter().all(|a| self.covers(q, a)),
            (PatKind::Or(alts), _) => alts.iter().any(|a| self.covers(a, p)),
            (PatKind::Unit, PatKind::Unit) => true,
            (PatKind::Bool(a), PatKind::Bool(b)) => a == b,
            (PatKind::Int(a), PatKind::Int(b)) => a == b,
            (PatKind::Big(a), PatKind::Big(b)) => a == b,
            (PatKind::Float(a), PatKind::Float(b)) => a == b,
            (PatKind::Text(a), PatKind::Text(b)) => a == b,
            // The rest after a prefix is a name or `_`.
            (PatKind::Prefix(a, _), PatKind::Text(b) | PatKind::Prefix(b, _)) => b.starts_with(&**a),
            (PatKind::Int(_) | PatKind::Float(_) | PatKind::Range(..), PatKind::Range(..)) => {
                let (Some((ql, qh)), Some((pl, ph))) = (interval(q), interval(p)) else { return false };
                // An empty range is reported on its own.
                !is_empty(pl, ph) && le(ql, pl) && le(ph, qh)
            }
            (PatKind::Range(lo, hi), PatKind::Int(_) | PatKind::Float(_)) => interval(p).is_some_and(|(n, _)| le(*lo, n) && le(n, *hi)),
            (PatKind::Ctor(a, qs), PatKind::Ctor(b, ps)) => {
                a == b && qs.len() == ps.len() && qs.iter().zip(ps).all(|(x, y)| self.covers(x, y))
            }
            (PatKind::List(qs, qrest), PatKind::List(ps, prest)) => {
                let lengths = match (qrest, prest) {
                    (None, None) => qs.len() == ps.len(),
                    (Some(_), _) => ps.len() >= qs.len(),
                    (None, Some(_)) => false,
                };
                lengths && qs.iter().zip(ps).all(|(x, y)| self.covers(x, y))
            }
            (PatKind::Record(qf), PatKind::Record(pf)) => qf.iter().all(|(k, x)| pf.iter().any(|(j, y)| j == k && self.covers(x, y))),
            _ => false,
        }
    }

    /// Does the pattern accept every value it may receive?
    fn irrefutable(&self, p: &Pattern) -> bool {
        match &p.kind {
            PatKind::Wildcard | PatKind::Bind(_) => true,
            PatKind::Ctor(name, args) => {
                let single = self.ctors.get(name).and_then(|m| self.types.get(&m.type_name)).is_some_and(|v| v.len() == 1);
                single && args.iter().all(|a| self.irrefutable(a))
            }
            PatKind::Or(alts) => alts.iter().any(|a| self.irrefutable(a)),
            // A record pattern needs a record with these fields; `()` needs `()`.
            _ => false,
        }
    }

    /// Cases that none of the patterns handle. When the answer is not clear
    /// (patterns too intricate for this simple analysis), nothing is reported:
    /// a warning must never be wrong.
    fn missing(&self, pats: &[&Pattern]) -> Vec<String> {
        let mut flat: Vec<&Pattern> = Vec::new();
        for p in pats {
            match &p.kind {
                PatKind::Or(alts) => flat.extend(alts.iter()),
                _ => flat.push(p),
            }
        }
        if flat.iter().any(|p| self.irrefutable(p)) {
            return Vec::new();
        }
        let Some(first) = flat.first() else { return vec!["_".to_string()] };
        match &first.kind {
            PatKind::Ctor(name, _) => {
                let Some(meta) = self.ctors.get(name) else { return Vec::new() };
                let Some(variants) = self.types.get(&meta.type_name) else { return Vec::new() };
                // A type name defined again: the value may be of either type.
                if self.types_defined_again.contains(&meta.type_name) || !variants.contains(name) {
                    return Vec::new();
                }
                let mut out = Vec::new();
                for v in variants {
                    let arity = self.ctors.get(v).map(|m| m.arity).unwrap_or(0);
                    let rows: Vec<&[Pattern]> = flat
                        .iter()
                        .filter_map(|p| match &p.kind {
                            PatKind::Ctor(n, args) if n == v && args.len() == arity => Some(args.as_slice()),
                            _ => None,
                        })
                        .collect();
                    if rows.is_empty() {
                        out.push(if arity == 0 { v.to_string() } else { format!("{v}({})", vec!["_"; arity].join(" ")) });
                        continue;
                    }
                    if rows.iter().any(|args| args.iter().all(|a| self.irrefutable(a))) {
                        continue;
                    }
                    // Look inside when only one field is ever refutable: `Some(Some(x))`, `Some(None)`.
                    let refutable: Vec<usize> = (0..arity).filter(|&j| rows.iter().any(|a| !self.irrefutable(&a[j]))).collect();
                    if let [j] = refutable.as_slice() {
                        let inner: Vec<&Pattern> = rows.iter().map(|a| &a[*j]).collect();
                        for m in self.missing(&inner).into_iter().take(3) {
                            let mut fields = vec!["_".to_string(); arity];
                            fields[*j] = m;
                            out.push(format!("{v}({})", fields.join(" ")));
                        }
                    }
                }
                out
            }
            PatKind::Bool(_) => [true, false]
                .into_iter()
                .filter(|b| !flat.iter().any(|p| matches!(p.kind, PatKind::Bool(x) if x == *b)))
                .map(|b| b.to_string())
                .collect(),
            PatKind::List(..) => {
                let mut exact: HashSet<usize> = HashSet::new();
                let mut min_rest: Option<usize> = None;
                let mut unclear = false;
                for p in &flat {
                    if let PatKind::List(elems, rest) = &p.kind {
                        if !elems.iter().all(|e| self.irrefutable(e)) {
                            unclear = true;
                            continue;
                        }
                        match rest {
                            None => {
                                exact.insert(elems.len());
                            }
                            Some(_) => min_rest = Some(min_rest.map_or(elems.len(), |m| m.min(elems.len()))),
                        }
                    }
                }
                let shape = |n: usize| format!("[{}]", vec!["_"; n].join(" "));
                let missing: Vec<String> = match min_rest {
                    Some(m) => (0..m).filter(|n| !exact.contains(n)).map(shape).collect(),
                    None => {
                        let k = exact.iter().max().map_or(0, |m| m + 1);
                        if k == 0 {
                            vec!["[..]".to_string()]
                        } else {
                            vec![format!("[{} ..]", vec!["_"; k].join(" "))]
                        }
                    }
                };
                if unclear {
                    Vec::new()
                } else {
                    missing
                }
            }
            PatKind::Int(_) | PatKind::Big(_) | PatKind::Float(_) | PatKind::Range(..) | PatKind::Text(_) | PatKind::Prefix(..) => {
                vec!["_".to_string()]
            }
            _ => Vec::new(),
        }
    }
}

/// The numbers a number pattern or a range pattern matches, from the first to the second.
fn interval(p: &Pattern) -> Option<(Num, Num)> {
    match p.kind {
        PatKind::Int(n) => Some((Num::Int(n), Num::Int(n))),
        PatKind::Float(f) => Some((Num::Float(f), Num::Float(f))),
        PatKind::Range(lo, hi) => Some((lo, hi)),
        _ => None,
    }
}

/// `a <= b`, for numbers written in the code.
fn le(a: Num, b: Num) -> bool {
    matches!(a.compare(b), Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal))
}

/// Does the range `lo..hi` match no number at all?
fn is_empty(lo: Num, hi: Num) -> bool {
    !le(lo, hi)
}

/// A warning about the range `p` (or the ranges among its alternatives)
/// after the patterns `earlier` of the cases or the definitions before it: the numbers of the range are all handled already by
/// several of them (W004: one alone is found by `covers`), or some of them
/// are (W010). `function`: the name of the function whose definitions these
/// are, `None` for the cases of a `match`.
fn range_warning(earlier: &[&Pattern], p: &Pattern, function: Option<&str>) -> Option<Diagnostic> {
    use std::cmp::Ordering;
    /// The numbers each alternative matches, and whether it is a range.
    fn parts(p: &Pattern) -> Vec<(Num, Num, Span, bool)> {
        let alts = match &p.kind {
            PatKind::Or(alts) => alts.iter().collect(),
            _ => vec![p],
        };
        alts.into_iter()
            .filter_map(|a| {
                let (l, h) = interval(a).filter(|(l, h)| !is_empty(*l, *h))?;
                Some((l, h, a.span, matches!(a.kind, PatKind::Range(..))))
            })
            .collect()
    }
    let before: Vec<(Num, Num, Span, bool)> = earlier.iter().flat_map(|q| parts(q)).collect();
    // Every number of `p`, a single range, in the union of the earlier ones.
    if let PatKind::Range(lo, hi) = p.kind {
        let mut cur = lo;
        let mut used: Vec<Span> = Vec::new();
        let covered = !is_empty(lo, hi)
            && loop {
                // The earlier part that holds `cur` and goes the farthest.
                let Some(best) = before
                    .iter()
                    .filter(|(a, b, ..)| le(*a, cur) && le(cur, *b))
                    .max_by(|x, y| x.1.compare(y.1).unwrap_or(Ordering::Equal))
                else {
                    break false;
                };
                if !used.contains(&best.2) {
                    used.push(best.2);
                }
                if le(hi, best.1) {
                    break true;
                }
                if !le(cur, best.1) || best.1 == cur {
                    break false;
                }
                cur = best.1;
            };
        if covered {
            let d = match function {
                None => Diagnostic::warning("W004", t!("this case can never be reached", "ce cas ne peut jamais être atteint")),
                Some(name) => Diagnostic::warning(
                    "W004",
                    t!("this definition of `{name}` can never be used", "cette définition de `{name}` ne peut jamais être utilisée"),
                ),
            };
            let d = used
                .into_iter()
                .fold(d.at(p.span), |d, sp| d.secondary(sp, t!("handles some of these numbers", "traite une partie de ces nombres")));
            return Some(d.help(t!(
                "together, the cases before it already handle all its numbers: remove it, or change it",
                "ensemble, les cas placés avant lui traitent déjà tous ses nombres : supprimez-le, ou modifiez-le"
            )));
        }
    }
    // Some numbers of a range of `p` already go to an earlier range. A number
    // before a range that holds it (`5 -> ...` then `1..9 -> ...`) is a
    // special case handled first, on purpose.
    for (lo, hi, sp, _) in parts(p).into_iter().filter(|x| x.3) {
        for (a, b, prev, _) in before.iter().filter(|x| x.3) {
            let from = if le(*a, lo) { lo } else { *a };
            let to = if le(hi, *b) { hi } else { *b };
            if le(from, to) {
                let both = show_interval(from, to);
                return Some(
                    Diagnostic::warning("W010", t!("these ranges overlap", "ces intervalles se chevauchent"))
                        .at(sp)
                        .label(t!("{both} is also here", "{both} est aussi ici"))
                        .secondary(*prev, t!("{both} goes here, the first that fits", "{both} va ici, au premier qui convient"))
                        .help(t!(
                            "both ends of a range are included: make the ranges follow each other without overlapping, like `0..9` then `10..19`",
                            "les deux bouts d'un intervalle sont inclus : faites se suivre les intervalles sans qu'ils se chevauchent, comme `0..9` puis `10..19`"
                        )),
                );
            }
        }
    }
    None
}

/// `5`, or `5..9`: the numbers both ranges match, for a message.
fn show_interval(lo: Num, hi: Num) -> String {
    if lo.compare(hi) == Some(std::cmp::Ordering::Equal) {
        lo.to_string()
    } else {
        format!("{lo}..{hi}")
    }
}

/// The real name of a built-in function (it may be used under another name in the REPL).
fn builtin_name(g: &GlobalInfo) -> Option<&'static str> {
    let name = g.sig.split('(').next()?;
    crate::builtins::lookup(name).filter(|b| b.sig == g.sig).map(|b| b.name)
}

fn pattern_help() -> String {
    t!(
        "use `match` to handle the different possible shapes of a value",
        "utilisez `match` pour traiter les différentes formes possibles d'une valeur"
    )
}

/// The value of an expression written as a literal (`36`, `"age"`), or as a
/// list or a record of literals (`[1 2]`, `{a: 1}`).
fn literal(e: &Expr) -> Option<Value> {
    Some(match &e.kind {
        // A parameter, while its function is checked again with the values of a call.
        ExprKind::Var(s) => return needs::literal_arg(*s),
        ExprKind::Int(n) => Value::Int(*n),
        ExprKind::Big(n) => Value::Big(n.clone()),
        ExprKind::Float(f) => Value::Float(*f),
        ExprKind::Text(s) => Value::Text(s.into()),
        ExprKind::Bool(b) => Value::Bool(*b),
        ExprKind::Symbol(s) => Value::Symbol(*s),
        ExprKind::Unit => Value::Unit,
        ExprKind::List(items) => Value::list(
            items
                .iter()
                .map(|it| match it {
                    ListItem::One(x) => literal(x),
                    ListItem::Spread(_) => None,
                })
                .collect::<Option<Vec<Value>>>()?,
        ),
        ExprKind::Record(items) => {
            let mut r = Record::new();
            for it in items {
                let RecordItem::Field(k, _, x) = it else { return None };
                r.set(k.clone(), literal(x)?);
            }
            Value::Record(Rc::new(r))
        }
        _ => return None,
    })
}

/// How a value is shown in a message: like at run time for a value written
/// in the code (`Int 36`), or else by its type.
fn what(e: Option<&Expr>, t: &Ty) -> String {
    match e.and_then(literal) {
        Some(v) => v.describe(),
        None => t!("a value of type {}", "une valeur de type {}", t.name()),
    }
}

/// An operand in the label of an operator error: `Int 36`, `Text`, or `…` when unknown.
fn short(e: Option<&Expr>, t: &Ty) -> String {
    match e.and_then(literal) {
        Some(v) => v.describe(),
        None if t.is_known() => t.name(),
        None => "…".into(),
    }
}

/// Can two values of these types ever be compared with `<`?
fn comparable(lt: &Ty, rt: &Ty) -> bool {
    let (lk, rk) = (lt.kinds(), rt.kinds());
    let both = |k| lk & k != 0 && rk & k != 0;
    if both(NUMBER) || both(TEXT) || both(BOOL) || both(UNIT) || both(LIST) || both(SYMBOL) || both(DICT) || both(SET) {
        return true;
    }
    let data = OPTION | RESULT | DATA;
    if !both(data) {
        return false;
    }
    match (lt, rt) {
        // Two variants compare when they are of the same type: first by
        // constructor, in the order of the type (`None < Some(x)`), then field by field.
        (Ty::Data(a), Ty::Data(b)) => a.name == b.name || [a.name, b.name].contains(&needs::any_data()),
        _ => true,
    }
}

/// Can a value of type `lt` ever be equal to a value of type `rt`?
fn may_be_equal(lt: &Ty, rt: &Ty) -> bool {
    let (lk, rk) = (lt.kinds(), rt.kinds());
    if lk & NUMBER != 0 && rk & NUMBER != 0 {
        return true;
    }
    if lk & rk & (UNIT | BOOL | TEXT | LIST | RECORD | DICT | SET | FUNC | SYMBOL) != 0 {
        return true;
    }
    match (lt, rt) {
        (Ty::Data(a), Ty::Data(b)) => a.name == b.name || [a.name, b.name].contains(&needs::any_data()),
        _ => false,
    }
}

/// The top-level functions, each one after the functions it calls (unless
/// they call each other), so that their types are found in few rounds.
fn callees_first(items: &[Item]) -> Vec<Rc<FnDef>> {
    let defs: Vec<&Rc<FnDef>> = items
        .iter()
        .filter_map(|it| match it {
            Item::Stmt(Stmt::Fn(def)) => Some(def),
            _ => None,
        })
        .collect();
    let index: HashMap<Sym, usize> = defs.iter().enumerate().filter_map(|(i, d)| d.name.map(|n| (n, i))).collect();
    let calls: Vec<Vec<usize>> = defs
        .iter()
        .map(|d| {
            let mut names = Vec::new();
            for c in &d.clauses {
                if let Some(g) = &c.guard {
                    names_in_expr(g, &mut names);
                }
                names_in_expr(&c.body, &mut names);
            }
            names.iter().filter_map(|n| index.get(n).copied()).collect()
        })
        .collect();
    // Depth-first, without recursion: a long chain of functions must not overflow the stack.
    let mut seen = vec![false; defs.len()];
    let mut out = Vec::with_capacity(defs.len());
    for start in 0..defs.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut stack = vec![(start, 0)];
        while let Some((f, next)) = stack.pop() {
            match calls[f].get(next) {
                Some(&g) => {
                    stack.push((f, next + 1));
                    if !seen[g] {
                        seen[g] = true;
                        stack.push((g, 0));
                    }
                }
                None => out.push(defs[f].clone()),
            }
        }
    }
    out
}

/// Calls `f` on each expression directly inside `e`, guards included.
pub fn each_inner<'e>(e: &'e Expr, f: &mut dyn FnMut(&'e Expr)) {
    let clauses = |def: &'e FnDef, f: &mut dyn FnMut(&'e Expr)| {
        for c in &def.clauses {
            c.defaults.iter().chain(&c.guard).for_each(&mut *f);
            f(&c.body);
        }
    };
    match &e.kind {
        ExprKind::Template(parts) => {
            for p in parts {
                if let TemplatePart::Expr(x) = p {
                    f(x);
                }
            }
        }
        ExprKind::List(items) => {
            for it in items {
                let (ListItem::One(x) | ListItem::Spread(x)) = it;
                f(x);
            }
        }
        ExprKind::Record(items) => {
            for it in items {
                let (RecordItem::Field(_, _, x) | RecordItem::Spread(x)) = it;
                f(x);
            }
        }
        ExprKind::Lambda(def) => clauses(def, f),
        ExprKind::Call(x, args) | ExprKind::Method(x, _, args, _) => {
            f(x);
            for a in args {
                f(a);
            }
        }
        ExprKind::Field(x, _, _) | ExprKind::Unary(_, x) | ExprKind::Try(x) | ExprKind::Return(x) => f(x),
        ExprKind::Index(a, b) | ExprKind::Binary(_, a, b, _) | ExprKind::Range(a, b) => {
            f(a);
            f(b);
        }
        ExprKind::If(c, a, b) => {
            f(c);
            f(a);
            f(b);
        }
        ExprKind::For(xs, body) | ExprKind::While(xs, body) => {
            f(xs);
            f(body);
        }
        ExprKind::Match(s, arms) => {
            f(s);
            for arm in arms {
                if let Some(g) = &arm.guard {
                    f(g);
                }
                f(&arm.body);
            }
        }
        ExprKind::Block(stmts) => {
            for s in stmts {
                match s {
                    Stmt::Let(_, x) | Stmt::Expr(x) => f(x),
                    Stmt::Fn(def) => clauses(def, f),
                }
            }
        }
        ExprKind::Change(c) => c.inner().for_each(f),
        ExprKind::Promise(p) => f(&p.cond),
        _ => {}
    }
}

/// Collects the names used in an expression.
fn names_in_expr(e: &Expr, out: &mut Vec<Sym>) {
    if let ExprKind::Var(s) | ExprKind::Method(_, s, _, _) = &e.kind {
        out.push(*s);
    }
    each_inner(e, &mut |x| names_in_expr(x, out));
}

/// Collects the field names written in record literals (`{name: ...}`), or
/// given to a record (`p.name = ...`).
fn fields_in_stmt(s: &Stmt, out: &mut HashSet<Rc<str>>) {
    match s {
        Stmt::Let(_, e) | Stmt::Expr(e) => fields_in_expr(e, out),
        Stmt::Fn(def) => def.clauses.iter().for_each(|c| {
            c.defaults.iter().chain(&c.guard).for_each(|x| fields_in_expr(x, out));
            fields_in_expr(&c.body, out);
        }),
    }
}

fn fields_in_expr(e: &Expr, out: &mut HashSet<Rc<str>>) {
    if let ExprKind::Record(items) = &e.kind {
        for it in items {
            if let RecordItem::Field(k, _, _) = it {
                out.insert(k.clone());
            }
        }
    }
    if let ExprKind::Change(c) = &e.kind {
        for step in &c.path {
            match step {
                Step::Field(k, _) => drop(out.insert(k.clone())),
                Step::Index(i, _) => {
                    if let ExprKind::Text(k) = &i.kind {
                        out.insert(k.clone());
                    }
                }
            }
        }
    }
    each_inner(e, &mut |x| fields_in_expr(x, out));
}

/// May `+` join two values of these kinds into a text: two texts, or a text and a number?
fn text_and(l: types::Kinds, r: types::Kinds) -> bool {
    l & TEXT != 0 && r & (TEXT | NUMBER) != 0 || l & NUMBER != 0 && r & TEXT != 0
}

/// Is this the `else` that the author did not write (see `Parser::if_chain`)?
fn no_else(e: &Expr) -> bool {
    matches!(e.kind, ExprKind::Unit) && e.span.start == e.span.end
}

/// Can evaluating this expression do anything besides computing a value
/// (call a function, leave the function with `?`, give a new value to a
/// name of the code around it)? `may_call(name)`: may `value.name` call a
/// function named `name` (`"Ada".greet`)? `changed`: the names, in
/// `name = value`, that get a new value there.
fn has_effect(e: &Expr, may_call: &dyn Fn(&str) -> bool, changed: &HashSet<Span>) -> bool {
    let effect = |x: &Expr| has_effect(x, may_call, changed);
    match &e.kind {
        ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::Try(_) | ExprKind::For(..) | ExprKind::While(..) | ExprKind::Return(_) => {
            true
        }
        ExprKind::Break | ExprKind::Continue | ExprKind::Promise(_) => true,
        ExprKind::Change(c) => c.inner().any(effect),
        ExprKind::Template(parts) => parts.iter().any(|p| matches!(p, TemplatePart::Expr(x) if effect(x))),
        ExprKind::List(items) => items.iter().any(|it| match it {
            ListItem::One(x) | ListItem::Spread(x) => effect(x),
        }),
        ExprKind::Record(items) => items.iter().any(|it| match it {
            RecordItem::Field(_, _, x) | RecordItem::Spread(x) => effect(x),
        }),
        ExprKind::Field(x, name, _) => may_call(name) || effect(x),
        ExprKind::Unary(_, x) => effect(x),
        ExprKind::Index(a, b) | ExprKind::Binary(_, a, b, _) | ExprKind::Range(a, b) => effect(a) || effect(b),
        ExprKind::If(c, a, b) => effect(c) || effect(a) || effect(b),
        ExprKind::Match(s, arms) => effect(s) || arms.iter().any(|a| effect(&a.body) || a.guard.as_ref().is_some_and(effect)),
        ExprKind::Block(stmts) => stmts.iter().any(|s| match s {
            Stmt::Let(p, x) => {
                let mut names = Vec::new();
                p.bindings(&mut names);
                effect(x) || names.iter().any(|(_, at)| changed.contains(at))
            }
            Stmt::Expr(x) => effect(x),
            Stmt::Fn(_) => false,
        }),
        _ => false,
    }
}

/// The names that the last lines of the blocks of `e` give for themselves,
/// so that their values are lost (not those of a function written in it).
fn new_names(e: &Expr, changed: &HashSet<Span>, out: &mut Vec<(Sym, Span)>) {
    match &e.kind {
        ExprKind::If(_, yes, no) => {
            new_names(yes, changed, out);
            new_names(no, changed, out);
        }
        ExprKind::Match(_, arms) => arms.iter().for_each(|a| new_names(&a.body, changed, out)),
        ExprKind::Block(stmts) => match stmts.last() {
            Some(Stmt::Let(p, _)) => {
                let mut names = Vec::new();
                p.bindings(&mut names);
                out.extend(names.into_iter().filter(|(_, at)| !changed.contains(at)));
            }
            Some(Stmt::Expr(x)) => new_names(x, changed, out),
            _ => {}
        },
        _ => {}
    }
}

/// The help for a name written with other capitals: `Print` for `print`.
fn other_case(best: &str) -> String {
    t!(
        "did you mean `{best}`? (capital and small letters are different)",
        "vouliez-vous dire `{best}` ? (majuscules et minuscules sont différentes)"
    )
}

/// The help for `map(xs x * 2)`.
fn wants_function_help(builtin: &str, param: &str, body: &str) -> String {
    t!("`{builtin}` wants a function: `fn({param}) = {body}`", "`{builtin}` attend une fonction : `fn({param}) = {body}`")
}

/// A first value of this type, for a name that will change.
fn first_value(t: &Ty) -> Option<&'static str> {
    match t {
        Ty::Int | Ty::Num => Some("0"),
        Ty::Float => Some("0.0"),
        Ty::Text => Some("\"\""),
        Ty::List(_) => Some("[]"),
        _ => None,
    }
}

/// A constructor of Rythme's own types: `Some`, `None`, `Ok`, `Err`.
fn is_builtin_ctor(s: Sym) -> bool {
    matches!(&*s.name(), "Some" | "None" | "Ok" | "Err")
}

/// A name, or the fields of one: `os`, `os.path`.
fn is_path(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Var(_) | ExprKind::Ctor(_) => true,
        ExprKind::Field(x, ..) => is_path(x),
        _ => false,
    }
}

/// The value that a line gives last: what the last line of a loop computes,
/// or the branch of an `if` without `else`.
fn given_last(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::For(_, body) | ExprKind::While(_, body) => given_last(body),
        ExprKind::Lambda(def) => given_last(&def.clauses[0].body),
        ExprKind::If(_, a, b) if matches!(b.kind, ExprKind::Unit) => given_last(a),
        ExprKind::Block(stmts) => match stmts.last() {
            Some(Stmt::Expr(x)) => given_last(x),
            _ => e,
        },
        _ => e,
    }
}

/// How to keep, after a block, a name given in it.
fn first_value_help(s: Sym) -> String {
    t!(
        "a name given for the first time in a block is gone after it. To keep it, give it a first value before the block:\n  {s} = ...",
        "un nom donné pour la première fois dans un bloc disparaît après lui. Pour le garder, donnez-lui une première valeur avant le bloc :\n  {s} = ..."
    )
}

/// Does the expression start with a minus sign (`- tax`, `-3 * x`)?
fn starts_with_minus(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Unary(UnOp::Neg, _) => true,
        ExprKind::Int(n) => *n < 0,
        ExprKind::Big(n) => n.is_negative(),
        ExprKind::Float(f) => *f < 0.0,
        ExprKind::Binary(_, l, _, _) | ExprKind::Range(l, _) | ExprKind::Index(l, _) | ExprKind::Field(l, _, _) => starts_with_minus(l),
        _ => false,
    }
}

/// `push(xs 4)`, alone on its line: the name its first argument is, and the
/// call as it is written, when it is short.
fn changed_name(e: &Expr) -> Option<(Sym, String)> {
    let first = match &e.kind {
        ExprKind::Call(_, args) => args.first()?,
        ExprKind::Method(recv, ..) | ExprKind::Field(recv, ..) => recv,
        _ => return None,
    };
    let ExprKind::Var(name) = first.kind else { return None };
    let file = crate::source::get(e.span.file)?;
    let call = file.text.get(e.span.start as usize..e.span.end as usize)?;
    (call.len() <= 60 && !call.contains('\n')).then(|| (name, call.to_string()))
}

/// The result of `name` is lost. `changed`: the name that was meant to
/// change, and the call that gives its new value (`push(xs 4)`: `xs = push(xs 4)`).
fn result_lost(name: &str, sig: &str, changed: Option<(Sym, String)>) -> Diagnostic {
    Diagnostic::warning("W008", t!("the result of `{name}` is lost", "le résultat de `{name}` est perdu"))
        .label(t!("this value is lost", "cette valeur est perdue"))
        .help(match changed {
            Some((name, call)) => t!(
                "`{sig}` gives a new value, and changes nothing: `{name}` stays as it is.\nTo change `{name}`, give it the new value:\n  {name} = {call}",
                "`{sig}` donne une nouvelle valeur, et ne modifie rien : `{name}` reste comme il est.\nPour changer `{name}`, donnez-lui la nouvelle valeur :\n  {name} = {call}"
            ),
            None => t!(
                "`{sig}` gives a new value, and changes nothing.\nTo keep it, give it a name: `new = {sig}`",
                "`{sig}` donne une nouvelle valeur, et ne modifie rien.\nPour la garder, donnez-lui un nom : `nouveau = {sig}`"
            ),
        })
}

/// The error of a name read in the value that would be its first one.
pub fn no_value_yet(s: Sym, span: Span) -> Diagnostic {
    let s = s.shown();
    let first = usual_first(span);
    Diagnostic::error("E003", t!("`{s}` has no value yet", "`{s}` n'a pas encore de valeur"))
        .at(span)
        .label(t!("used here", "utilisé ici"))
        .help(t!(
            "give it a first value before this line, for example:\n  {s} = {first}",
            "donnez-lui une première valeur avant cette ligne, par exemple :\n  {s} = {first}"
        ))
}

/// The first value of the name used at `span`: of `q` in `q.x = 3`, or in `d["k"] = 1`.
fn usual_first(span: Span) -> String {
    let file = crate::source::get(span.file);
    let line = file.as_ref().and_then(|f| f.text.get(span.end as usize..)).and_then(|t| t.lines().next()).unwrap_or("");
    let gives = line.find('=').is_some_and(|i| !line[i + 1..].starts_with('=') && !line[..i].ends_with(['!', '<', '>']));
    if !gives {
        return "0".into();
    }
    match line.strip_prefix('.').map(|l| l.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("")) {
        Some(field) if !field.is_empty() => format!("{{{field}: 0}}"),
        _ if line.starts_with("[\"") || line.starts_with("[:") => "dict()".into(),
        _ if line.starts_with('[') => "[0 0 0]".into(),
        _ => "0".into(),
    }
}

/// An error for an expression statement whose value is thrown away.
fn unused_value(e: &Expr) -> Diagnostic {
    let d = Diagnostic::error(
        "E024",
        t!("this line computes a value but does nothing with it", "cette ligne calcule une valeur mais n'en fait rien"),
    )
    .at(e.span)
    .label(t!("this value is lost", "cette valeur est perdue"));
    if starts_with_minus(e) {
        d.help(t!(
            "a line that starts with `-` is a new statement. To continue the line above,\nend that line with `-` instead:\n  total = price -\n    discount",
            "une ligne qui commence par `-` est une nouvelle instruction. Pour continuer la ligne\nprécédente, terminez plutôt cette ligne par `-` :\n  total = prix -\n    remise"
        ))
    } else {
        d.help(t!(
            "to keep the value, give it a name: `result = ...`; to show it: `print(...)`.\nAlone on its line, `x + 1` computes a result that nothing keeps.",
            "pour garder la valeur, donnez-lui un nom : `resultat = ...` ; pour l'afficher : `print(...)`.\nSeul sur sa ligne, `x + 1` calcule un résultat que rien ne garde."
        ))
    }
}

/// `take_while("" f)`: an empty text has no character to give the function,
/// which is never called (like with an empty list).
fn no_character_given(builtin: &str, exprs: &[&Expr]) -> bool {
    matches!(builtin, "take_while" | "drop_while") && matches!(exprs.first().map(|e| &e.kind), Some(ExprKind::Text(s)) if s.is_empty())
}
