//! The machine code, with Cranelift. The only file that knows it.
//!
//! Each function of the program becomes one or two pieces of code: for a
//! usual call, and for a call in tail position, which also receives its own
//! place (for the list of calls of an error) and the place of the `and` or
//! `or` that wants a Bool. All receive `left`, how many more calls may nest.
//! (With default values, one more of each for the calls that give fewer
//! arguments.)
//!
//! The common case of an operation (two whole numbers of 64 bits, two Floats)
//! is a few instructions; everything else goes to the runtime, out of the way.

use std::collections::{BTreeMap, HashMap, HashSet};

use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
use cranelift_codegen::ir::types::{F64, I32, I64, I8};
use cranelift_codegen::ir::{
    self, AbiParam, BlockArg, InstBuilder, MemFlagsData, Signature, SourceLoc, StackSlot, StackSlotData, StackSlotKind, TrapCode, Value,
};
use cranelift_codegen::isa::{self, CallConv};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_codegen::Context;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{default_libcall_names, DataDescription, DataId, FuncId, Linkage, Module};
use cranelift_object::{ObjectBuilder, ObjectModule};

use rythme::builtins::at_place;
use rythme::interp::MAX_LIST;
use rythme_ir::hir::{Const, FnId, Is, Step};
use rythme_ir::mir::{Block, Body, Callee, End, Goto, Op, Spread, Test, Val, Why};
use rythme_ir::syntax::{BinOp, Num, PromiseKind, Span, Sym, UnOp};

use crate::abi::{self, Info, Number, Pack, Place, Question, Site, NONE};
use crate::counts::{self, BlockCounts};
use crate::facts::{self, Facts, Id, Known, Which};
use crate::functions::{What, Wrong};
use crate::inline::{self, Plan};
use crate::kinds::{self, Bounds, Kind, Of};
use crate::ways::Loops;
use crate::{Backend, Options, Program, Refused, Target};

pub struct Cranelift;

impl Backend for Cranelift {
    fn object(&self, program: &Program, target: &Target, options: Options) -> Result<Vec<u8>, Refused> {
        let facts = facts::find(program)?;
        let isa = processor(target, options)?;
        let name = program.sources.first().map_or("program", |s| s.0.as_str());
        let builder = ObjectBuilder::new(isa, name, default_libcall_names()).map_err(|e| Refused::Target(e.to_string()))?;
        Ok(Maker::new(program, &facts, ObjectModule::new(builder), options).program())
    }
}

fn processor(target: &Target, options: Options) -> Result<isa::OwnedTargetIsa, Refused> {
    let no = |why: String| Refused::Target(format!("`{}`: {why}", target.0));
    let triple: target_lexicon::Triple = target.0.parse().map_err(|e| no(format!("{e}")))?;
    let mut flags = settings::builder();
    let mut set = |name, value| flags.set(name, value).expect("a setting of Cranelift");
    set("opt_level", if options.optimize { "speed" } else { "none" });
    // (Cranelift does not know position-independent code for this one.)
    let fixed = triple.operating_system == target_lexicon::OperatingSystem::Windows
        && matches!(triple.architecture, target_lexicon::Architecture::Aarch64(_));
    set("is_pic", if fixed { "false" } else { "true" });
    // (The same code runs at the same speed wherever it is in the program.)
    set("log2_min_function_alignment", "6");
    // The runtime reads the frames to tell the calls in progress.
    set("preserve_frame_pointers", "true");
    if options.windows {
        set("enable_probestack", "true");
        set("probestack_strategy", "inline");
    }
    let isa = isa::lookup(triple).map_err(|e| no(e.to_string()))?.finish(settings::Flags::new(flags)).map_err(|e| no(e.to_string()))?;
    if isa.pointer_bits() != 64 {
        return Err(no("only processors of 64 bits".into()));
    }
    Ok(isa)
}

/// The functions of the runtime: their name, how many words they receive, and
/// whether they give one.
const RUNTIME: [(&str, usize, bool); 35] = [
    ("rythme_dup", 2, false),
    ("rythme_drop", 2, false),
    ("rythme_list", 3, false),
    ("rythme_append", 5, false),
    ("rythme_extend", 9, false),
    ("rythme_spread", 8, false),
    ("rythme_sized", 4, false),
    ("rythme_index", 8, false),
    ("rythme_items", 7, false),
    ("rythme_record", 3, false),
    ("rythme_with", 5, false),
    ("rythme_merge", 8, false),
    ("rythme_variant", 4, false),
    ("rythme_find", 4, true),
    ("rythme_function", 4, false),
    ("rythme_call", 8, false),
    ("rythme_rest", 4, false),
    ("rythme_after", 1, false),
    ("rythme_place", 3, true),
    ("rythme_change", 10, false),
    ("rythme_numbers", 8, false),
    ("rythme_wrong", 10, false),
    ("rythme_binary", 9, false),
    ("rythme_unary", 7, false),
    ("rythme_matches", 3, true),
    ("rythme_range", 8, true),
    ("rythme_text", 6, false),
    ("rythme_native", 7, false),
    ("rythme_condition", 5, false),
    ("rythme_too_deep", 3, false),
    ("rythme_unknown", 4, false),
    ("rythme_fail", 7, false),
    ("rythme_next", 6, true),
    ("rythme_stopped", 3, false),
    ("rythme_too_far", 3, false),
];

/// How a value is held in a piece of code.
#[derive(Clone, Debug)]
enum Held {
    Unit,
    Bool(Value),
    Small(Value),
    Float(Value),
    /// The same two words as `Any`.
    List(Value, Value),
    /// Its kind, its bits.
    Any(Value, Value),
    /// The first number, and how many there are.
    Range(Box<Held>, Value),
    Arguments(Vec<Val>),
}

/// The words that hold a value of this kind.
fn words(k: Kind) -> &'static [ir::Type] {
    match k {
        Kind::Unit => &[],
        Kind::Bool => &[I8],
        Kind::Small(_) => &[I64],
        Kind::Float => &[F64],
        Kind::Any | Kind::List(_) | Kind::Never => &[I64, I64],
        Kind::Range(_) | Kind::Arguments | Kind::Ctor => unreachable!("only read where it is made"),
    }
}

/// The value of this kind held in these words.
fn held(k: Kind, w: &[Value]) -> Held {
    match k {
        Kind::Unit => Held::Unit,
        Kind::Bool => Held::Bool(w[0]),
        Kind::Small(_) => Held::Small(w[0]),
        Kind::Float => Held::Float(w[0]),
        Kind::List(_) => Held::List(w[0], w[1]),
        _ => Held::Any(w[0], w[1]),
    }
}

/// A piece of code: some code of the program, how many arguments less its
/// calls give, and whether a call in tail position leads to it.
type Piece = (Id, usize, bool);

struct Maker<'a> {
    p: &'a Program,
    facts: &'a Facts,
    /// How the runtime and this code call one another.
    host: CallConv,
    m: ObjectModule,
    runtime: HashMap<&'static str, FuncId>,
    pieces: HashMap<Piece, FuncId>,
    order: Vec<Piece>,
    constants: DataId,
    globals: DataId,
    /// The cells of the fields (`abi::CELL`), and how many there are.
    fields: DataId,
    cells: usize,
    /// The address of what says that the task must stop.
    stop: DataId,
    /// The code of the functions used as values (`Image::entries`).
    entries: DataId,
    info: Info,
    /// The place of each site of `info`.
    sites: HashMap<Site, u32>,
}

fn place(s: Span) -> Place {
    (s.file, s.start, s.end)
}

fn number(n: Num) -> Number {
    match n {
        Num::Int(n) => Number::Int(n),
        Num::Float(x) => Number::Float(x),
    }
}

/// The place of `x` in `list`, where it is added when it is not there yet.
fn index<T: PartialEq>(list: &mut Vec<T>, x: T) -> u32 {
    let at = list.iter().position(|y| *y == x).unwrap_or_else(|| {
        list.push(x);
        list.len() - 1
    });
    at as u32
}

impl<'a> Maker<'a> {
    fn new(p: &'a Program, facts: &'a Facts, mut m: ObjectModule, options: Options) -> Maker<'a> {
        let host = if options.windows { CallConv::WindowsFastcall } else { m.target_config().default_call_conv };
        let runtime = RUNTIME.map(|(name, words, gives)| {
            let mut sig = Signature::new(host);
            sig.params = vec![AbiParam::new(I64); words];
            sig.returns.extend(gives.then_some(AbiParam::new(I64)));
            (name, m.declare_function(name, Linkage::Import, &sig).expect("declared once"))
        });
        let mut data = |name| m.declare_data(name, Linkage::Local, true, false).expect("declared once");
        let (constants, globals, fields) = (data("rythme.constants"), data("rythme.globals"), data("rythme.fields"));
        let stop = data("rythme.stop");
        let entries = m.declare_data("rythme.entries", Linkage::Local, false, false).expect("declared once");
        let callables: Vec<abi::Callable> = facts.values.iter().map(|(id, _)| callable(id.body(p))).collect();
        let names = |s: &Sym| s.to_string();
        let functions = p.modules.iter().flat_map(|m| m.defs.iter().map(|d| m.globals[d.0 .0 as usize].stored));
        let info = Info {
            sources: p.sources.clone(),
            globals: facts.globals.iter().map(names).collect(),
            known: functions.map(|s| s.to_string()).collect(),
            ctors: p
                .ctors
                .iter()
                .zip(&p.conditions)
                .map(|(c, f)| {
                    let value = f.filter(|f| facts.values.iter().any(|v| v.0 == *f));
                    abi::Ctor { check: value.map(|f| facts.number(f)), ..c.clone() }
                })
                .collect(),
            width: callables.iter().map(|c| c.arities().1 + 1).max().unwrap_or(0),
            callables,
            again: facts.again.clone(),
            given: p.given.iter().map(|g| g.iter().map(|(s, at)| (s.to_string(), place(*at))).collect()).collect(),
            ..Info::default()
        };
        Maker {
            p,
            facts,
            host,
            m,
            runtime: runtime.into(),
            pieces: HashMap::new(),
            order: Vec::new(),
            constants,
            globals,
            fields,
            cells: 0,
            stop,
            entries,
            info,
            sites: HashMap::new(),
        }
    }

    fn site(&mut self, site: Site) -> u32 {
        let sites = &mut self.info.sites;
        *self.sites.entry(site.clone()).or_insert_with(|| {
            sites.push(site);
            sites.len() as u32 - 1
        })
    }

    /// The code of a piece, to be made if it is not yet.
    fn piece(&mut self, piece: Piece) -> FuncId {
        if let Some(id) = self.pieces.get(&piece) {
            return *id;
        }
        let sig = self.signature(piece);
        let name = match piece.0 {
            Id::Line(m, i) => format!("rythme.{m}.line.{i}"),
            Id::Fn(m, f) | Id::Small(m, f) => {
                let small = if let Id::Small(..) = piece.0 { ".small" } else { "" };
                let def = self.p.modules[m].bodies[f.0 as usize].def.as_ref().and_then(|d| d.name);
                let less = if piece.1 > 0 { format!(".{}", piece.1) } else { String::new() };
                format!("rythme.{m}.{}.{}{small}{less}{}", f.0, def.map_or("fn".into(), |n| n.name()), if piece.2 { ".tail" } else { "" })
            }
        };
        let id = self.m.declare_function(&name, Linkage::Local, &sig).expect("declared once");
        self.pieces.insert(piece, id);
        self.order.push(piece);
        id
    }

    /// The parameters, then `left`, then for a tail call its site and the one
    /// that wants a Bool (or `NONE`).
    fn signature(&self, (id, less, tail): Piece) -> Signature {
        let (known, body) = (&self.facts.codes[&id], id.body(self.p));
        let mut sig = Signature::new(CallConv::Tail);
        for p in &body.block(body.starts[less]).params {
            sig.params.extend(words(known.vals[p.0 as usize]).iter().map(|t| AbiParam::new(*t)));
        }
        sig.params.push(AbiParam::new(I64));
        if tail {
            sig.params.extend([AbiParam::new(I32); 2]);
        }
        sig.returns.extend(words(known.gives).iter().map(|t| AbiParam::new(*t)));
        sig
    }

    fn program(mut self) -> Vec<u8> {
        let lines: Vec<Id> = self.facts.order.iter().copied().filter(|id| matches!(id, Id::Line(..))).collect();
        let lines: Vec<(usize, Kind, FuncId)> =
            lines.into_iter().map(|id| (id.module(), self.facts.codes[&id].gives, self.piece((id, 0, false)))).collect();
        let mut context = Context::new();
        let mut frontend = FunctionBuilderContext::new();
        for t in &self.facts.tasks {
            let constant = index(&mut self.info.constants, abi::Constant::Function(self.facts.number(t.id)));
            self.info.tasks.push(abi::Task { name: t.name.to_string(), constant, reads: t.reads.clone(), apart: t.apart });
        }
        let entries = self.callables(&mut context, &mut frontend);
        let backs = self.backs(&mut context, &mut frontend);
        let mut done = 0;
        while let Some(piece) = self.order.get(done).copied() {
            context.func.signature = self.signature(piece);
            let first = self.info.helds.len();
            let slots = code(&mut self, piece, &mut context.func, &mut frontend);
            self.m.define_function(self.pieces[&piece], &mut context).unwrap_or_else(|e| panic!("Cranelift refuses the code: {e:?}"));
            self.note(piece, &context, slots, first);
            self.m.clear_context(&mut context);
            done += 1;
        }
        let entry = self.entry(&lines, &mut context, &mut frontend);
        self.tables(entry, &entries, &backs);
        self.m.finish().emit().expect("an object file")
    }

    /// What the runtime must know of the piece just made: its calls, and
    /// where it keeps the site of its tail call. `first`: the first of
    /// `Info::helds` that is about it.
    fn note(&mut self, (id, ..): Piece, context: &Context, slots: Slots, first: usize) {
        let buffer = &context.compiled_code().expect("just compiled").buffer;
        let layout = buffer.frame_layout().expect("a function has a frame");
        let locs = buffer.get_srclocs_sorted();
        let site = |ret: u32| {
            // (The code around the calls has no place: `SourceLoc::default`.)
            let last = locs.partition_point(|l| l.start < ret).checked_sub(1)?;
            let at = (ret <= locs[last].end).then_some(locs[last].loc);
            at.filter(|l| l.is_abs()).map(|l| l.as_abs()).filter(|l| !l.is_default()).map(|l| l.bits())
        };
        let calls = buffer.call_sites().filter_map(|c| Some((c.ret_addr, site(c.ret_addr)?))).collect();
        let under = |slot: StackSlot| layout.frame_to_fp_offset - layout.stackslots[slot].offset;
        let kept = slots.kept.map(under);
        if let Some(homes) = slots.homes {
            let from = under(homes);
            self.info.helds[first..].iter_mut().flatten().for_each(|place| *place = from - 16 * *place);
        }
        self.info.codes.push(abi::Code { kept, calls });
        // Its frame, the two words above it, and its arguments: it makes room
        // at once for those of the calls that may replace it.
        let own = &context.func.signature;
        let runs = self.facts.codes[&id].runs.iter();
        let blocks = id.body(self.p).blocks.iter().zip(runs).filter(|(_, runs)| **runs).map(|(b, _)| b);
        let last = blocks.filter_map(|b| match b.end {
            End::TailCall { f: Callee::Fn(f), ref args, .. } => {
                let all = [Id::Fn(id.module(), f), Id::Small(id.module(), f)].into_iter().filter(|f| self.facts.codes.contains_key(f));
                all.map(|f| self.signature(self.called(f, args.len(), true)).params.len()).max()
            }
            End::TailCall { f: Callee::Val(_), ref args, .. } => Some(self.value_signature(args.len(), true).params.len()),
            _ => None,
        });
        let words = last.fold(own.params.len(), usize::max) + own.returns.len();
        self.frame(id, context, words);
    }

    /// A call of this code takes this much of the stack; `words`: the most it
    /// receives, or gives to the code that replaces it.
    fn frame(&mut self, id: Id, context: &Context, words: usize) {
        let layout = context.compiled_code().expect("just compiled").buffer.frame_layout().expect("a function has a frame");
        let frame = (layout.frame_to_fp_offset + 16 + 8 * words as u32).next_multiple_of(16);
        if self.facts.nested.contains(&id) {
            self.info.frame = self.info.frame.max(frame);
        } else {
            self.info.once += frame;
        }
    }

    /// How a function used as a value is called with `n` arguments: its row,
    /// the arguments, then as in `signature`.
    fn value_signature(&self, n: usize, tail: bool) -> Signature {
        let mut sig = Signature::new(CallConv::Tail);
        sig.params = vec![AbiParam::new(I64); 2 * n + 2];
        if tail {
            sig.params.extend([AbiParam::new(I32); 2]);
        }
        sig.returns = vec![AbiParam::new(I64); 2];
        sig
    }

    /// For each function used as a value and each number of arguments, the
    /// code that goes on in the function, with what it takes from around it.
    fn callables(&mut self, context: &mut Context, frontend: &mut FunctionBuilderContext) -> Vec<(usize, FuncId)> {
        let mut out = Vec::new();
        for (i, (id, taken)) in self.facts.values.iter().copied().enumerate() {
            let (min, max) = self.info.callables[i].arities();
            for (n, tail) in (min..=max).flat_map(|n| [(n, false), (n, true)]) {
                let name = format!("rythme.value.{}.{n}{}", i + 1, if tail { ".tail" } else { "" });
                let sig = self.value_signature(n as usize, tail);
                let f = self.m.declare_function(&name, Linkage::Local, &sig).expect("declared once");
                context.func.signature = sig;
                let to = (id, (max - n) as usize, tail);
                go_on(self, to, taken, &mut context.func, frontend);
                self.m.define_function(f, context).unwrap_or_else(|e| panic!("Cranelift refuses the code: {e:?}"));
                let words = context.func.signature.params.len().max(self.signature(to).params.len()) + 2;
                self.frame(id, context, words);
                self.m.clear_context(context);
                out.push((2 * ((i + 1) * self.info.width as usize + n as usize) + usize::from(tail), f));
            }
        }
        out
    }

    /// For each number of arguments, the code that the runtime uses to call a
    /// function used as a value (`Image::backs`).
    fn backs(&mut self, context: &mut Context, frontend: &mut FunctionBuilderContext) -> Vec<FuncId> {
        let mut out = Vec::new();
        for n in 0..self.info.width as usize {
            let mut sig = Signature::new(self.host);
            sig.params = vec![AbiParam::new(I64); 5];
            let id = self.m.declare_function(&format!("rythme.back.{n}"), Linkage::Local, &sig).expect("declared once");
            context.func.signature = sig;
            let mut b = FunctionBuilder::new(&mut context.func, frontend);
            let start = b.create_block();
            b.append_block_params_for_function_params(start);
            b.switch_to_block(start);
            let &[to, code, row, args, left] = b.block_params(start) else { unreachable!("five words") };
            let mut w = vec![row];
            w.extend((0..2 * n as i32).map(|i| b.ins().load(I64, MemFlagsData::trusted(), args, 8 * i)));
            w.push(left);
            let sig = b.import_signature(self.value_signature(n, false));
            let call = b.ins().call_indirect(sig, code, &w);
            let r = b.inst_results(call).to_vec();
            b.ins().store(MemFlagsData::trusted(), r[0], to, 0);
            b.ins().store(MemFlagsData::trusted(), r[1], to, 8);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize(self.m.target_config());
            self.m.define_function(id, context).unwrap_or_else(|e| panic!("Cranelift refuses the code: {e:?}"));
            self.m.clear_context(context);
            out.push(id);
        }
        out
    }

    /// The piece that a call of `to` with `n` arguments runs.
    fn called(&self, to: Id, n: usize, tail: bool) -> Piece {
        (to, to.body(self.p).arity() - n, tail)
    }

    /// Runs the lines in their order; the runtime calls it.
    fn entry(&mut self, lines: &[(usize, Kind, FuncId)], context: &mut Context, frontend: &mut FunctionBuilderContext) -> FuncId {
        let mut sig = Signature::new(self.host);
        sig.params.push(AbiParam::new(I64));
        let id = self.m.declare_function("rythme.entry", Linkage::Local, &sig).expect("declared once");
        context.func.signature = sig;
        let mut b = FunctionBuilder::new(&mut context.func, frontend);
        let start = b.create_block();
        b.append_block_params_for_function_params(start);
        b.switch_to_block(start);
        let left = b.block_params(start)[0];
        // The names that are functions before any line gives them a value.
        let mut first: Vec<(usize, Sym, abi::Constant)> = Vec::new();
        for name in &self.facts.globals {
            let shared = self.facts.shared.iter().find(|s| s.0 == *name);
            let native = self.p.before.iter().any(|b| b.0 == *name && b.1.is_none());
            if let Some((_, id)) = shared {
                first.push((id.module(), *name, abi::Constant::Function(self.facts.number(*id))));
            } else if native {
                first.push((0, *name, abi::Constant::Native(name.name().to_string())));
            }
        }
        for (module, kind, line) in lines {
            for (_, name, value) in first.extract_if(.., |f| f.0 <= *module) {
                let kind = b.ins().iconst(I64, function_kind(&value));
                let c = index(&mut self.info.constants, value);
                let i = self.facts.globals.iter().position(|g| *g == name).expect("a known name");
                let [from, to] = [self.constants, self.globals].map(|data| address(&mut b, &mut self.m, data));
                let bits = b.ins().load(I64, MemFlagsData::trusted(), from, 16 * c as i32 + 8);
                let dup = self.m.declare_func_in_func(self.runtime["rythme_dup"], b.func);
                b.ins().call(dup, &[kind, bits]);
                b.ins().store(MemFlagsData::trusted(), kind, to, 16 * i as i32);
                b.ins().store(MemFlagsData::trusted(), bits, to, 16 * i as i32 + 8);
            }
            let f = self.m.declare_func_in_func(*line, b.func);
            let call = b.ins().call(f, &[left]);
            let given = b.inst_results(call).to_vec();
            if words(*kind).len() == 2 {
                free(&mut b, &mut self.m, self.runtime["rythme_drop"], given[0], given[1]);
            }
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize(self.m.target_config());
        self.m.define_function(id, context).unwrap_or_else(|e| panic!("Cranelift refuses the entry: {e:?}"));
        self.m.clear_context(context);
        id
    }

    /// The data of the program, and `rythme_program`, which tells the runtime
    /// where everything is (`Image`).
    fn tables(&mut self, entry: FuncId, entries: &[(usize, FuncId)], backs: &[FuncId]) {
        let mut data = DataDescription::new();
        data.set_align(16);
        data.define_zeroinit(16 * self.info.constants.len().max(1));
        self.m.define_data(self.constants, &data).expect("defined once");

        data.clear();
        data.set_align(8);
        let cell: Vec<u8> = [abi::EMPTY, abi::EMPTY, 0].iter().flat_map(|n| n.to_le_bytes()).collect();
        debug_assert_eq!(cell.len(), abi::CELL);
        data.define(cell.repeat(self.cells.max(1)).into());
        self.m.define_data(self.fields, &data).expect("defined once");

        data.clear();
        data.set_align(8);
        data.define_zeroinit(8);
        self.m.define_data(self.stop, &data).expect("defined once");
        self.info.cells = self.cells as u32;

        data.clear();
        data.set_align(16);
        let mut bytes = Vec::new();
        for name in &self.facts.globals {
            // Few names have a value before the first line: `pi`.
            let value = self.p.before.iter().find(|b| b.0 == *name).and_then(|b| b.1);
            let (kind, bits) = value.map_or((abi::NOTHING, 0), |x| (abi::FLOAT, x.to_bits()));
            bytes.extend(kind.to_le_bytes());
            bytes.extend(bits.to_le_bytes());
        }
        bytes.resize(bytes.len().max(16), 0);
        data.define(bytes.into());
        self.m.define_data(self.globals, &data).expect("defined once");

        data.clear();
        data.set_align(8);
        data.define(vec![0; 8 * self.order.len().max(1)].into());
        for (i, piece) in self.order.iter().enumerate() {
            let f = self.m.declare_func_in_data(self.pieces[piece], &mut data);
            data.write_function_addr(8 * i as u32, f);
        }
        let codes = self.m.declare_data("rythme.codes", Linkage::Local, false, false).expect("declared once");
        self.m.define_data(codes, &data).expect("defined once");

        let all = 2 * self.info.width as usize * (self.info.callables.len() + 1);
        let backs_data = self.m.declare_data("rythme.backs", Linkage::Local, false, false).expect("declared once");
        let backs: Vec<(usize, FuncId)> = backs.iter().copied().enumerate().collect();
        for (id, size, codes) in [(self.entries, all, entries), (backs_data, backs.len(), &backs[..])] {
            data.clear();
            data.set_align(8);
            data.define(vec![0; 8 * size.max(1)].into());
            for (at, f) in codes {
                let f = self.m.declare_func_in_data(*f, &mut data);
                data.write_function_addr(8 * *at as u32, f);
            }
            self.m.define_data(id, &data).expect("defined once");
        }

        data.clear();
        let mut bytes = Vec::new();
        self.info.put(&mut bytes);
        let len = bytes.len() as u64;
        data.define(bytes.into());
        let info = self.m.declare_data("rythme.info", Linkage::Local, false, false).expect("declared once");
        self.m.define_data(info, &data).expect("defined once");

        data.clear();
        data.set_align(8);
        let mut bytes = vec![0; 80];
        bytes[8..16].copy_from_slice(&len.to_le_bytes());
        data.define(bytes.into());
        let all = [
            (0, info),
            (24, self.constants),
            (32, self.globals),
            (40, codes),
            (48, self.entries),
            (56, backs_data),
            (64, self.fields),
            (72, self.stop),
        ];
        for (at, id) in all {
            let v = self.m.declare_data_in_data(id, &mut data);
            data.write_data_addr(at, v, 0);
        }
        let f = self.m.declare_func_in_data(entry, &mut data);
        data.write_function_addr(16, f);
        let image = self.m.declare_data("rythme_program", Linkage::Export, false, false).expect("declared once");
        self.m.define_data(image, &data).expect("defined once");
    }
}

/// A function used as a value, for the errors of `rythme`.
fn callable(body: &Body) -> abi::Callable {
    let def = body.def.as_ref().expect("a function");
    let shown = def.shown_params().into_iter().enumerate();
    let params = shown.map(|(i, mut p)| {
        // (`rythme` adds the default value.)
        let value = def.default_text(i).map_or(0, |v| v.len() + " = ".len());
        p.truncate(p.len() - value);
        p
    });
    abi::Callable {
        name: def.name.map(|n| n.name().to_string()).unwrap_or_default(),
        at: place(def.span),
        params: params.collect(),
        defaults: def.defaults().iter().map(|d| place(d.span)).collect(),
        ret: def.ret_type().map(|t| t.to_string()).unwrap_or_default(),
    }
}

/// The first word of a function made when the program starts.
fn function_kind(c: &abi::Constant) -> i64 {
    // (Those of the language are held by their row.)
    abi::FUNCTION | i64::from(!matches!(c, abi::Constant::Function(_))) << 32
}

fn address(b: &mut FunctionBuilder, m: &mut ObjectModule, data: DataId) -> Value {
    let at = m.declare_data_in_func(data, b.func);
    if !m.isa().flags().is_pic() {
        // (Cranelift cannot write a near address for this system.)
        if let ir::GlobalValueData::Symbol { colocated, .. } = &mut b.func.global_values[at] {
            *colocated = false;
        }
    }
    b.ins().symbol_value(I64, at)
}

/// Forgets a value whose kind is known when the program runs.
fn free(b: &mut FunctionBuilder, m: &mut ObjectModule, drop: FuncId, kind: Value, bits: Value) {
    let (yes, after) = (b.create_block(), b.create_block());
    b.set_cold_block(yes);
    let counted = b.ins().icmp_imm_u(IntCC::UnsignedGreaterThanOrEqual, kind, abi::OBJECT);
    b.ins().brif(counted, yes, &[], after, &[]);
    b.switch_to_block(yes);
    let f = m.declare_func_in_func(drop, b.func);
    b.ins().call(f, &[kind, bits]);
    b.ins().jump(after, &[]);
    b.switch_to_block(after);
}

/// The two copies of a code of `Facts::quick`. The first one starts; it leaves
/// for the second one, for good, just before a calculation whose result needs
/// more than 64 bits.
struct Copies<'a> {
    /// What is certain in the second copy.
    usual: &'a Known,
    /// Is the second one being made?
    second: bool,
    /// Its values: several ways lead to a place in it.
    vars: HashMap<Val, Vec<Variable>>,
    /// The places where the first one leaves, an instruction of a block, and
    /// where they are in the second one.
    leaves: BTreeMap<(Block, usize), ir::Block>,
    /// The values that each block needs from outside of it.
    needs: Vec<HashSet<Val>>,
}

/// The values read there, and those of the lists that are never made.
fn read_there(body: &Body, kinds: &[Kind], reads: Vec<Val>) -> Vec<Val> {
    let absent = |v: &Val| kinds[v.0 as usize] == Kind::Arguments;
    let made = |v: Val| body.blocks.iter().flat_map(|b| &b.insts).find(|i| i.out == v).map(|i| i.op.reads());
    reads.into_iter().flat_map(|v| if absent(&v) { made(v).unwrap_or_default() } else { vec![v] }).collect()
}

impl<'a> Copies<'a> {
    fn of(body: &Body, usual: &'a Known) -> Copies<'a> {
        let mut c =
            Copies { usual, second: false, vars: HashMap::new(), leaves: BTreeMap::new(), needs: vec![HashSet::new(); body.blocks.len()] };
        let mut order = body.order();
        order.reverse();
        let mut changed = true;
        while std::mem::take(&mut changed) {
            for b in &order {
                let mut now = c.needed(body, *b, 0);
                now.retain(|v| !body.block(*b).params.contains(v));
                let slot = &mut c.needs[b.0 as usize];
                if now.len() != slot.len() {
                    (*slot, changed) = (now, true);
                }
            }
        }
        c
    }

    /// The values that something reads from the instruction `n` of this block.
    fn needed(&self, body: &Body, at: Block, n: usize) -> HashSet<Val> {
        let block = body.block(at);
        let read = |vs| read_there(body, &self.usual.vals, vs);
        let mut now: HashSet<Val> = read(block.end.reads()).into_iter().collect();
        for g in block.end.gotos() {
            now.extend(&self.needs[g.to.0 as usize]);
        }
        for i in block.insts[n..].iter().rev() {
            now.remove(&i.out);
            now.extend(read(i.op.reads()));
        }
        now
    }
}

/// The function of `update`, for a value of the kind `of`; it holds values of
/// the kinds `holds`.
struct Update {
    of: Kind,
    holds: Vec<Kind>,
    plan: Plan,
}

/// Where the answer of a comparison goes when the next thing is an `if`.
type Ways = Option<(ir::Block, ir::Block)>;

struct Code<'m, 'a, 'f> {
    maker: &'m mut Maker<'a>,
    b: FunctionBuilder<'f>,
    id: Id,
    body: &'a Body,
    kinds: &'a [Kind],
    known: &'a Known,
    /// The block being made, and its instruction.
    at: Block,
    n: usize,
    /// For a code made twice.
    copies: Option<Copies<'a>>,
    counts: Vec<BlockCounts>,
    vals: Vec<Option<Held>>,
    /// How many times each value is read.
    reads: Vec<u32>,
    blocks: Vec<ir::Block>,
    left: Value,
    /// For a tail call: where its site is kept, and who wants a Bool.
    tail: Option<(StackSlot, Value)>,
    /// Room for what the runtime gives (the first place), then its arguments.
    room: StackSlot,
    refs: HashMap<FuncId, ir::FuncRef>,
    loops: Loops,
    /// The lists that a loop reads again and again (see `read_again`).
    again: HashMap<(Block, Val), Block>,
    /// For each of these loops and of these lists: its first element, and how
    /// far the next one is.
    rows: HashMap<(Block, Val), (Variable, Variable)>,
    /// Where the address of the frame is kept, in a function with a loop: read
    /// there, it does not keep one of the few registers that calls leave alone.
    own: Option<StackSlot>,
    /// Where each value has a field, that a question found.
    places: HashMap<(Val, Sym), Variable>,
    /// For the code that a task may run: what its frame holds, and where.
    frame: Option<(counts::Frame, StackSlot)>,
    /// What it holds at the instruction being made, while the runtime works
    /// and while a function called there runs: places in `Info::helds`.
    during: u32,
    left_there: u32,
}

/// The places of the frame of a piece that the runtime reads: the site of its
/// tail call, what it holds.
struct Slots {
    kept: Option<StackSlot>,
    homes: Option<StackSlot>,
}

/// Makes one piece.
fn code(maker: &mut Maker, piece: Piece, func: &mut ir::Function, frontend: &mut FunctionBuilderContext) -> Slots {
    let (id, less, tail) = piece;
    let body = id.body(maker.p);
    let usual = &maker.facts.codes[&id];
    let quick = maker.facts.quick.get(&id);
    let known = quick.unwrap_or(usual);
    // (Cranelift keeps the places from the first one it sees, and the one just
    // before it would read as no place at all: `note` needs them all.)
    func.params.ensure_base_srcloc(SourceLoc::new(0));
    let mut b = FunctionBuilder::new(func, frontend);
    let start = b.create_block();
    b.append_block_params_for_function_params(start);
    b.switch_to_block(start);
    let given = b.block_params(start).to_vec();
    let args = given.len() - if tail { 3 } else { 1 };
    let mut slot = |size| b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, size, 3));
    let kept = tail.then(|| slot(8));
    let room = slot(16 * (1 + most(body)) as u32);
    let counts = counts::of(body, &known.vals);
    let frame = maker.facts.tasked.contains(&id).then(|| counts::frame(body, &known.vals, &counts));
    let frame = frame.map(|f| {
        let homes = slot(16 * f.places);
        (f, homes)
    });
    let homes = frame.as_ref().map(|f| f.1);
    let loops = known.loops(body);
    let own = loops.any().then(|| slot(8));
    if let Some(own) = own {
        let fp = b.ins().get_frame_pointer(I64);
        b.ins().stack_store(I64, fp, own, 0);
    }
    if let Some(kept) = kept {
        b.ins().stack_store(I64, given[args + 1], kept, 0);
    }
    let blocks: Vec<ir::Block> = body.blocks.iter().map(|_| b.create_block()).collect();
    let mut vals = vec![None; body.vals.len()];
    for (block, data) in blocks.iter().zip(&body.blocks) {
        for p in &data.params {
            let k = known.vals[p.0 as usize];
            let w: Vec<Value> = words(k).iter().map(|t| b.append_block_param(*block, *t)).collect();
            vals[p.0 as usize] = Some(held(k, &w));
        }
    }
    let first: Vec<BlockArg> = given[..args].iter().map(|v| BlockArg::from(*v)).collect();
    b.ins().jump(blocks[body.starts[less].0 as usize], &first);
    let mut reads = vec![0; body.vals.len()];
    let read = body.blocks.iter().flat_map(|b| b.insts.iter().flat_map(|i| i.op.reads()).chain(b.end.reads()));
    read.for_each(|v| reads[v.0 as usize] += 1);
    let mut code = Code {
        reads,
        counts,
        frame,
        during: NONE,
        left_there: NONE,
        kinds: &known.vals,
        known,
        at: Block(0),
        n: 0,
        copies: quick.map(|_| Copies::of(body, usual)),
        again: read_again(body, &known.vals, &loops),
        loops,
        rows: HashMap::new(),
        own,
        places: HashMap::new(),
        left: given[args],
        tail: kept.map(|k| (k, given[args + 2])),
        refs: HashMap::new(),
        maker,
        b,
        id,
        body,
        vals,
        blocks,
        room,
    };
    for block in reached(body, body.starts[less], known) {
        code.block(block);
    }
    code.second_copy();
    code.b.seal_all_blocks();
    let config = code.maker.m.target_config();
    code.b.finalize(config);
    Slots { kept, homes }
}

/// The code of a function used as a value: its row and the arguments become
/// the values that `to` receives, and `to` replaces it. `taken`: how many the
/// row has.
fn go_on(maker: &mut Maker, to: Piece, taken: usize, func: &mut ir::Function, frontend: &mut FunctionBuilderContext) {
    let (id, less, _) = to;
    let body = id.body(maker.p);
    let known = &maker.facts.codes[&id];
    let mut b = FunctionBuilder::new(func, frontend);
    let start = b.create_block();
    b.append_block_params_for_function_params(start);
    b.switch_to_block(start);
    let given = b.block_params(start).to_vec();
    let params = &body.block(body.starts[less]).params;
    let own = params.len() - taken;
    let room = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 0, 3));
    let f = maker.piece(to);
    let mut code = Code {
        reads: vec![],
        counts: vec![],
        frame: None,
        during: NONE,
        left_there: NONE,
        kinds: &known.vals,
        known,
        at: Block(0),
        n: 0,
        copies: None,
        again: HashMap::new(),
        loops: Loops::none(),
        rows: HashMap::new(),
        own: None,
        places: HashMap::new(),
        left: given[1 + 2 * own],
        tail: None,
        refs: HashMap::new(),
        maker,
        b,
        id,
        body,
        vals: vec![],
        blocks: vec![],
        room,
    };
    let kind = code.whole(abi::FUNCTION, taken);
    let mut values: Vec<Held> = given[1..].chunks(2).take(own).map(|w| Held::Any(w[0], w[1])).collect();
    for i in 0..taken {
        let at = code.int(i as i64);
        let x = code.part(given[0], at);
        code.share(&x);
        values.push(x);
    }
    // (Any row is freed in this way.)
    code.forget(&Held::List(kind, given[0]));
    let mut w = Vec::new();
    for (p, h) in params.iter().zip(&values) {
        w.extend(code.as_kind(h, known.vals[p.0 as usize]));
    }
    w.extend(&given[1 + 2 * own..]);
    let f = code.reference(f);
    code.b.ins().return_call(f, &w);
    code.b.seal_all_blocks();
    let config = code.maker.m.target_config();
    code.b.finalize(config);
}

/// The blocks that a call starting at `start` may run, those that surely run
/// before another one first.
fn reached(body: &Body, start: Block, known: &Known) -> Vec<Block> {
    let (mut seen, mut todo) = (HashSet::from([start]), vec![start]);
    while let Some(at) = todo.pop() {
        todo.extend(known.next(&body.block(at).end).into_iter().filter(|to| seen.insert(*to)));
    }
    let mut out = body.order();
    out.retain(|b| seen.contains(b));
    // (`order` gives b0 and what follows it first: here, after what leads to it.)
    let first = out.iter().position(|b| *b == start).expect("the start");
    out.rotate_left(first);
    out
}

/// The loops that read again and again a list of numbers or of Bools made
/// before: for each read, the first block of the loop.
fn read_again(body: &Body, kinds: &[Kind], loops: &Loops) -> HashMap<(Block, Val), Block> {
    let good = |v: &Val| matches!(kinds[v.0 as usize], Kind::List(of) if matches!(of.element(), Kind::Bool | Kind::Small(_) | Kind::Float));
    let blocks = || body.blocks.iter().enumerate().map(|(b, data)| (Block(b as u32), data));
    let mut out = HashMap::new();
    if !loops.any() {
        return out;
    }
    let mut made = HashMap::new();
    for (b, data) in blocks() {
        made.extend(data.params.iter().chain(data.insts.iter().map(|i| &i.out)).filter(|v| good(v)).map(|v| (*v, b)));
    }
    for (b, data) in blocks() {
        let through = if let End::Next { list, .. } = &data.end { Some(*list) } else { None };
        let indexed = data.insts.iter().filter_map(|i| if let Op::Index(x, _) = i.op { Some(x) } else { None });
        for v in indexed.chain(through) {
            if let Some(h) = made.get(&v).and_then(|made| loops.around(b, *made)) {
                out.insert((b, v), h);
            }
        }
    }
    out
}

/// The most values given at once to the runtime.
fn most(body: &Body) -> usize {
    let insts = body.blocks.iter().flat_map(|b| &b.insts).map(|i| match &i.op {
        Op::Change { path, .. } => path.len(),
        Op::Call(Callee::Native(_) | Callee::Val(_), vs) | Op::Text(vs) | Op::List(vs) | Op::Closure(_, vs) => vs.len(),
        Op::Record(fields) | Op::With(_, fields) => fields.len(),
        _ => 0,
    });
    let ends = body.blocks.iter().map(|b| match &b.end {
        End::TailCall { args, .. } => args.len(),
        _ => 1,
    });
    insts.chain(ends).max().unwrap_or(1)
}

impl Code<'_, '_, '_> {
    fn get(&mut self, v: Val) -> Held {
        let k = self.kinds[v.0 as usize];
        if !self.is_second() || k == Kind::Arguments {
            return self.vals[v.0 as usize].clone().expect("a value computed before");
        }
        let vars = self.vars(v);
        let w: Vec<Value> = vars.into_iter().map(|x| self.b.use_var(x)).collect();
        match k {
            Kind::Ctor => Held::Unit,
            Kind::Range(first) => Held::Range(Box::new(held(first.map_or(Kind::Any, Kind::Small), &w)), w[w.len() - 1]),
            k => held(k, &w),
        }
    }

    fn set(&mut self, v: Val, h: Held) {
        if self.is_second() {
            self.set_second(v, &h);
        } else {
            self.vals[v.0 as usize] = Some(h);
        }
    }

    // ----- a code made twice ----------------------------------------------

    fn is_second(&self) -> bool {
        self.copies.as_ref().is_some_and(|c| c.second)
    }

    fn is_first(&self) -> bool {
        self.copies.as_ref().is_some_and(|c| !c.second)
    }

    /// The words of a value of the second copy.
    fn vars(&mut self, v: Val) -> Vec<Variable> {
        let (copies, b) = (self.copies.as_mut().expect("a code made twice"), &mut self.b);
        let types = match copies.usual.vals[v.0 as usize] {
            Kind::Arguments | Kind::Ctor => vec![],
            Kind::Range(Some(_)) => vec![I64; 2],
            Kind::Range(None) => vec![I64; 3],
            k => words(k).to_vec(),
        };
        copies.vars.entry(v).or_insert_with(|| types.into_iter().map(|t| b.declare_var(t)).collect()).clone()
    }

    /// `v` is this, in the second copy.
    fn set_second(&mut self, v: Val, h: &Held) {
        let w = match (self.copies.as_ref().expect("a code made twice").usual.vals[v.0 as usize], h) {
            (Kind::Arguments | Kind::Ctor, _) => vec![],
            (Kind::Range(numbers), Held::Range(first, n)) => {
                let mut w = self.as_kind(first, numbers.map_or(Kind::Any, Kind::Small));
                w.push(*n);
                w
            }
            // (No value comes here: only the code must hold together.)
            (Kind::Never, Held::Range(..) | Held::Arguments(_)) => vec![self.int(0), self.int(0)],
            (k, h) => self.as_kind(h, k),
        };
        for (x, w) in self.vars(v).into_iter().zip(w) {
            self.b.def_var(x, w);
        }
    }

    /// From this block of the first copy, goes on in the second one, which does
    /// the instruction being made again.
    fn leave(&mut self, from: ir::Block) {
        self.b.switch_to_block(from);
        let (at, n, body) = ((self.at, self.n), self.n, self.body);
        let mut needed: Vec<Val> = self.copies.as_ref().expect("a code made twice").needed(body, self.at, n).into_iter().collect();
        needed.sort_unstable();
        for v in needed {
            let h = self.get(v);
            self.set_second(v, &h);
        }
        let (copies, b) = (self.copies.as_mut().expect("a code made twice"), &mut self.b);
        let to = *copies.leaves.entry(at).or_insert_with(|| b.create_block());
        self.b.ins().jump(to, &[]);
    }

    /// The code where the first copy leaves, and what follows it.
    fn second_copy(&mut self) {
        let body = self.body;
        let Some(copies) = &mut self.copies else { return };
        if copies.leaves.is_empty() {
            return;
        }
        copies.second = true;
        let known = copies.usual;
        let mut todo: Vec<Block> = copies.leaves.keys().map(|l| l.0).collect();
        let mut seen: HashSet<Block> = todo.iter().copied().collect();
        while let Some(at) = todo.pop() {
            todo.extend(known.next(&body.block(at).end).into_iter().filter(|to| seen.insert(*to)));
        }
        (self.known, self.kinds, self.counts) = (known, &known.vals, counts::of(body, &known.vals));
        // (What the first copy keeps for its loops is not known here.)
        self.again.clear();
        self.rows.clear();
        for i in body.blocks.iter().flat_map(|b| &b.insts) {
            if let (Op::List(vs), Kind::Arguments) = (&i.op, self.kinds[i.out.0 as usize]) {
                self.vals[i.out.0 as usize] = Some(Held::Arguments(vs.clone()));
            }
        }
        self.blocks = body.blocks.iter().map(|_| self.b.create_block()).collect();
        for at in body.order().into_iter().filter(|b| seen.contains(b)) {
            self.b.set_cold_block(self.blocks[at.0 as usize]);
            self.block(at);
        }
    }

    fn int(&mut self, n: i64) -> Value {
        self.b.ins().iconst(I64, n)
    }

    /// The two words of any value.
    fn any(&mut self, h: &Held) -> (Value, Value) {
        let (kind, bits) = match h {
            Held::Unit => (abi::UNIT, self.int(0)),
            Held::Bool(x) => (abi::BOOL, self.b.ins().uextend(I64, *x)),
            Held::Small(x) => (abi::INT, *x),
            Held::Float(x) => (abi::FLOAT, self.b.ins().bitcast(I64, MemFlagsData::new(), *x)),
            Held::Any(k, x) | Held::List(k, x) => return (*k, *x),
            Held::Range(..) | Held::Arguments(_) => unreachable!("refused before"),
        };
        (self.int(kind), bits)
    }

    /// The words of `h` where a value of the kind `k` is wanted.
    fn as_kind(&mut self, h: &Held, k: Kind) -> Vec<Value> {
        match (h, k) {
            (_, Kind::Unit) => vec![],
            (Held::Bool(x), Kind::Bool) | (Held::Small(x), Kind::Small(_)) | (Held::Float(x), Kind::Float) => vec![*x],
            (_, Kind::Any | Kind::List(_) | Kind::Never) => {
                let (kind, bits) = self.any(h);
                vec![kind, bits]
            }
            // The kind is certain, or this code never runs.
            (h, k) => {
                let bits = self.any(h).1;
                vec![self.narrow(bits, k)]
            }
        }
    }

    /// The bits of a value known to be a `Bool`, `Small` or `Float`.
    fn narrow(&mut self, bits: Value, k: Kind) -> Value {
        match k {
            Kind::Bool => self.b.ins().ireduce(I8, bits),
            Kind::Float => self.b.ins().bitcast(F64, MemFlagsData::new(), bits),
            _ => bits,
        }
    }

    fn call(&mut self, f: FuncId, args: &[Value]) -> Vec<Value> {
        let f = self.reference(f);
        let call = self.b.ins().call(f, args);
        self.b.inst_results(call).to_vec()
    }

    fn reference(&mut self, f: FuncId) -> ir::FuncRef {
        let (maker, b) = (&mut *self.maker, &mut self.b);
        *self.refs.entry(f).or_insert_with(|| maker.m.declare_func_in_func(f, b.func))
    }

    fn runtime(&mut self, name: &str, args: &[Value]) -> Vec<Value> {
        self.call(self.maker.runtime[name], args)
    }

    /// The runtime stops the program there.
    fn stops(&mut self, name: &str, args: &[Value]) {
        self.runtime(name, args);
        self.b.ins().trap(TrapCode::unwrap_user(1));
    }

    fn cold(&mut self) -> ir::Block {
        let block = self.b.create_block();
        self.b.set_cold_block(block);
        block
    }

    // ----- places ---------------------------------------------------------

    /// The number of a place where something may fail. `last`: a call that
    /// replaces its function.
    fn site(&mut self, (at, extra): (Span, Span), last: bool) -> u32 {
        let (function, hidden) = match self.body.def.as_ref() {
            Some(def) => {
                let inside = |s: Span| s.file == at.file && s.start <= at.start && at.end <= s.end;
                // The guard runs while the function chooses its definition.
                let choosing = def.clauses.iter().any(|c| c.guard.as_ref().is_some_and(|g| inside(g.span)));
                let function = abi::Function {
                    name: def.name.map(|n| n.name().to_string()).unwrap_or_default(),
                    clauses: def.clauses.iter().map(|c| place(c.span)).collect(),
                };
                (index(&mut self.maker.info.functions, function), last || choosing)
            }
            None => (NONE, false),
        };
        let site = Site { at: place(at), extra: place(extra), function, file: self.id.module() as u32, hidden, held: self.during };
        self.maker.site(site)
    }

    /// The three words that say where the runtime is called.
    fn here(&mut self, site: u32) -> [Value; 3] {
        let site = self.int(site.into());
        let fp = match self.own {
            Some(own) => self.b.ins().stack_load(I64, I64, own, 0),
            None => self.b.ins().get_frame_pointer(I64),
        };
        let kept = match self.tail {
            Some((slot, _)) => {
                let kept = self.b.ins().stack_load(I64, I32, slot, 0);
                self.b.ins().uextend(I64, kept)
            }
            None => self.int(NONE.into()),
        };
        [site, fp, kept]
    }

    // ----- counts ---------------------------------------------------------

    /// One more owner of this value.
    fn share(&mut self, h: &Held) {
        match h {
            Held::Any(kind, bits) => {
                let (yes, after) = (self.cold(), self.b.create_block());
                let counted = self.b.ins().icmp_imm_u(IntCC::UnsignedGreaterThanOrEqual, *kind, abi::OBJECT);
                self.b.ins().brif(counted, yes, &[], after, &[]);
                self.b.switch_to_block(yes);
                self.runtime("rythme_dup", &[*kind, *bits]);
                self.b.ins().jump(after, &[]);
                self.b.switch_to_block(after);
            }
            Held::List(_, bits) => {
                let count = self.b.ins().load(I64, MemFlagsData::trusted(), *bits, abi::OWNERS);
                let count = self.b.ins().iadd_imm_s(count, 1);
                self.b.ins().store(MemFlagsData::trusted(), count, *bits, abi::OWNERS);
            }
            _ => {}
        }
    }

    fn dup(&mut self, v: Val) {
        if self.frame.as_ref().is_some_and(|f| f.0.fixed[v.0 as usize]) {
            self.home(v);
        }
        match self.get(v) {
            h @ (Held::Any(..) | Held::List(..)) => self.share(&h),
            Held::Range(first, n) => {
                let Held::Any(kind, bits) = *first else { return };
                if self.frame.is_none() {
                    return self.share(&first);
                }
                self.vals[v.0 as usize] = Some(Held::Any(kind, bits));
                self.dup(v);
                self.vals[v.0 as usize] = Some(Held::Range(first, n));
            }
            _ => {}
        }
    }

    fn drop(&mut self, v: Val) {
        let held = self.get(v);
        self.forget(&held);
    }

    fn forget(&mut self, h: &Held) {
        match h {
            Held::Any(kind, bits) => free(&mut self.b, &mut self.maker.m, self.maker.runtime["rythme_drop"], *kind, *bits),
            Held::List(kind, bits) => {
                let (last, more, after) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
                let count = self.b.ins().load(I64, MemFlagsData::trusted(), *bits, abi::OWNERS);
                let one = self.b.ins().icmp_imm_s(IntCC::Equal, count, 1);
                self.b.ins().brif(one, last, &[], more, &[]);
                self.b.switch_to_block(more);
                let count = self.b.ins().iadd_imm_s(count, -1);
                self.b.ins().store(MemFlagsData::trusted(), count, *bits, abi::OWNERS);
                self.b.ins().jump(after, &[]);
                self.b.switch_to_block(last);
                self.runtime("rythme_drop", &[*kind, *bits]);
                self.b.ins().jump(after, &[]);
                self.b.switch_to_block(after);
            }
            Held::Range(first, _) => self.forget(first),
            _ => {}
        }
    }

    // ----- tasks ----------------------------------------------------------

    /// Puts a value in its place of the frame, when it has one, for the
    /// runtime to find it when the task stops.
    fn home(&mut self, v: Val) {
        let Some((frame, slot)) = &self.frame else { return };
        let (Some(home), slot) = (frame.homes[v.0 as usize], *slot) else { return };
        let (kind, bits) = match self.get(v) {
            Held::Range(first, _) => self.any(&first),
            h => self.any(&h),
        };
        self.b.ins().stack_store(I64, kind, slot, 16 * home as i32);
        self.b.ins().stack_store(I64, bits, slot, 16 * home as i32 + 8);
    }

    /// What the frame holds at the instruction `n` of the block `b`: 0 for its
    /// start, one after its last instruction for its end.
    fn held_at(&mut self, b: usize, n: usize) {
        let Some((frame, _)) = &self.frame else { return };
        let helds = &mut self.maker.info.helds;
        let mut note = |vs: &[Val]| {
            if vs.is_empty() {
                return NONE;
            }
            helds.push(vs.iter().map(|v| frame.homes[v.0 as usize].expect("a place")).collect());
            helds.len() as u32 - 1
        };
        (self.during, self.left_there) = (note(&frame.held[b][n]), note(&frame.left[b][n]));
    }

    /// Runs `f` as if the frame held this.
    fn holding<T>(&mut self, held: u32, f: impl FnOnce(&mut Self) -> T) -> T {
        let during = std::mem::replace(&mut self.during, held);
        let r = f(self);
        self.during = during;
        r
    }

    /// Stops when the task is asked to.
    fn may_stop(&mut self, spans: (Span, Span)) {
        if self.frame.is_none() {
            return;
        }
        let at = self.address(self.maker.stop);
        let at = self.b.ins().load(I64, MemFlagsData::trusted(), at, 0);
        // (Read each time: another thread writes it.)
        let stop = self.b.ins().atomic_load(I8, MemFlagsData::trusted(), at);
        let (yes, no) = (self.cold(), self.b.create_block());
        self.b.ins().brif(stop, yes, &[], no, &[]);
        self.b.switch_to_block(yes);
        let site = self.site(spans, false);
        let here = self.here(site);
        self.stops("rythme_stopped", &here);
        self.b.switch_to_block(no);
    }

    // ----- blocks ---------------------------------------------------------

    fn block(&mut self, at: Block) {
        let i = at.0 as usize;
        self.at = at;
        self.b.switch_to_block(self.blocks[i]);
        let (data, plan) = (self.body.block(at), std::mem::take(&mut self.counts[i]));
        data.params.iter().for_each(|v| self.home(*v));
        plan.start.iter().for_each(|v| self.drop(*v));
        self.held_at(i, 0);
        if self.body.starts.contains(&at) && self.maker.facts.endless.contains(&self.id) {
            let span = self.body.def.as_ref().map(|d| d.span).unwrap_or_default();
            self.may_stop((span, span));
        }
        // A question whose answer is only for the `if` at the end.
        let last = match (&data.end, data.insts.last()) {
            (End::If(v, ..), Some(i)) if i.out == *v && question(&i.op) && self.reads[v.0 as usize] == 1 => Some(()),
            _ => None,
        };
        let count = data.insts.len() - last.map_or(0, |()| 1);
        for (n, (inst, change)) in data.insts.iter().zip(&plan.insts).take(count).enumerate() {
            self.n = n;
            if self.is_second() {
                if let Some(here) = self.copies.as_ref().and_then(|c| c.leaves.get(&(at, n)).copied()) {
                    self.b.ins().jump(here, &[]);
                    self.b.switch_to_block(here);
                }
            }
            change.dup.iter().for_each(|v| self.dup(*v));
            self.held_at(i, n + 1);
            // (Only its own cases that call the runtime free what an operator
            // reads: in the others, nothing is counted.)
            let own = matches!(inst.op, Op::Binary(..) | Op::Unary(..) | Op::Test(..));
            let (after, now): (Vec<Val>, Vec<Val>) = change.drop.iter().partition(|v| !own || **v == inst.out);
            self.release(&inst.op, inst.out, data.insts.get(n + 1).map(|i| &i.op));
            let held = match own {
                true => self.compute(&inst.op, inst.out, inst.span, &now, None).expect("an answer"),
                false => {
                    let held = self.op(&inst.op, inst.out, inst.span);
                    self.fit(held, self.kinds[inst.out.0 as usize])
                }
            };
            self.set(inst.out, held);
            if !self.frame.as_ref().is_some_and(|f| f.0.fixed[inst.out.0 as usize]) {
                self.home(inst.out);
            }
            after.iter().for_each(|v| self.drop(*v));
        }
        if last.is_none() {
            self.held_at(i, data.insts.len() + 1);
        }
        match &data.end {
            End::If(v, yes, no, span) => {
                let ways = (self.b.create_block(), self.b.create_block());
                let before = self.vals[v.0 as usize].clone();
                if last.is_some() {
                    let (inst, change) = (&data.insts[count], &plan.insts[count]);
                    change.dup.iter().for_each(|v| self.dup(*v));
                    self.held_at(i, count + 1);
                    self.compute(&inst.op, inst.out, inst.span, &change.drop, Some(ways));
                    self.vals[v.0 as usize] = Some(Held::Unit);
                } else {
                    let c = self.condition(*v, (*span, *span));
                    self.b.ins().brif(c, ways.0, &[], ways.1, &[]);
                    if !self.is_second() {
                        self.vals[v.0 as usize] = Some(Held::Bool(c));
                    }
                }
                let runs = self.known.ways(*v);
                let ways = [(ways.0, runs.0), (ways.1, runs.1)];
                for ((way, runs), (goto, change)) in ways.into_iter().zip([yes, no].into_iter().zip(&plan.jumps)) {
                    self.b.switch_to_block(way);
                    if runs {
                        self.jump(goto, change, &[]);
                    } else {
                        // (No value goes that way: its block has no code.)
                        self.b.ins().trap(TrapCode::unwrap_user(1));
                    }
                }
                // (Another block may read it without coming through here.)
                self.vals[v.0 as usize] = before;
            }
            End::Goto(goto) => self.jump(goto, &plan.jumps[0], &[]),
            End::Next { list, at, body, done } if self.kinds[list.0 as usize] == Kind::Any => {
                self.next_of_any(*list, *at, (body, &plan.jumps[0]), (done, &plan.jumps[1]));
            }
            End::Next { list, at, body, done } => {
                let (of, row) = (self.of(*list), self.row(*list));
                let (list, Held::Small(at)) = (self.get(*list), self.get(*at)) else { unreachable!("a position") };
                let n = match &list {
                    Held::Range(_, n) => *n,
                    list => {
                        let (kind, _) = self.any(list);
                        self.length(kind)
                    }
                };
                let (more, over) = (self.b.create_block(), self.b.create_block());
                let inside = self.b.ins().icmp(IntCC::SignedLessThan, at, n);
                self.b.ins().brif(inside, more, &[], over, &[]);
                self.b.switch_to_block(over);
                self.jump(done, &plan.jumps[1], &[]);
                self.b.switch_to_block(more);
                let x = match &list {
                    Held::Range(first, _) => self.number(first, at),
                    _ if row.is_some() => self.element_there(row.expect("its row"), at, of),
                    list => {
                        let (kind, bits) = self.any(list);
                        self.element(kind, bits, at, of)
                    }
                };
                let next = self.b.ins().iadd_imm_s(at, 1);
                self.jump(body, &plan.jumps[0], &[x, Held::Small(next)]);
            }
            End::Return(v) => {
                plan.end.dup.iter().for_each(|v| self.dup(*v));
                let held = self.get(*v);
                self.give(&held);
            }
            End::TailCall { f, args, test, span } => {
                plan.end.dup.iter().for_each(|v| self.dup(*v));
                let site = self.site((*span, *span), true);
                self.tail_call(f, args, *test, site, &plan.end.drop);
            }
            End::Fail(why, v, span) => {
                let mut number = 0;
                let (why, name, args) = match (why, self.get(*v)) {
                    (Why::NoClause, Held::Arguments(args)) => (abi::NO_CLAUSE, None, args),
                    (Why::Rule(name), Held::Arguments(args)) => {
                        number = self.maker.p.ctor[name] as u32;
                        (abi::RULE, None, args)
                    }
                    (Why::Rule(_), _) => unreachable!("the fields"),
                    (Why::Broken(PromiseKind::Requires), _) => (abi::REQUIRES, None, vec![*v]),
                    (Why::Broken(PromiseKind::Ensures), _) => (abi::ENSURES, None, vec![*v]),
                    (Why::Broken(PromiseKind::Invariant), _) => (abi::INVARIANT, None, vec![*v]),
                    (Why::NoCase, _) => (abi::NO_CASE, None, vec![*v]),
                    (Why::NoField(k), _) => (abi::NO_FIELD, Some(k), vec![*v]),
                    (Why::NoMethod(k), _) => (abi::NO_METHOD, Some(k), vec![*v]),
                    (Why::NotWrapped, _) => (abi::NOT_WRAPPED, None, vec![*v]),
                    (Why::Outside, _) => (abi::OUTSIDE, None, vec![*v]),
                    (Why::NoMatch | Why::NoClause, _) => (abi::NO_MATCH, None, vec![*v]),
                };
                let name = name.map_or(number, |k| self.field_name(*k));
                // (No definition was chosen: not among the calls in progress.)
                let last = self.maker.p.loops[self.id.module()].last.contains(&(self.id.at(), *v));
                let site = self.site((*span, *span), last || matches!(why, abi::NO_CLAUSE | abi::REQUIRES));
                let from = self.pass(&args);
                let (why, name, n) = (self.int(why), self.int(name.into()), self.int(args.len() as i64));
                let [site, fp, kept] = self.here(site);
                self.stops("rythme_fail", &[why, name, site, fp, kept, from, n]);
            }
        }
        self.counts[i] = plan;
    }

    /// The next turn of a `for` through a list, or through a channel.
    fn next_of_any(&mut self, list: Val, at: Val, body: (&Goto, &counts::Change), done: (&Goto, &counts::Change)) {
        let (h, Held::Small(at)) = (self.get(list), self.get(at)) else { unreachable!("a position") };
        let (kind, bits) = self.any(&h);
        let (lists, channel, over) = (self.b.create_block(), self.cold(), self.b.create_block());
        let inside = self.b.create_block();
        let words = [self.b.append_block_param(inside, I64), self.b.append_block_param(inside, I64)];
        let is = self.is_list(&h);
        self.b.ins().brif(is, lists, &[], channel, &[]);
        self.b.switch_to_block(channel);
        let made = self.body.blocks.iter().flat_map(|b| &b.insts).find(|i| i.out == list);
        let site = self.site(made.map(|i| i.span).unwrap_or_default(), false);
        let to = self.b.ins().stack_addr(I64, self.room, 0);
        let [site, fp, kept] = self.here(site);
        let more = self.runtime("rythme_next", &[to, site, fp, kept, kind, bits])[0];
        let x = self.taken();
        let (xk, xb) = self.any(&x);
        self.b.ins().brif(more, inside, &[xk.into(), xb.into()], over, &[]);
        self.b.switch_to_block(lists);
        let more = self.b.create_block();
        let n = self.length(kind);
        let good = self.b.ins().icmp(IntCC::SignedLessThan, at, n);
        self.b.ins().brif(good, more, &[], over, &[]);
        self.b.switch_to_block(more);
        let x = self.element(kind, bits, at, Kind::Any);
        let (xk, xb) = self.any(&x);
        self.b.ins().jump(inside, &[xk.into(), xb.into()]);
        self.b.switch_to_block(over);
        self.jump(done.0, done.1, &[]);
        self.b.switch_to_block(inside);
        let next = self.b.ins().iadd_imm_s(at, 1);
        self.jump(body.0, body.1, &[Held::Any(words[0], words[1]), Held::Small(next)]);
    }

    fn jump(&mut self, g: &Goto, change: &counts::Change, given: &[Held]) {
        change.dup.iter().for_each(|v| self.dup(*v));
        let params = &self.body.block(g.to).params;
        if self.is_second() {
            let all: Vec<Held> = given.iter().cloned().chain(g.args.iter().map(|a| self.get(*a))).collect();
            change.drop.iter().for_each(|v| self.drop(*v));
            params.iter().zip(&all).for_each(|(p, h)| self.set_second(*p, h));
            self.b.ins().jump(self.blocks[g.to.0 as usize], &[]);
            return;
        }
        let mut args = Vec::new();
        let all: Vec<Held> = given.iter().cloned().chain(g.args.iter().map(|a| self.get(*a))).collect();
        for (p, h) in params.iter().zip(&all) {
            args.extend(self.as_kind(h, self.kinds[p.0 as usize]).into_iter().map(BlockArg::from));
        }
        change.drop.iter().for_each(|v| self.drop(*v));
        self.enter(g.to);
        self.b.ins().jump(self.blocks[g.to.0 as usize], &args);
    }

    // ----- lists ----------------------------------------------------------
    //
    // (`abi.rs` says how a list is made.)

    fn length(&mut self, kind: Value) -> Value {
        self.b.ins().ushr_imm_u(kind, 32)
    }

    fn is_list(&mut self, h: &Held) -> Value {
        match h {
            Held::List(..) => self.b.ins().iconst(I8, 1),
            Held::Any(kind, _) => {
                let tag = self.b.ins().band_imm_u(*kind, 0xFF);
                self.b.ins().icmp_imm_s(IntCC::Equal, tag, abi::LIST)
            }
            _ => self.b.ins().iconst(I8, 0),
        }
    }

    /// The part `i` of a record, of a value of a `type` or of a function, which
    /// has it, and still owns it.
    fn part(&mut self, bits: Value, i: Value) -> Held {
        let at = self.part_at(bits, i);
        self.wide(at, abi::ELEMENTS)
    }

    fn part_at(&mut self, bits: Value, i: Value) -> Value {
        let i = self.b.ins().ishl_imm_u(i, 4);
        self.b.ins().iadd(bits, i)
    }

    /// The two words at this address.
    fn wide(&mut self, at: Value, offset: i32) -> Held {
        let kind = self.b.ins().load(I64, MemFlagsData::trusted(), at, offset);
        let bits = self.b.ins().load(I64, MemFlagsData::trusted(), at, offset + 8);
        Held::Any(kind, bits)
    }

    /// The bounds of a value in this block, when it surely is a small number.
    fn bounds(&self, v: Val) -> Option<Bounds> {
        if let Kind::Small(s) = self.known.there(self.at, v) {
            Some(s)
        } else {
            None
        }
    }

    /// Is this surely a whole number, 0 or more?
    fn is_positive(&self, v: Val) -> bool {
        self.bounds(v).is_some_and(|s| s.lo >= 0)
    }

    /// What an element of this list surely is.
    fn of(&self, list: Val) -> Kind {
        if let Kind::List(of) = self.kinds[list.0 as usize] {
            of.element()
        } else {
            Of::ANY.element()
        }
    }

    /// The kind of the elements of a compact list, 0 for the others.
    fn layout(&mut self, bits: Value) -> Value {
        self.b.ins().uload32(MemFlagsData::trusted(), bits, abi::LAYOUT)
    }

    fn data(&mut self, bits: Value) -> Value {
        self.b.ins().load(I64, MemFlagsData::trusted(), bits, abi::DATA)
    }

    /// The place `i` of a list in its row.
    fn in_row(&mut self, kind: Value, i: Value) -> Value {
        let start = self.start(kind);
        self.b.ins().iadd(start, i)
    }

    /// Where the list starts in its row.
    fn start(&mut self, kind: Value) -> Value {
        let start = self.b.ins().ushr_imm_u(kind, 8);
        self.b.ins().band_imm_u(start, 0x00FF_FFFF)
    }

    /// The address of the place `i` of a row whose values take `1 << size` bytes.
    fn there(&mut self, data: Value, i: Value, size: i64) -> Value {
        let i = if size == 0 { i } else { self.b.ins().ishl_imm_u(i, size) };
        self.b.ins().iadd(data, i)
    }

    /// The element `i` of a list, which has it, with one more owner. `k`: what
    /// it surely is.
    fn element(&mut self, kind: Value, bits: Value, i: Value, k: Kind) -> Held {
        let trusted = MemFlagsData::trusted();
        if let Kind::Bool | Kind::Small(_) | Kind::Float = k {
            return self.plain_element(kind, bits, i, k);
        }
        let (wide, compact, after) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
        let words = [self.b.append_block_param(after, I64), self.b.append_block_param(after, I64)];
        let i = self.in_row(kind, i);
        let (data, layout) = (self.data(bits), self.layout(bits));
        self.b.ins().brif(layout, compact, &[], wide, &[]);
        self.b.switch_to_block(wide);
        let at = self.there(data, i, 4);
        let x = self.wide(at, 0);
        self.share(&x);
        let (xk, xb) = self.any(&x);
        self.b.ins().jump(after, &[xk.into(), xb.into()]);
        self.b.switch_to_block(compact);
        let (byte, word) = (self.b.create_block(), self.b.create_block());
        let is_byte = self.b.ins().icmp_imm_u(IntCC::Equal, layout, abi::BOOL);
        self.b.ins().brif(is_byte, byte, &[], word, &[]);
        self.b.switch_to_block(byte);
        let at = self.there(data, i, 0);
        let x = self.b.ins().uload8(I64, trusted, at, 0);
        self.b.ins().jump(after, &[layout.into(), x.into()]);
        self.b.switch_to_block(word);
        let at = self.there(data, i, 3);
        let x = self.b.ins().load(I64, trusted, at, 0);
        self.b.ins().jump(after, &[layout.into(), x.into()]);
        self.b.switch_to_block(after);
        Held::Any(words[0], words[1])
    }

    /// The same for a Bool or a number: a compact row has nothing else.
    fn plain_element(&mut self, kind: Value, bits: Value, i: Value, k: Kind) -> Held {
        let trusted = MemFlagsData::trusted();
        let t = words(k)[0];
        let (wide, compact, after) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
        let word = self.b.append_block_param(after, t);
        let i = self.in_row(kind, i);
        let (data, layout) = (self.data(bits), self.layout(bits));
        self.b.ins().brif(layout, compact, &[], wide, &[]);
        for (block, size, offset) in [(wide, 4, 8), (compact, if t == I8 { 0 } else { 3 }, 0)] {
            self.b.switch_to_block(block);
            let at = self.there(data, i, size);
            // (A Bool is 0 or 1: its first byte is enough.)
            let x = self.b.ins().load(t, trusted, at, offset);
            self.b.ins().jump(after, &[x.into()]);
        }
        self.b.switch_to_block(after);
        held(k, &[word])
    }

    /// Finds where the elements of the lists that this loop reads are, once for
    /// all its turns. (They stay there as long as something holds the list:
    /// its row only moves when nothing else does, and one that becomes wide
    /// leaves its numbers where they were.)
    fn enter(&mut self, first: Block) {
        if !self.loops.entered(self.at, first) {
            return;
        }
        let mut lists: Vec<Val> = self.again.iter().filter(|(_, h)| **h == first).map(|((_, v), _)| *v).collect();
        lists.sort_unstable();
        lists.dedup();
        for v in lists {
            let h = self.get(v);
            let (kind, bits) = self.any(&h);
            let size = if words(self.of(v))[0] == I8 { 1 } else { 8 };
            let (data, layout, start) = (self.data(bits), self.layout(bits), self.start(kind));
            let is_wide = self.b.ins().icmp_imm_u(IntCC::Equal, layout, 0);
            let (wide, compact) = (self.int(16), self.int(size));
            let step = self.b.ins().select(is_wide, wide, compact);
            let start = self.b.ins().imul(start, step);
            // (The bits of a value come after its kind.)
            let is_wide = self.b.ins().uextend(I64, is_wide);
            let after = self.b.ins().ishl_imm_u(is_wide, 3);
            let at = self.b.ins().iadd(data, start);
            let at = self.b.ins().iadd(at, after);
            let b = &mut self.b;
            let row = *self.rows.entry((first, v)).or_insert_with(|| (b.declare_var(I64), b.declare_var(I64)));
            self.b.def_var(row.0, at);
            self.b.def_var(row.1, step);
        }
    }

    /// The row of this list, when a loop around knows it.
    fn row(&mut self, v: Val) -> Option<(Value, Value)> {
        let first = *self.again.get(&(self.at, v))?;
        let (at, step) = *self.rows.get(&(first, v))?;
        Some((self.b.use_var(at), self.b.use_var(step)))
    }

    /// The element `i` of such a list, which has it.
    fn element_there(&mut self, (first, step): (Value, Value), i: Value, k: Kind) -> Held {
        let far = self.b.ins().imul(i, step);
        let at = self.b.ins().iadd(first, far);
        let x = self.b.ins().load(words(k)[0], MemFlagsData::trusted(), at, 0);
        held(k, &[x])
    }

    /// Writes `x` at the place `i` of a compact row, when it is of this kind;
    /// otherwise goes to `slow`.
    fn put(&mut self, data: Value, layout: Value, i: Value, x: &Held, slow: ir::Block) {
        let trusted = MemFlagsData::trusted();
        let (kind, bits) = self.any(x);
        let same = self.b.ins().icmp(IntCC::Equal, kind, layout);
        self.when(same, slow);
        let size = match x {
            Held::Bool(_) => 0,
            Held::Any(..) => {
                let (byte, word, after) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
                let is_byte = self.b.ins().icmp_imm_u(IntCC::Equal, layout, abi::BOOL);
                self.b.ins().brif(is_byte, byte, &[], word, &[]);
                for (block, size) in [(byte, 0), (word, 3)] {
                    self.b.switch_to_block(block);
                    let at = self.there(data, i, size);
                    match size {
                        0 => self.b.ins().istore8(trusted, bits, at, 0),
                        _ => self.b.ins().store(trusted, bits, at, 0),
                    };
                    self.b.ins().jump(after, &[]);
                }
                return self.b.switch_to_block(after);
            }
            _ => 3,
        };
        let at = self.there(data, i, size);
        match size {
            0 => self.b.ins().istore8(trusted, bits, at, 0),
            _ => self.b.ins().store(trusted, bits, at, 0),
        };
    }

    /// Goes on when `x` is a list, `i` a whole number and a position in it,
    /// which it gives, from 0; to `slow` in the other cases.
    /// `sure`: `i` is never negative.
    fn position(&mut self, x: &Held, i: &Held, sure: bool, slow: ir::Block) -> Value {
        let (list, whole) = (self.is_list(x), self.all(&[i], abi::INT));
        let ((kind, _), (_, i)) = (self.any(x), self.any(i));
        let known = self.b.ins().band(list, whole);
        self.when(known, slow);
        let n = self.length(kind);
        let mut i = i;
        if !sure {
            // (-1 is the last one.)
            let negative = self.b.ins().sshr_imm_u(i, 63);
            let more = self.b.ins().band(negative, n);
            i = self.b.ins().iadd(i, more);
        }
        let inside = self.b.ins().icmp(IntCC::UnsignedLessThan, i, n);
        self.when(inside, slow);
        i
    }

    /// The part `i` of a list or of a value of a `type`, which has it.
    fn part_of_any(&mut self, x: Val, kind: Value, bits: Value, i: u32) -> Held {
        let i = self.int(i.into());
        let asked = self.known.asked.values().filter(|(y, _)| *y == x);
        let (lists, others): (Vec<&Test>, Vec<&Test>) = asked.map(|a| &a.1).partition(|t| matches!(t, Test::List { .. }));
        if others.is_empty() {
            return self.element(kind, bits, i, Kind::Any);
        }
        let of_type = |c: &mut Self| {
            let x = c.part(bits, i);
            c.share(&x);
            x
        };
        if lists.is_empty() {
            return of_type(self);
        }
        let (list, other, after) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
        let words = [self.b.append_block_param(after, I64), self.b.append_block_param(after, I64)];
        let is = self.is_list(&Held::Any(kind, bits));
        self.b.ins().brif(is, list, &[], other, &[]);
        self.b.switch_to_block(list);
        let x = self.element(kind, bits, i, Kind::Any);
        let (xk, xb) = self.any(&x);
        self.b.ins().jump(after, &[xk.into(), xb.into()]);
        self.b.switch_to_block(other);
        let x = of_type(self);
        let (xk, xb) = self.any(&x);
        self.b.ins().jump(after, &[xk.into(), xb.into()]);
        self.b.switch_to_block(after);
        Held::Any(words[0], words[1])
    }

    fn when(&mut self, good: Value, slow: ir::Block) {
        let yes = self.b.create_block();
        self.b.ins().brif(good, yes, &[], slow, &[]);
        self.b.switch_to_block(yes);
    }

    /// `x` can be written after a list, in its row: gives the first word of the
    /// longer list. Goes to `slow` when it cannot.
    fn grown(&mut self, kind: Value, bits: Value, x: &Held, limit: bool, slow: ir::Block) -> Value {
        let load = |c: &mut Self, at| c.b.ins().load(I64, MemFlagsData::trusted(), bits, at);
        let n = self.length(kind);
        let end = self.in_row(kind, n);
        let (used, cap) = (load(self, abi::USED), load(self, abi::ROOM));
        let (last, room) = (self.b.ins().icmp(IntCC::Equal, end, used), self.b.ins().icmp(IntCC::UnsignedLessThan, used, cap));
        let mut good = self.b.ins().band(last, room);
        if limit {
            let short = self.b.ins().icmp_imm_u(IntCC::UnsignedLessThan, n, MAX_LIST as i64);
            good = self.b.ins().band(good, short);
        }
        if matches!(x, Held::List(..) | Held::Any(..)) {
            // (It could hold this very row, when the row is shared: a list, or
            // what is made of values, like a record.)
            let (xk, _) = self.any(x);
            let tag = self.tag(xk);
            let made = self.b.ins().icmp_imm_u(IntCC::UnsignedGreaterThanOrEqual, tag, abi::LIST);
            let owners = load(self, abi::OWNERS);
            let alone = self.b.ins().icmp_imm_s(IntCC::Equal, owners, 1);
            let plain = self.b.ins().bxor_imm_u(made, 1);
            let safe = self.b.ins().bor(plain, alone);
            good = self.b.ins().band(good, safe);
        }
        self.when(good, slow);
        let (wide, compact, after) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
        let (data, layout) = (self.data(bits), self.layout(bits));
        self.b.ins().brif(layout, compact, &[], wide, &[]);
        self.b.switch_to_block(wide);
        let at = self.there(data, used, 4);
        let (xk, xb) = self.any(x);
        self.b.ins().store(MemFlagsData::trusted(), xk, at, 0);
        self.b.ins().store(MemFlagsData::trusted(), xb, at, 8);
        self.b.ins().jump(after, &[]);
        self.b.switch_to_block(compact);
        self.put(data, layout, used, x, slow);
        self.b.ins().jump(after, &[]);
        self.b.switch_to_block(after);
        let used = self.b.ins().iadd_imm_s(used, 1);
        self.b.ins().store(MemFlagsData::trusted(), used, bits, abi::USED);
        self.b.ins().iadd_imm_s(kind, 1 << 32)
    }

    /// `l + [x y]`: the second list is never made.
    fn extend(&mut self, l: Val, added: Val, spans: (Span, Span), drop: &[Val], to: &mut Answer) {
        let Held::Arguments(vs) = self.get(added) else { unreachable!("a list that is not made") };
        let h = self.get(l);
        let (kind, bits) = self.any(&h);
        // (Read for the last time: its owner becomes the one of the result.)
        let last = drop.contains(&l);
        let slow = self.slow(to);
        if let [x] = vs[..] {
            if matches!(h, Held::List(..) | Held::Any(..)) {
                let list = self.is_list(&h);
                self.when(list, slow);
                let x = self.get(x);
                let new = self.grown(kind, bits, &x, true, slow);
                let new = Held::List(new, bits);
                if !last {
                    self.share(&new);
                }
                self.answer(to, new);
                self.b.switch_to_block(slow);
            } else {
                self.b.ins().jump(slow, &[]);
                self.b.switch_to_block(slow);
            }
        } else {
            self.b.ins().jump(slow, &[]);
            self.b.switch_to_block(slow);
        }
        let from = self.pass(&vs);
        let site = self.site(spans, false);
        let out = self.b.ins().stack_addr(I64, self.room, 0);
        let (n, last) = (self.int(vs.len() as i64), self.int(last.into()));
        let [site, fp, kept] = self.here(site);
        self.runtime("rythme_extend", &[out, last, site, fp, kept, kind, bits, from, n]);
        let Held::Any(kind, bits) = self.taken() else { unreachable!("any value") };
        self.received(kind, bits, to);
    }

    /// `l` followed by `x`, both taken over; the other cases are for the runtime.
    fn append(&mut self, l: Val, x: Val, limit: bool, other: impl FnOnce(&mut Self) -> Held) -> Held {
        let (l, x) = (self.get(l), self.get(x));
        let (slow, after) = (self.cold(), self.b.create_block());
        let words = [self.b.append_block_param(after, I64), self.b.append_block_param(after, I64)];
        let list = self.is_list(&l);
        self.when(list, slow);
        let (kind, bits) = self.any(&l);
        let new = self.grown(kind, bits, &x, limit, slow);
        self.b.ins().jump(after, &[new.into(), bits.into()]);
        self.b.switch_to_block(slow);
        let r = other(self);
        let (rk, rb) = self.any(&r);
        self.b.ins().jump(after, &[rk.into(), rb.into()]);
        self.b.switch_to_block(after);
        Held::Any(words[0], words[1])
    }

    /// `x[i]`.
    fn index(&mut self, x: Val, i: Val, spans: (Span, Span)) -> Held {
        let of = match self.of(x) {
            k @ (Kind::Bool | Kind::Small(_) | Kind::Float) => k,
            _ => Kind::Any,
        };
        let (sure, row) = (self.is_positive(i), self.row(x));
        let (x, i) = (self.get(x), self.get(i));
        let (slow, after) = (self.cold(), self.b.create_block());
        let w: Vec<Value> = words(of).iter().map(|t| self.b.append_block_param(after, *t)).collect();
        // (Before the two ways: both read them.)
        let (kind, bits) = self.any(&x);
        let at = self.position(&x, &i, sure, slow);
        let found = match row {
            Some(row) => self.element_there(row, at, of),
            None => self.element(kind, bits, at, of),
        };
        let found: Vec<BlockArg> = self.as_kind(&found, of).into_iter().map(BlockArg::from).collect();
        self.b.ins().jump(after, &found);
        self.b.switch_to_block(slow);
        let (ik, ib) = self.any(&i);
        let site = self.site(spans, false);
        let to = self.b.ins().stack_addr(I64, self.room, 0);
        let [site, fp, kept] = self.here(site);
        self.runtime("rythme_index", &[to, site, fp, kept, kind, bits, ik, ib]);
        let r = self.taken();
        let r: Vec<BlockArg> = self.as_kind(&r, of).into_iter().map(BlockArg::from).collect();
        self.b.ins().jump(after, &r);
        self.b.switch_to_block(after);
        held(of, &w)
    }

    /// `xs[i] = v`, `grid[y][x] += v`: gives the new value of the name.
    fn change(&mut self, op: &Op, out: Val, spans: (Span, Span)) -> Held {
        let Op::Change { from, path, op, value } = op else { unreachable!("a change") };
        let mut steps = Vec::new();
        for s in path {
            steps.push(match s {
                Step::Index(_, at, whole) => abi::Step::Index(place(*at), place(*whole)),
                Step::Field(name, at) => abi::Step::Field(self.field_name(*name), place(*at)),
            });
        }
        // (Everywhere else in the list, too: its elements have no room for more.)
        let small = op.is_some() && matches!(kinds::inside(self.kinds[out.0 as usize], path.len()), Kind::Small(_));
        let operator = op.map_or(NONE, |(op, _)| operator(op));
        let at = op.map_or(Span::default(), |(_, at)| at);
        let change = abi::Change { op: operator, at: place(at), steps, small };
        let change = index(&mut self.maker.info.changes, change);
        let (from, value) = (self.get(*from), self.get(*value));
        let ((fk, fb), (vk, vb)) = (self.any(&from), self.any(&value));
        let (slow, after) = (self.cold(), self.b.create_block());
        let words = [self.b.append_block_param(after, I64), self.b.append_block_param(after, I64)];
        if self.change_there(&from, path, op.map(|o| o.0), &value, slow) {
            self.b.ins().jump(after, &[fk.into(), fb.into()]);
        } else {
            self.b.ins().jump(slow, &[]);
        }
        self.b.switch_to_block(slow);
        let indices: Vec<Val> = path.iter().filter_map(|s| if let Step::Index(i, ..) = s { Some(*i) } else { None }).collect();
        let indices = self.pass(&indices);
        let site = self.site(spans, false);
        let to = self.b.ins().stack_addr(I64, self.room, 0);
        let change = self.int(change.into());
        let [site, fp, kept] = self.here(site);
        self.runtime("rythme_change", &[to, change, site, fp, kept, fk, fb, vk, vb, indices]);
        let r = self.taken();
        let (rk, rb) = self.any(&r);
        self.b.ins().jump(after, &[rk.into(), rb.into()]);
        self.b.switch_to_block(after);
        Held::Any(words[0], words[1])
    }

    /// The usual change: every list and record of the way has one owner, the
    /// positions and the fields are in them, and an operator has two numbers of the same kind. Goes to
    /// `slow`, before any change, in the other cases; `false`: always.
    fn change_there(&mut self, from: &Held, steps: &[Step<Val>], op: Option<BinOp>, value: &Held, slow: ir::Block) -> bool {
        if !matches!(op, None | Some(BinOp::Add | BinOp::Sub | BinOp::Mul)) || !matches!(from, Held::Any(..) | Held::List(..)) {
            return false;
        }
        let trusted = MemFlagsData::trusted();
        let (mut kind, mut bits) = self.any(from);
        let (last, way) = steps.split_last().expect("at least one step");
        for step in way {
            let Some(i) = self.step(kind, bits, step, slow) else { return false };
            let at = match step {
                Step::Index(..) => {
                    let layout = self.layout(bits);
                    self.unless(layout, slow);
                    let (i, data) = (self.in_row(kind, i), self.data(bits));
                    self.there(data, i, 4)
                }
                Step::Field(..) => {
                    let at = self.part_at(bits, i);
                    self.b.ins().iadd_imm_s(at, i64::from(abi::ELEMENTS))
                }
            };
            let x = self.wide(at, 0);
            (kind, bits) = self.any(&x);
        }
        let Some(i) = self.step(kind, bits, last, slow) else { return false };
        let done = self.b.create_block();
        // The place in a compact list: its kind, its address, its row.
        let mut compact = None;
        let at = match last {
            Step::Index(..) => {
                let (i, data, layout) = (self.in_row(kind, i), self.data(bits), self.layout(bits));
                let (yes, no) = (self.b.create_block(), self.b.create_block());
                self.b.ins().brif(layout, yes, &[], no, &[]);
                self.b.switch_to_block(no);
                compact = Some((yes, layout, data, i));
                self.there(data, i, 4)
            }
            Step::Field(..) => {
                let at = self.part_at(bits, i);
                self.b.ins().iadd_imm_s(at, i64::from(abi::ELEMENTS))
            }
        };
        let old = self.wide(at, 0);
        let Some(op) = op else {
            let (kind, bits) = self.any(value);
            self.b.ins().store(trusted, kind, at, 0);
            self.b.ins().store(trusted, bits, at, 8);
            self.forget(&old);
            self.b.ins().jump(done, &[]);
            if let Some((yes, layout, data, i)) = compact {
                self.b.switch_to_block(yes);
                self.put(data, layout, i, value, slow);
                self.b.ins().jump(done, &[]);
            }
            self.b.switch_to_block(done);
            return true;
        };
        // (The kind stays the same: only the second word changes.)
        let (mut ok, mut ob) = self.any(&old);
        let mut at = self.b.ins().iadd_imm_s(at, 8);
        if let Some((yes, layout, data, i)) = compact {
            let both = self.b.create_block();
            self.b.ins().jump(both, &[ok.into(), ob.into(), at.into()]);
            [ok, ob, at] = [0; 3].map(|_| self.b.append_block_param(both, I64));
            self.b.switch_to_block(yes);
            let byte = self.b.ins().icmp_imm_u(IntCC::Equal, layout, abi::BOOL);
            self.unless(byte, slow);
            let there = self.there(data, i, 3);
            let x = self.b.ins().load(I64, trusted, there, 0);
            self.b.ins().jump(both, &[layout.into(), x.into(), there.into()]);
            self.b.switch_to_block(both);
        }
        let store = |c: &mut Self, h: &Held| {
            let bits = c.any(h).1;
            c.b.ins().store(trusted, bits, at, 0);
        };
        let old = Held::Any(ok, ob);
        let mut other = slow;
        if matches!(value, Held::Any(..) | Held::Small(_)) {
            if matches!(value, Held::Any(..)) {
                other = self.b.create_block();
            }
            let both = self.all(&[&old, value], abi::INT);
            self.when(both, other);
            let y = self.any(value).1;
            let (r, over) = self.checked(op, ob, y);
            self.unless(over, slow);
            store(self, &Held::Small(r));
            self.b.ins().jump(done, &[]);
            if other != slow {
                self.b.switch_to_block(other);
            }
        }
        if matches!(value, Held::Any(..) | Held::Float(_)) {
            let both = self.all(&[&old, value], abi::FLOAT);
            self.when(both, slow);
            let (x, y) = (self.float(&old), self.float(value));
            let r = match op {
                BinOp::Add => self.b.ins().fadd(x, y),
                BinOp::Sub => self.b.ins().fsub(x, y),
                _ => self.b.ins().fmul(x, y),
            };
            store(self, &Held::Float(r));
            self.b.ins().jump(done, &[]);
        } else if !matches!(value, Held::Small(_)) {
            self.b.ins().jump(slow, &[]);
        }
        self.b.switch_to_block(done);
        true
    }

    /// A step of a change: the position in this value, that nothing else holds;
    /// `slow` in the other cases, `None`: always.
    fn step(&mut self, kind: Value, bits: Value, step: &Step<Val>, slow: ir::Block) -> Option<Value> {
        let i = match step {
            Step::Index(i, ..) => {
                let sure = self.is_positive(*i);
                let i = self.get(*i);
                if !matches!(i, Held::Any(..) | Held::Small(_)) {
                    return None;
                }
                self.position(&Held::Any(kind, bits), &i, sure, slow)
            }
            Step::Field(name, _) => {
                let i = self.find(&Held::Any(kind, bits), *name, false);
                let there = self.b.ins().icmp_imm_s(IntCC::SignedGreaterThanOrEqual, i, 0);
                self.when(there, slow);
                i
            }
        };
        let owners = self.b.ins().load(I64, MemFlagsData::trusted(), bits, abi::OWNERS);
        let alone = self.b.ins().icmp_imm_s(IntCC::Equal, owners, 1);
        self.when(alone, slow);
        Some(i)
    }

    /// `xs[i] = v` outside of any function: the name of the program gives its
    /// value away before it receives the new one, so that a list that only
    /// this name holds changes where it is.
    fn release(&mut self, op: &Op, out: Val, next: Option<&Op>) {
        let from = match op {
            Op::Change { from, .. } => *from,
            Op::Call(f @ Callee::Native(_), args) if counts::takes(f) => args[0],
            _ => return,
        };
        let Some(Op::SetGlobal(g, v)) = next else { return };
        if *v != out {
            return;
        }
        let (at, offset) = self.global_at(self.name(*g));
        let after = |f: &Callee, args: &[Val]| {
            let Callee::Native(n) = f else { return false };
            matches!(at_place(*n).name, "update" | "update_at") && self.updates(*n, args).is_empty()
        };
        if matches!(op, Op::Call(f, args) if after(f, args)) {
            // (After the function that they call, which may look at the name.)
            let name = self.b.ins().iadd_imm_s(at, i64::from(offset));
            self.runtime("rythme_after", &[name]);
            return;
        }
        let from = self.get(from);
        let (kind, bits) = self.any(&from);
        let now = [0, 8].map(|n| self.b.ins().load(I64, MemFlagsData::trusted(), at, offset + n));
        let (same, after) = (self.b.create_block(), self.b.create_block());
        // (The other values have nothing to change.)
        let tag = self.tag(kind);
        let made = self.b.ins().icmp_imm_u(IntCC::UnsignedGreaterThanOrEqual, tag, abi::LIST);
        let (a, b) = (self.b.ins().icmp(IntCC::Equal, now[0], kind), self.b.ins().icmp(IntCC::Equal, now[1], bits));
        let both = self.b.ins().band(a, b);
        let both = self.b.ins().band(both, made);
        self.b.ins().brif(both, same, &[], after, &[]);
        self.b.switch_to_block(same);
        let unit = self.int(abi::UNIT);
        self.b.ins().store(MemFlagsData::trusted(), unit, at, offset);
        self.forget(&Held::Any(kind, bits));
        self.b.ins().jump(after, &[]);
        self.b.switch_to_block(after);
    }

    /// The number of a range at the position `at`.
    fn number(&mut self, first: &Held, at: Value) -> Held {
        let (kind, bits) = match first {
            Held::Any(kind, bits) => (*kind, *bits),
            first => {
                let first = self.any(first).1;
                return Held::Small(self.b.ins().iadd(first, at));
            }
        };
        let (large, after) = (self.cold(), self.b.create_block());
        let (k, x) = (self.b.append_block_param(after, I64), self.b.append_block_param(after, I64));
        let object = self.b.ins().icmp_imm_s(IntCC::Equal, kind, abi::OBJECT);
        // (A range may start with a small number and end with large ones.)
        let (sum, over) = self.b.ins().sadd_overflow(bits, at);
        let large_one = self.b.ins().bor(object, over);
        self.b.ins().brif(large_one, large, &[], after, &[kind.into(), sum.into()]);
        self.b.switch_to_block(large);
        let site = self.site(Default::default(), false);
        let r = self.binary_call(BinOp::Add, first, &Held::Small(at), site);
        self.b.ins().jump(after, &[r.0.into(), r.1.into()]);
        self.b.switch_to_block(after);
        Held::Any(k, x)
    }

    /// The value as true or false, or E005.
    fn condition(&mut self, v: Val, spans: (Span, Span)) -> Value {
        let h = self.get(v);
        if let Held::Bool(c) = h {
            return c;
        }
        let site = self.site(spans, false);
        self.truth(&h, site)
    }

    fn truth(&mut self, h: &Held, site: u32) -> Value {
        let (kind, bits) = match h {
            Held::Bool(c) => return *c,
            h => self.any(h),
        };
        let (bad, good) = (self.cold(), self.b.create_block());
        let ok = self.b.ins().icmp_imm_s(IntCC::Equal, kind, abi::BOOL);
        self.b.ins().brif(ok, good, &[], bad, &[]);
        self.b.switch_to_block(bad);
        let [site, fp, kept] = self.here(site);
        self.stops("rythme_condition", &[site, fp, kept, kind, bits]);
        self.b.switch_to_block(good);
        self.b.ins().ireduce(I8, bits)
    }

    /// Ends the function with this value.
    fn give(&mut self, h: &Held) {
        if let (Some((_, wants)), false) = (self.tail, matches!(h, Held::Bool(_))) {
            // `a or f(x)`: what `f` gives in the end must be a Bool.
            let (check, bad, good) = (self.b.create_block(), self.cold(), self.b.create_block());
            let free = self.b.ins().icmp_imm_s(IntCC::Equal, wants, i64::from(NONE as i32));
            self.b.ins().brif(free, good, &[], check, &[]);
            self.b.switch_to_block(check);
            let (kind, bits) = self.any(h);
            let ok = self.b.ins().icmp_imm_s(IntCC::Equal, kind, abi::BOOL);
            self.b.ins().brif(ok, good, &[], bad, &[]);
            self.b.switch_to_block(bad);
            let [_, fp, kept] = self.here(NONE);
            let wants = self.b.ins().uextend(I64, wants);
            self.stops("rythme_condition", &[wants, fp, kept, kind, bits]);
            self.b.switch_to_block(good);
        }
        let w = self.as_kind(h, self.known.gives);
        self.b.ins().return_(&w);
    }

    fn tail_call(&mut self, f: &Callee, args: &[Val], test: bool, site: u32, drop: &[Val]) {
        let Callee::Fn(f) = f else {
            // A function of the language, a constructor: it gives its value,
            // then this one ends.
            let r = match f {
                Callee::Val(f) => {
                    let last = self.last_words(test, site);
                    self.call_value(*f, args, site, Some(last))
                }
                f => self.native(f, args, site),
            };
            drop.iter().for_each(|v| self.drop(*v));
            if test {
                let c = self.truth(&r, site);
                return self.give(&Held::Bool(c));
            }
            return self.give(&r);
        };
        let last = |c: &mut Self, to: Id| {
            let piece = c.maker.called(to, args.len(), true);
            let mut w = c.arguments(piece, args);
            w.push(c.left);
            w.extend(c.last_words(test, site));
            let f = c.maker.piece(piece);
            let f = c.reference(f);
            c.b.ins().return_call(f, &w);
        };
        match self.which(*f, args) {
            Which::One(to) => last(self, to),
            Which::Two(general, small) => {
                let (yes, no) = self.if_small(general, args);
                self.b.switch_to_block(yes);
                last(self, small);
                self.b.switch_to_block(no);
                last(self, general);
            }
        }
    }

    /// The code that this call runs.
    fn which(&self, f: FnId, args: &[Val]) -> Which {
        let kinds: Vec<Kind> = args.iter().map(|a| self.known.there(self.at, *a)).collect();
        self.maker.facts.which(self.id, f, &kinds)
    }

    /// Two blocks: the first one when the arguments that `Id::Small` wants so
    /// are whole numbers of 64 bits.
    fn if_small(&mut self, general: Id, args: &[Val]) -> (ir::Block, ir::Block) {
        let (yes, no) = (self.b.create_block(), self.b.create_block());
        let facts = self.maker.facts;
        let mut all: Option<Value> = None;
        for a in facts.small[&general].iter().filter_map(|i| args.get(*i)) {
            if let Held::Any(kind, _) = self.get(*a) {
                let small = self.b.ins().icmp_imm_s(IntCC::Equal, kind, abi::INT);
                all = Some(all.map_or(small, |all| self.b.ins().band(all, small)));
            }
        }
        let all = all.expect("an argument of any kind");
        self.b.ins().brif(all, yes, &[], no, &[]);
        (yes, no)
    }

    /// Calls this function of the program; its value.
    fn call_of(&mut self, to: Id, args: &[Val], out: Val, spans: (Span, Span), last: bool) -> Held {
        let gives = self.maker.facts.codes[&to].gives;
        let Some((plan, given)) = self.in_place(to, args) else {
            assert!(!self.is_first() || gives != Kind::Any || !inline::plain(self.kinds[out.0 as usize]), "see `Finder::call`");
            return self.usual_call(to, args, spans, last);
        };
        let bail = self.cold();
        let r = self.written(&plan, given, &[], bail);
        if self.is_first() && gives == Kind::Any && self.kinds[out.0 as usize] != Kind::Any {
            // (See `Finder::call`.)
            let good = self.b.current_block().expect("a block");
            self.leave(bail);
            self.b.switch_to_block(good);
            return r;
        }
        let after = self.b.create_block();
        let w: Vec<Value> = words(gives).iter().map(|t| self.b.append_block_param(after, *t)).collect();
        let r: Vec<BlockArg> = self.as_kind(&r, gives).into_iter().map(BlockArg::from).collect();
        self.b.ins().jump(after, &r);
        self.b.switch_to_block(bail);
        let r = self.usual_call(to, args, spans, last);
        let r: Vec<BlockArg> = self.as_kind(&r, gives).into_iter().map(BlockArg::from).collect();
        self.b.ins().jump(after, &r);
        self.b.switch_to_block(after);
        held(gives, &w)
    }

    /// How to write this call here, and its arguments, when it is possible.
    fn in_place(&mut self, to: Id, args: &[Val]) -> Option<(Plan, Vec<Held>)> {
        let facts = self.maker.facts;
        let body = to.body(self.maker.p);
        let params = &body.block(facts::start(body, args.len())).params;
        let mut kinds = Vec::new();
        for (p, a) in params.iter().zip(args) {
            let k = match self.kinds[a.0 as usize] {
                Kind::Any => facts.codes[&to].vals[p.0 as usize],
                k => k,
            };
            kinds.push(k);
        }
        let plan = inline::plan(self.maker.p, to, &kinds)?;
        let given = args.iter().zip(kinds).map(|(a, k)| {
            let h = self.get(*a);
            self.surely(&h, k)
        });
        Some((plan, given.collect()))
    }

    /// The code of a small function, here; it goes to `bail` when the usual
    /// call must do the work.
    /// `captures`: what a function given as a value holds.
    fn written(&mut self, plan: &Plan, given: Vec<Held>, captures: &[Held], bail: ir::Block) -> Held {
        let body = plan.id.body(self.maker.p);
        let mut vals: HashMap<Val, Held> = body.block(plan.start).params.iter().copied().zip(given).collect();
        let after = self.b.create_block();
        let result: Vec<Value> = words(plan.gives).iter().map(|t| self.b.append_block_param(after, *t)).collect();
        let mut blocks: HashMap<Block, ir::Block> = HashMap::new();
        for at in &plan.order {
            if *at != plan.start {
                // (Nothing goes to the others.)
                let Some(block) = blocks.get(at) else { continue };
                self.b.switch_to_block(*block);
            }
            for i in &body.block(*at).insts {
                let Some(kind) = plan.kinds.get(&i.out).copied() else { continue };
                let mut to = Answer { kind, ways: None, after: None, slow: Some(bail) };
                match &i.op {
                    Op::Const(c) => {
                        vals.insert(i.out, self.constant(c));
                        continue;
                    }
                    Op::Captured(n) => {
                        vals.insert(i.out, captures[*n as usize].clone());
                        continue;
                    }
                    Op::Binary(op, a, b) => {
                        let (x, y) = (vals[a].clone(), vals[b].clone());
                        if let (Held::Small(x), Held::Small(y)) = (&x, &y) {
                            let bounds = |v: &Val| match plan.kinds[v] {
                                Kind::Small(s) => (s.lo, s.hi),
                                _ => (i64::MIN, i64::MAX),
                            };
                            match (op, kind) {
                                (BinOp::Add | BinOp::Sub | BinOp::Mul, Kind::Small(s)) if s != Bounds::ALL => {
                                    self.small(*op, *x, *y, s, i.span, &mut to);
                                }
                                _ => self.ints(*op, *x, *y, bounds(a).0 >= 0, bounds(b), &mut to),
                            }
                        } else {
                            let (x, y) = (self.float(&x), self.float(&y));
                            self.floats(*op, x, y, &mut to);
                        }
                    }
                    Op::Unary(_, x) => {
                        let r = match vals[x].clone() {
                            Held::Bool(x) => Held::Bool(self.b.ins().bxor_imm_u(x, 1)),
                            Held::Float(x) => Held::Float(self.b.ins().fneg(x)),
                            h => {
                                let (zero, x) = (self.int(0), self.any(&h).1);
                                let (r, over) = self.b.ins().ssub_overflow(zero, x);
                                self.unless(over, bail);
                                Held::Small(r)
                            }
                        };
                        vals.insert(i.out, r);
                        continue;
                    }
                    Op::Test(x, t) => {
                        let r = match (vals[x].clone(), t) {
                            (Held::Bool(x), Test::Same(Const::Bool(b))) => self.b.ins().icmp_imm_u(IntCC::Equal, x, i64::from(*b)),
                            (Held::Small(x), Test::Same(Const::Int(n))) => self.b.ins().icmp_imm_s(IntCC::Equal, x, *n),
                            _ => unreachable!("not in place"),
                        };
                        vals.insert(i.out, Held::Bool(r));
                        continue;
                    }
                    Op::Call(_, args) => {
                        let given = args.iter().map(|a| vals[a].clone()).collect();
                        let r = self.written(&plan.calls[&i.out], given, &[], bail);
                        vals.insert(i.out, r);
                        continue;
                    }
                    _ => unreachable!("not in place"),
                }
                let (next, w) = to.after.expect("an answer");
                self.b.switch_to_block(next);
                vals.insert(i.out, held(kind, &w));
            }
            let mut goes = |c: &mut Self, g: &Goto| {
                let params = &body.block(g.to).params;
                let to = *blocks.entry(g.to).or_insert_with(|| {
                    let to = c.b.create_block();
                    for p in params {
                        let w: Vec<Value> = words(plan.kinds[p]).iter().map(|t| c.b.append_block_param(to, *t)).collect();
                        vals.insert(*p, held(plan.kinds[p], &w));
                    }
                    to
                });
                let given: Vec<BlockArg> =
                    params.iter().zip(&g.args).flat_map(|(p, a)| c.as_kind(&vals[a].clone(), plan.kinds[p])).map(BlockArg::from).collect();
                (to, given)
            };
            let gives = match &body.block(*at).end {
                End::Goto(g) => {
                    let (to, given) = goes(self, g);
                    self.b.ins().jump(to, &given);
                    continue;
                }
                End::If(v, yes, no, _) => {
                    let ((yes, given), (no, others)) = (goes(self, yes), goes(self, no));
                    let Held::Bool(c) = vals[v] else { unreachable!("a Bool") };
                    self.b.ins().brif(c, yes, &given, no, &others);
                    continue;
                }
                End::Return(v) => vals[v].clone(),
                End::TailCall { args, .. } => {
                    let given = args.iter().map(|a| vals[a].clone()).collect();
                    self.written(&plan.last[at], given, &[], bail)
                }
                _ => {
                    self.b.ins().jump(bail, &[]);
                    continue;
                }
            };
            let w: Vec<BlockArg> = self.as_kind(&gives, plan.gives).into_iter().map(BlockArg::from).collect();
            self.b.ins().jump(after, &w);
        }
        self.b.switch_to_block(after);
        held(plan.gives, &result)
    }

    /// A call of a function of the program, by the machine.
    fn usual_call(&mut self, to: Id, args: &[Val], spans: (Span, Span), last: bool) -> Held {
        let piece = self.maker.called(to, args.len(), false);
        let mut w = self.arguments(piece, args);
        w.push(self.b.ins().iadd_imm_s(self.left, -1));
        let f = self.maker.piece(piece);
        let site = self.holding(self.left_there, |c| c.site(spans, last));
        // (The runtime finds the site from the address of return.)
        self.b.set_srcloc(SourceLoc::new(site));
        let r = self.call(f, &w);
        self.b.set_srcloc(SourceLoc::default());
        held(self.maker.facts.codes[&to].gives, &r)
    }

    /// What a call in tail position also gives: its site, and the one that
    /// wants a Bool.
    fn last_words(&mut self, test: bool, site: u32) -> [Value; 2] {
        // (Its frame is gone when something reads it.)
        let site = self.maker.site(Site { held: NONE, ..self.maker.info.sites[site as usize].clone() });
        let site = self.b.ins().iconst(I32, i64::from(site as i32));
        let wants = match (test, self.tail) {
            (true, _) => site,
            (false, Some((_, wants))) => wants,
            (false, None) => self.b.ins().iconst(I32, i64::from(NONE as i32)),
        };
        [site, wants]
    }

    /// The words of the arguments of a function of the program.
    fn arguments(&mut self, (to, less, _): Piece, args: &[Val]) -> Vec<Value> {
        let (p, facts) = (self.maker.p, self.maker.facts);
        let params = &to.body(p).block(to.body(p).starts[less]).params;
        let kinds = &facts.codes[&to].vals;
        let mut out = Vec::new();
        for (p, a) in params.iter().zip(args) {
            let h = self.get(*a);
            out.extend(self.as_kind(&h, kinds[p.0 as usize]));
        }
        out
    }

    // ----- instructions ---------------------------------------------------

    fn op(&mut self, op: &Op, out: Val, spans: (Span, Span)) -> Held {
        match op {
            Op::Const(c) => self.constant(c),
            Op::Global(g, sure) => {
                let name = self.name(*g);
                match self.maker.p.modules[self.id.module()].globals[g.0 as usize].is {
                    Is::Fn(f) => {
                        let n = self.maker.facts.number(Id::Fn(self.id.module(), f));
                        return self.function(abi::Constant::Function(n));
                    }
                    Is::Native(n) => return self.function(abi::Constant::Native(at_place(n.at).name.into())),
                    Is::Value => {}
                }
                let Some(ctor) = self.maker.p.ctor.get(&name) else { return self.global(name, *sure, spans) };
                if self.kinds[out.0 as usize] == Kind::Ctor {
                    // (Only its calls read it.)
                    return Held::Unit;
                }
                if !self.maker.p.ctors[*ctor].fields.is_empty() {
                    return self.function(abi::Constant::Ctor(*ctor as u32));
                }
                let c = index(&mut self.maker.info.constants, abi::Constant::Variant(*ctor as u32));
                let at = self.address(self.maker.constants);
                let bits = self.b.ins().load(I64, MemFlagsData::trusted(), at, 16 * c as i32 + 8);
                let h = Held::Any(self.whole(abi::VARIANT, 0), bits);
                self.share(&h);
                h
            }
            Op::Defined(g) if self.maker.p.ctor.contains_key(&self.name(*g)) => Held::Bool(self.b.ins().iconst(I8, 1)),
            Op::Defined(g) => {
                let at = self.global_at(self.name(*g));
                let kind = self.b.ins().load(I64, MemFlagsData::trusted(), at.0, at.1);
                Held::Bool(self.b.ins().icmp_imm_s(IntCC::NotEqual, kind, abi::NOTHING))
            }
            Op::SetGlobal(g, v) => {
                let name = self.name(*g);
                let (at, offset) = self.global_at(name);
                let h = self.get(*v);
                let (kind, bits) = self.any(&h);
                let old = self.maker.facts.global[&name].counted().then(|| {
                    let load = |b: &mut FunctionBuilder, n| b.ins().load(I64, MemFlagsData::trusted(), at, offset + n);
                    (load(&mut self.b, 0), load(&mut self.b, 8))
                });
                self.b.ins().store(MemFlagsData::trusted(), kind, at, offset);
                self.b.ins().store(MemFlagsData::trusted(), bits, at, offset + 8);
                old.into_iter().for_each(|(kind, bits)| self.forget(&Held::Any(kind, bits)));
                Held::Unit
            }
            Op::Range(a, b) => {
                let site = self.site(spans, false);
                let (a, b) = (self.get(*a), self.get(*b));
                let ((ak, ab), (bk, bb)) = (self.any(&a), self.any(&b));
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                let [site, fp, kept] = self.here(site);
                if self.kinds[out.0 as usize].is_list() {
                    self.runtime("rythme_numbers", &[to, site, fp, kept, ak, ab, bk, bb]);
                    return self.taken_list();
                }
                let n = self.runtime("rythme_range", &[to, site, fp, kept, ak, ab, bk, bb])[0];
                let first = match self.kinds[out.0 as usize] {
                    // (Nothing reads it when there are none.)
                    Kind::Range(Some(_)) => Held::Small(self.b.ins().stack_load(I64, I64, self.room, 8)),
                    _ => self.taken(),
                };
                Held::Range(Box::new(first), n)
            }
            Op::Items(x, names) => {
                let h = self.get(*x);
                if let (Held::Range(..) | Held::List(..), 1) = (&h, names) {
                    return h;
                }
                let site = self.site(spans, false);
                let (kind, bits) = self.any(&h);
                let (slow, after) = (self.cold(), self.b.create_block());
                let words = [self.b.append_block_param(after, I64), self.b.append_block_param(after, I64)];
                if *names == 1 {
                    let list = self.is_list(&h);
                    self.b.ins().brif(list, after, &[kind.into(), bits.into()], slow, &[]);
                } else {
                    self.b.ins().jump(slow, &[]);
                }
                self.b.switch_to_block(slow);
                let names = self.int(i64::from(*names));
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                let [site, fp, kept] = self.here(site);
                self.runtime("rythme_items", &[to, names, site, fp, kept, kind, bits]);
                let r = self.taken();
                let (rk, rb) = self.any(&r);
                self.b.ins().jump(after, &[rk.into(), rb.into()]);
                self.b.switch_to_block(after);
                match self.kinds[out.0 as usize] {
                    // (It may be a channel.)
                    Kind::Any => Held::Any(words[0], words[1]),
                    _ => Held::List(words[0], words[1]),
                }
            }
            Op::List(vs) if self.kinds[out.0 as usize] == Kind::Arguments => Held::Arguments(vs.clone()),
            Op::List(vs) => {
                let from = self.pass(vs);
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                let n = self.int(vs.len() as i64);
                self.runtime("rythme_list", &[to, from, n]);
                self.taken_list()
            }
            Op::Append(l, x, Spread::One) => {
                let r = self.append(*l, *x, false, |c| {
                    let (l, x) = (c.get(*l), c.get(*x));
                    let ((lk, lb), (xk, xb)) = (c.any(&l), c.any(&x));
                    let to = c.b.ins().stack_addr(I64, c.room, 0);
                    c.runtime("rythme_append", &[to, lk, lb, xk, xb]);
                    c.taken()
                });
                self.surely(&r, Kind::LIST)
            }
            Op::Append(l, x, Spread::All) => {
                let (l, x) = (self.get(*l), self.get(*x));
                let ((lk, lb), (xk, xb)) = (self.any(&l), self.any(&x));
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                let site = self.site(spans, false);
                let [site, fp, kept] = self.here(site);
                self.runtime("rythme_spread", &[to, site, fp, kept, lk, lb, xk, xb]);
                self.taken_list()
            }
            Op::Sized(l) => {
                let h = self.get(*l);
                let (kind, bits) = self.any(&h);
                let bad = self.cold();
                let n = self.length(kind);
                let good = self.b.ins().icmp_imm_u(IntCC::UnsignedLessThanOrEqual, n, MAX_LIST as i64);
                self.when(good, bad);
                let yes = self.b.current_block().expect("a block");
                self.b.switch_to_block(bad);
                let site = self.site(spans, false);
                let [site, fp, kept] = self.here(site);
                self.stops("rythme_sized", &[site, fp, kept, kind]);
                self.b.switch_to_block(yes);
                Held::List(kind, bits)
            }
            Op::Index(x, i) => self.index(*x, *i, spans),
            Op::Part(x, i) => match self.get(*x) {
                Held::List(kind, bits) => {
                    let (i, of) = (self.int((*i).into()), self.of(*x));
                    self.element(kind, bits, i, of)
                }
                Held::Any(kind, bits) => self.part_of_any(*x, kind, bits, *i),
                // (No test lets this code run.)
                _ => Held::Any(self.int(abi::UNIT), self.int(0)),
            },
            Op::Rest(x, i) => {
                let h = self.get(*x);
                let (kind, bits) = self.any(&h);
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                let i = self.int((*i).into());
                self.runtime("rythme_rest", &[to, kind, bits, i]);
                self.taken_as(self.kinds[out.0 as usize])
            }
            Op::Change { .. } => {
                let r = self.change(op, out, spans);
                self.surely(&r, self.kinds[out.0 as usize])
            }
            Op::Text(vs) => {
                let site = self.site(spans, false);
                let from = self.pass(vs);
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                let n = self.int(vs.len() as i64);
                let [site, fp, kept] = self.here(site);
                self.runtime("rythme_text", &[to, site, fp, kept, from, n]);
                self.taken()
            }
            Op::Call(f, args) => {
                let (loops, here) = (&self.maker.p.loops[self.id.module()], (self.id.at(), out));
                let (last, wrong) = (loops.last.contains(&here), loops.errors.get(&here).copied());
                let site = self.site(spans, last);
                if let Some(wrong) = wrong {
                    let r = self.wrong(f, args, wrong, site);
                    return self.surely(&r, self.kinds[out.0 as usize]);
                }
                self.enough(site);
                let Callee::Fn(g) = f else { return self.native(f, args, site) };
                let (general, small) = match self.which(*g, args) {
                    Which::One(to) => return self.call_of(to, args, out, spans, last),
                    Which::Two(general, small) => (general, small),
                };
                let (yes, no) = self.if_small(general, args);
                let (after, k) = (self.b.create_block(), self.kinds[out.0 as usize]);
                let w: Vec<Value> = words(k).iter().map(|t| self.b.append_block_param(after, *t)).collect();
                for (block, to) in [(yes, small), (no, general)] {
                    self.b.switch_to_block(block);
                    let r = self.call_of(to, args, out, spans, last);
                    let r: Vec<BlockArg> = self.as_kind(&r, k).into_iter().map(BlockArg::from).collect();
                    self.b.ins().jump(after, &r);
                }
                self.b.switch_to_block(after);
                held(k, &w)
            }
            Op::Turn => {
                self.may_stop(spans);
                Held::Unit
            }
            Op::Closure(f, vs) => {
                let number = self.maker.facts.number(Id::Fn(self.id.module(), *f));
                // (Only called: nothing sees that it is the same each time.)
                if vs.is_empty() && self.reads[out.0 as usize] == 1 && self.is_for_update(out) {
                    return self.function(abi::Constant::Function(number));
                }
                let (from, number, n) = (self.pass(vs), self.int(number.into()), self.int(vs.len() as i64));
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                self.runtime("rythme_function", &[to, number, from, n]);
                let Held::Any(_, bits) = self.taken() else { unreachable!("any value") };
                Held::Any(self.whole(abi::FUNCTION, vs.len()), bits)
            }
            Op::Record(fields) => {
                let vs: Vec<Val> = fields.iter().map(|f| f.1).collect();
                let (from, shape) = (self.pass(&vs), self.shape(fields));
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                self.runtime("rythme_record", &[to, shape, from]);
                let Held::Any(_, bits) = self.taken() else { unreachable!("any value") };
                Held::Any(self.whole(abi::RECORD, vs.len()), bits)
            }
            Op::With(r, fields) => {
                let vs: Vec<Val> = fields.iter().map(|f| f.1).collect();
                let (from, shape) = (self.pass(&vs), self.shape(fields));
                let h = self.get(*r);
                let (kind, bits) = self.any(&h);
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                self.runtime("rythme_with", &[to, shape, kind, bits, from]);
                self.taken()
            }
            Op::Merge(a, b) => {
                let (a, b) = (self.get(*a), self.get(*b));
                let ((ak, ab), (bk, bb)) = (self.any(&a), self.any(&b));
                let site = self.site(spans, false);
                let to = self.b.ins().stack_addr(I64, self.room, 0);
                let [site, fp, kept] = self.here(site);
                self.runtime("rythme_merge", &[to, site, fp, kept, ak, ab, bk, bb]);
                self.taken()
            }
            Op::Field(x, name) => self.field(*x, *name),
            _ => unreachable!("refused before"),
        }
    }

    /// E014 when no more call may nest.
    fn enough(&mut self, site: u32) {
        let (none, some) = (self.cold(), self.b.create_block());
        self.b.ins().brif(self.left, some, &[], none, &[]);
        self.b.switch_to_block(none);
        let here = self.here(site);
        self.stops("rythme_too_deep", &here);
        self.b.switch_to_block(some);
    }

    fn native(&mut self, f: &Callee, args: &[Val], site: u32) -> Held {
        let n = match f {
            Callee::Native(n) => n,
            Callee::Val(f) => return self.call_value(*f, args, site, None),
            _ => unreachable!("refused before"),
        };
        let name = at_place(*n).name;
        if name == "len" {
            if let Held::List(kind, _) = self.get(args[0]) {
                return Held::Small(self.length(kind));
            }
        }
        if name == "push" {
            let r = self.append(args[0], args[1], true, |c| c.runs(*n, args, site));
            return r;
        }
        let ways = self.updates(*n, args);
        if !ways.is_empty() {
            return self.update(*n, args, ways, site);
        }
        self.runs(*n, args, site)
    }

    /// How to write in place the function of `update(d k x f)`, when it only
    /// calculates with whole numbers of 64 bits, or with floats.
    fn updates(&self, n: u32, args: &[Val]) -> Vec<Update> {
        let ([d, _, _, f], "update") = (args, at_place(n).name) else { return vec![] };
        let Some(id) = self.known.made.get(f).filter(|_| self.kinds[d.0 as usize] == Kind::Any) else { return vec![] };
        let way = |of: Kind| {
            let kind = |v: &Val| match self.kinds[v.0 as usize] {
                Kind::Any => of,
                k => k,
            };
            let holds: Vec<Kind> = self.held_by(*f).iter().map(kind).collect();
            let plan = inline::plan_of_value(self.maker.p, Id::Fn(self.id.module(), *id), &[of], &holds)?;
            Some(Update { of, holds, plan })
        };
        [Kind::SMALL, Kind::Float].into_iter().filter_map(way).collect()
    }

    /// Is it the function of an `update`?
    fn is_for_update(&self, f: Val) -> bool {
        let is = |op: &Op| matches!(op, Op::Call(Callee::Native(n), args) if at_place(*n).name == "update" && args.get(3) == Some(&f));
        self.body.blocks.iter().flat_map(|b| &b.insts).any(|i| is(&i.op))
    }

    /// The values that a function written in the program holds.
    fn held_by(&self, f: Val) -> Vec<Val> {
        match self.body.blocks.iter().flat_map(|b| &b.insts).find(|i| i.out == f).map(|i| &i.op) {
            Some(Op::Closure(_, held)) => held.clone(),
            _ => vec![],
        }
    }

    /// `update(d k x f)` where nothing else holds `d`, which has a number for
    /// `k`: this number changes where it is. The runtime does the rest.
    fn update(&mut self, n: u32, args: &[Val], ways: Vec<Update>, site: u32) -> Held {
        let (slow, after) = (self.cold(), self.b.create_block());
        let words = [self.b.append_block_param(after, I64), self.b.append_block_param(after, I64)];
        let (d, k) = (self.get(args[0]), self.get(args[1]));
        let ((dk, db), (kk, kb)) = (self.any(&d), self.any(&k));
        let good = self.b.ins().icmp_imm_s(IntCC::Equal, dk, abi::DICT);
        self.when(good, slow);
        let place = self.runtime("rythme_place", &[db, kk, kb])[0];
        self.when(place, slow);
        let [kind, bits] = [0, 8].map(|at| self.b.ins().load(I64, MemFlagsData::trusted(), place, at));
        let count = ways.len();
        for (i, way) in ways.into_iter().enumerate() {
            let next = if i + 1 < count { self.b.create_block() } else { slow };
            let wants = |k: Kind| if k == Kind::Float { abi::FLOAT } else { abi::INT };
            let good = self.b.ins().icmp_imm_s(IntCC::Equal, kind, wants(way.of));
            self.when(good, next);
            let mut holds = Vec::new();
            for (v, k) in self.held_by(args[3]).iter().zip(&way.holds) {
                let h = self.get(*v);
                if let Held::Any(kind, _) = h {
                    let good = self.b.ins().icmp_imm_s(IntCC::Equal, kind, wants(*k));
                    self.when(good, next);
                }
                holds.push(self.surely(&h, *k));
            }
            let old = self.surely(&Held::Any(kind, bits), way.of);
            let new = self.written(&way.plan, vec![old], &holds, slow);
            let (kind, bits) = self.any(&new);
            self.b.ins().store(MemFlagsData::trusted(), kind, place, 0);
            self.b.ins().store(MemFlagsData::trusted(), bits, place, 8);
            // (They were given, as to the runtime.)
            args[1..].iter().for_each(|v| self.drop(*v));
            self.b.ins().jump(after, &[dk.into(), db.into()]);
            if i + 1 < count {
                self.b.switch_to_block(next);
            }
        }
        self.b.switch_to_block(slow);
        let r = self.runs(n, args, site);
        let (rk, rb) = self.any(&r);
        self.b.ins().jump(after, &[rk.into(), rb.into()]);
        self.b.switch_to_block(after);
        Held::Any(words[0], words[1])
    }

    /// The runtime runs this function.
    fn runs(&mut self, n: u32, args: &[Val], site: u32) -> Held {
        let native = index(&mut self.maker.info.natives, at_place(n).name.to_string());
        let from = self.pass(args);
        let to = self.b.ins().stack_addr(I64, self.room, 0);
        let (native, n) = (self.int(native.into()), self.int(args.len() as i64));
        let [site, fp, kept] = self.here(site);
        self.runtime("rythme_native", &[to, native, site, fp, kept, from, n]);
        self.taken()
    }

    /// What `map`, `filter`... do without calling their function (see
    /// `functions::Loops::errors`).
    fn wrong(&mut self, f: &Callee, args: &[Val], wrong: Wrong, site: u32) -> Held {
        let Callee::Native(n) = f else { unreachable!("a function of the language") };
        let native = index(&mut self.maker.info.natives, at_place(*n).name.to_string());
        let from = self.pass(args);
        let what = match wrong.what {
            What::Value => abi::VALUE,
            What::Answer => abi::ANSWER,
            What::Key => abi::KEY,
        };
        let to = self.b.ins().stack_addr(I64, self.room, 0);
        let [native, what, min, max, n] =
            [native.into(), what, wrong.takes.0.into(), wrong.takes.1.into(), args.len() as i64].map(|n| self.int(n));
        let [site, fp, kept] = self.here(site);
        self.runtime("rythme_wrong", &[to, native, what, min, max, site, fp, kept, from, n]);
        match wrong.what {
            What::Key => Held::Unit,
            _ => self.taken(),
        }
    }

    // ----- records, types -------------------------------------------------

    fn field_name(&mut self, name: Sym) -> u32 {
        index(&mut self.maker.info.names, name.to_string())
    }

    fn shape(&mut self, fields: &[(Sym, Val)]) -> Value {
        let names = fields.iter().map(|f| f.0.to_string()).collect();
        let shape = index(&mut self.maker.info.shapes, names);
        self.int(shape.into())
    }

    /// The first word of a record or of a value of a `type` of `n` values.
    fn whole(&mut self, tag: i64, n: usize) -> Value {
        self.int(tag | (n as i64) << 32)
    }

    fn tag(&mut self, kind: Value) -> Value {
        self.b.ins().band_imm_u(kind, 0xFF)
    }

    /// The fourth word of the row of a record or of a value of a `type`.
    fn made_of(&mut self, bits: Value) -> Value {
        self.b.ins().load(I64, MemFlagsData::trusted(), bits, abi::OF)
    }

    /// Where a value has the field `name`, or -1. `types`: the values of a
    /// `type` have fields too, here.
    fn find(&mut self, h: &Held, name: Sym, types: bool) -> Value {
        let Held::Any(kind, bits) = *h else { return self.int(-1) };
        let after = self.b.create_block();
        let at = self.b.append_block_param(after, I64);
        let none = self.int(-1);
        let tag = self.tag(kind);
        let good = match types {
            true => {
                let from = self.b.ins().iadd_imm_s(tag, -abi::RECORD);
                self.b.ins().icmp_imm_u(IntCC::UnsignedLessThanOrEqual, from, abi::VARIANT - abi::RECORD)
            }
            false => self.b.ins().icmp_imm_s(IntCC::Equal, tag, abi::RECORD),
        };
        let (yes, slow) = (self.b.create_block(), self.cold());
        self.b.ins().brif(good, yes, &[], after, &[none.into()]);
        self.b.switch_to_block(yes);
        let cell = self.address(self.maker.fields);
        let cell = self.b.ins().iadd_imm_s(cell, (abi::CELL * self.maker.cells) as i64);
        self.maker.cells += 1;
        let load = |c: &mut Self, at| c.b.ins().load(I64, MemFlagsData::trusted(), cell, at);
        let (of, before, found) = (self.made_of(bits), load(self, 0), load(self, 8));
        let same = self.b.ins().icmp(IntCC::Equal, of, before);
        self.b.ins().brif(same, after, &[found.into()], slow, &[]);
        self.b.switch_to_block(slow);
        let name = self.field_name(name);
        let name = self.int(name.into());
        let found = self.runtime("rythme_find", &[cell, name, kind, bits])[0];
        self.b.ins().jump(after, &[found.into()]);
        self.b.switch_to_block(after);
        at
    }

    /// `x.name`, which a question found.
    fn field(&mut self, x: Val, name: Sym) -> Held {
        let Held::Any(_, bits) = self.get(x) else {
            // (No question lets this code run.)
            return Held::Any(self.int(abi::UNIT), self.int(0));
        };
        let at = match self.places.get(&(x, name)) {
            Some(at) => self.b.use_var(*at),
            None => unreachable!("a question before"),
        };
        let found = self.part(bits, at);
        self.share(&found);
        found
    }

    /// The number of the constructor that this value is, when it is one.
    fn constructor(&self, v: Val) -> Option<usize> {
        (self.kinds[v.0 as usize] == Kind::Ctor).then(|| facts::constructor(self.maker.p, self.id, v).expect("a constructor"))
    }

    /// A function made when the program starts.
    fn function(&mut self, c: abi::Constant) -> Held {
        let kind = self.int(function_kind(&c));
        let c = index(&mut self.maker.info.constants, c);
        let at = self.address(self.maker.constants);
        let bits = self.b.ins().load(I64, MemFlagsData::trusted(), at, 16 * c as i32 + 8);
        // (A row, as a list.)
        self.share(&Held::List(kind, bits));
        Held::Any(kind, bits)
    }

    /// `f(a b)`, where `f` is a value. `last`: in tail position, with its site
    /// and the one that wants a Bool; what comes after is then for the calls
    /// that the runtime makes.
    fn call_value(&mut self, f: Val, args: &[Val], site: u32, last: Option<[Value; 2]>) -> Held {
        if let Some(ctor) = self.constructor(f) {
            let from = self.pass(args);
            let n = self.int(args.len() as i64);
            let ctor = self.int(ctor as i64);
            let to = self.b.ins().stack_addr(I64, self.room, 0);
            self.runtime("rythme_variant", &[to, ctor, from, n]);
            let Held::Any(_, bits) = self.taken() else { unreachable!("any value") };
            return Held::Any(self.whole(abi::VARIANT, args.len()), bits);
        }
        let h = self.get(f);
        let (kind, bits) = self.any(&h);
        let (slow, after) = (self.cold(), self.b.create_block());
        let words = [self.b.append_block_param(after, I64), self.b.append_block_param(after, I64)];
        let width = self.maker.info.width as usize;
        if args.len() < width && matches!(h, Held::Any(..)) {
            let tag = self.tag(kind);
            let good = self.b.ins().icmp_imm_s(IntCC::Equal, tag, abi::FUNCTION);
            self.when(good, slow);
            let of = self.made_of(bits);
            let entry = self.b.ins().imul_imm_s(of, 16 * width as i64);
            let all = self.address(self.maker.entries);
            let entry = self.b.ins().iadd(all, entry);
            let at = 16 * args.len() as i32 + if last.is_some() { 8 } else { 0 };
            let code = self.b.ins().load(I64, MemFlagsData::trusted(), entry, at);
            self.when(code, slow);
            let mut w = vec![bits];
            for a in args {
                let h = self.get(*a);
                let (kind, bits) = self.any(&h);
                w.extend([kind, bits]);
            }
            let sig = self.b.import_signature(self.maker.value_signature(args.len(), last.is_some()));
            match last {
                Some(last) => {
                    w.push(self.left);
                    w.extend(last);
                    self.b.ins().return_call_indirect(sig, code, &w);
                }
                None => {
                    w.push(self.b.ins().iadd_imm_s(self.left, -1));
                    let left = Site { held: self.left_there, ..self.maker.info.sites[site as usize].clone() };
                    let left = self.maker.site(left);
                    self.b.set_srcloc(SourceLoc::new(left));
                    let call = self.b.ins().call_indirect(sig, code, &w);
                    self.b.set_srcloc(SourceLoc::default());
                    let r = self.b.inst_results(call).to_vec();
                    self.b.ins().jump(after, &[r[0].into(), r[1].into()]);
                }
            }
        } else {
            self.b.ins().jump(slow, &[]);
        }
        self.b.switch_to_block(slow);
        let from = self.pass(args);
        let (to, n) = (self.b.ins().stack_addr(I64, self.room, 0), self.int(args.len() as i64));
        let [site, fp, kept] = self.here(site);
        self.runtime("rythme_call", &[to, site, fp, kept, kind, bits, from, n]);
        let r = self.taken();
        let (rk, rb) = self.any(&r);
        self.b.ins().jump(after, &[rk.into(), rb.into()]);
        self.b.switch_to_block(after);
        Held::Any(words[0], words[1])
    }

    /// Puts the values in `room`, for the runtime; gives their address.
    fn pass(&mut self, vs: &[Val]) -> Value {
        for (i, v) in vs.iter().enumerate() {
            let h = self.get(*v);
            let (kind, bits) = self.any(&h);
            let at = 16 * (i as i32 + 1);
            self.b.ins().stack_store(I64, kind, self.room, at);
            self.b.ins().stack_store(I64, bits, self.room, at + 8);
        }
        self.b.ins().stack_addr(I64, self.room, 16)
    }

    /// What the runtime just gave.
    fn taken(&mut self) -> Held {
        let kind = self.b.ins().stack_load(I64, I64, self.room, 0);
        let bits = self.b.ins().stack_load(I64, I64, self.room, 8);
        Held::Any(kind, bits)
    }

    fn taken_list(&mut self) -> Held {
        self.taken_as(Kind::LIST)
    }

    /// What the runtime just gave, of this kind for sure.
    fn taken_as(&mut self, k: Kind) -> Held {
        let h = self.taken();
        self.surely(&h, k)
    }

    /// The same value, held as this kind says.
    fn fit(&mut self, h: Held, k: Kind) -> Held {
        match (&h, k) {
            (Held::Any(..), Kind::Unit | Kind::Bool | Kind::Small(_) | Kind::Float | Kind::List(_)) => self.surely(&h, k),
            _ => h,
        }
    }

    /// The same value, which surely is of this kind.
    fn surely(&mut self, h: &Held, k: Kind) -> Held {
        let w = self.as_kind(h, k);
        held(k, &w)
    }

    fn constant(&mut self, c: &Const) -> Held {
        let c = match c {
            Const::Unit => return Held::Unit,
            Const::Bool(x) => return Held::Bool(self.b.ins().iconst(I8, i64::from(*x))),
            Const::Int(n) => return Held::Small(self.int(*n)),
            Const::Float(x) => return Held::Float(self.b.ins().f64const(*x)),
            c => self.kept(c),
        };
        let at = self.address(self.maker.constants);
        let bits = self.b.ins().load(I64, MemFlagsData::trusted(), at, 16 * c as i32 + 8);
        Held::Any(self.int(abi::OBJECT), bits)
    }

    /// The number of a value made when the program starts.
    fn kept(&mut self, c: &Const) -> u32 {
        let c = match c {
            Const::Text(s) => abi::Constant::Text(s.to_string()),
            Const::Symbol(s) => abi::Constant::Symbol(s.to_string()),
            Const::Big(n) => abi::Constant::Big(n.to_string()),
            _ => unreachable!("held in a register"),
        };
        index(&mut self.maker.info.constants, c)
    }

    fn name(&self, g: rythme_ir::hir::GlobalId) -> Sym {
        self.maker.p.modules[self.id.module()].globals[g.0 as usize].stored
    }

    fn global_at(&mut self, name: Sym) -> (Value, i32) {
        let i = self.maker.facts.globals.iter().position(|g| *g == name).expect("a known name");
        (self.address(self.maker.globals), 16 * i as i32)
    }

    fn address(&mut self, data: DataId) -> Value {
        address(&mut self.b, &mut self.maker.m, data)
    }

    fn global(&mut self, name: Sym, sure: bool, spans: (Span, Span)) -> Held {
        let (at, offset) = self.global_at(name);
        let kind = self.b.ins().load(I64, MemFlagsData::trusted(), at, offset);
        if !sure {
            let (none, some) = (self.cold(), self.b.create_block());
            self.b.ins().brif(kind, some, &[], none, &[]);
            self.b.switch_to_block(none);
            let site = self.site(spans, false);
            let i = self.int((offset / 16).into());
            let [site, fp, kept] = self.here(site);
            self.stops("rythme_unknown", &[i, site, fp, kept]);
            self.b.switch_to_block(some);
        }
        let bits = self.b.ins().load(I64, MemFlagsData::trusted(), at, offset + 8);
        match self.maker.facts.global[&name] {
            Kind::Unit => Held::Unit,
            k @ (Kind::Bool | Kind::Small(_) | Kind::Float) => {
                let x = self.narrow(bits, k);
                held(k, &[x])
            }
            k => {
                // The name keeps its value: one more owner.
                let h = if k.is_list() { Held::List(kind, bits) } else { Held::Any(kind, bits) };
                self.share(&h);
                h
            }
        }
    }

    // ----- operators ------------------------------------------------------

    /// An operator or a question. `ways`: jumps there with the answer,
    /// instead of giving it. `drop`: the values to forget after it, in the
    /// cases where they may be counted.
    fn compute(&mut self, op: &Op, out: Val, spans: (Span, Span), drop: &[Val], ways: Ways) -> Option<Held> {
        let kind = self.kinds[out.0 as usize];
        let kind = match kind {
            // (No value comes here, but the code must still hold together.)
            Kind::Never if question(op) => Kind::Bool,
            Kind::Never => Kind::Any,
            kind => kind,
        };
        let mut to = Answer { kind, ways, after: None, slow: None };
        match op {
            Op::Binary(BinOp::Add, a, b) if matches!(self.get(*b), Held::Arguments(_)) => self.extend(*a, *b, spans, drop, &mut to),
            Op::Binary(op, a, b) => self.binary(*op, *a, *b, spans, drop, &mut to),
            Op::Unary(op, x) => self.unary(*op, *x, spans, drop, &mut to),
            Op::Test(x, t) => self.question(*x, t, drop, &mut to),
            _ => unreachable!("not an operator"),
        }
        let (after, w) = to.after?;
        self.b.switch_to_block(after);
        Some(held(kind, &w))
    }

    /// This is the answer, in this case: goes on after the operation.
    fn answer(&mut self, to: &mut Answer, h: Held) {
        if let (Some((yes, no)), Held::Bool(x)) = (to.ways, &h) {
            self.b.ins().brif(*x, yes, &[], no, &[]);
            return;
        }
        let w: Vec<BlockArg> = self.as_kind(&h, to.kind).into_iter().map(BlockArg::from).collect();
        let after = match &to.after {
            Some((after, _)) => *after,
            None => {
                let after = self.b.create_block();
                let w = words(to.kind).iter().map(|t| self.b.append_block_param(after, *t)).collect();
                to.after = Some((after, w));
                after
            }
        };
        self.b.ins().jump(after, &w);
    }

    /// Where the other cases go.
    fn slow(&mut self, to: &mut Answer) -> ir::Block {
        match to.slow {
            Some(slow) => slow,
            None => {
                let slow = self.cold();
                to.slow = Some(slow);
                slow
            }
        }
    }

    fn unless(&mut self, bad: Value, slow: ir::Block) {
        let good = self.b.create_block();
        self.b.ins().brif(bad, slow, &[], good, &[]);
        self.b.switch_to_block(good);
    }

    /// Are all these values of this kind? Those that surely are are left out.
    fn all(&mut self, vs: &[&Held], kind: i64) -> Value {
        let mut out = None;
        for h in vs {
            if let Held::Any(k, _) = h {
                let one = self.b.ins().icmp_imm_s(IntCC::Equal, *k, kind);
                out = Some(match out {
                    Some(all) => self.b.ins().band(all, one),
                    None => one,
                });
            }
        }
        out.unwrap_or_else(|| self.b.ins().iconst(I8, 1))
    }

    fn binary(&mut self, op: BinOp, a: Val, b: Val, spans: (Span, Span), drop: &[Val], to: &mut Answer) {
        let sure = self.bounds(b).map_or((i64::MIN, i64::MAX), |s| (s.lo, s.hi));
        let positive = self.is_positive(a);
        let (ha, hb) = (self.get(a), self.get(b));
        let sides = [&ha, &hb];
        let comparison = matches!(op, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge);
        let small = |h: &Held| matches!(h, Held::Small(_));
        let any = |h: &Held| matches!(h, Held::Any(..));
        let float = |h: &Held| matches!(h, Held::Float(_));
        let ints = op != BinOp::Pow && sides.iter().all(|h| small(h) || any(h));
        // (The exact order of a whole number and a Float is not that of two Floats.)
        let floats = match op {
            BinOp::IntDiv | BinOp::Mod | BinOp::Pow => false,
            _ if comparison => sides.iter().all(|h| float(h) || any(h)),
            _ => sides.iter().all(|h| float(h) || any(h) || small(h)) && !sides.iter().all(|h| small(h)),
        };
        if ints && sides.iter().all(|h| small(h)) {
            let (x, y) = (self.any(&ha).1, self.any(&hb).1);
            if let (Kind::Small(s), BinOp::Add | BinOp::Sub | BinOp::Mul) = (to.kind, op) {
                return self.small(op, x, y, s, spans, to);
            }
            if self.is_first() && op == BinOp::IntDiv && sure.0 <= 0 {
                // (By 0, or by -1 the smallest number.)
                let bad = self.slow(to);
                self.ints(op, x, y, positive, sure, to);
                return self.leave(bad);
            }
            self.ints(op, x, y, positive, sure, to);
            return self.other(op, &ha, &hb, spans, drop, to);
        }
        if ints {
            let both = self.all(&sides, abi::INT);
            let yes = self.b.create_block();
            let no = if floats { self.b.create_block() } else { self.slow(to) };
            self.b.ins().brif(both, yes, &[], no, &[]);
            self.b.switch_to_block(yes);
            let (x, y) = (self.any(&ha).1, self.any(&hb).1);
            self.ints(op, x, y, positive, sure, to);
            self.b.switch_to_block(no);
        }
        let slow = self.slow(to);
        if floats {
            let both = self.all(&sides, abi::FLOAT);
            let yes = self.b.create_block();
            self.b.ins().brif(both, yes, &[], slow, &[]);
            self.b.switch_to_block(yes);
            let (x, y) = (self.float(&ha), self.float(&hb));
            self.floats(op, x, y, to);
        } else if !ints {
            self.b.ins().jump(slow, &[]);
        }
        self.other(op, &ha, &hb, spans, drop, to);
    }

    /// The number as a Float; an unknown value surely is one here.
    fn float(&mut self, h: &Held) -> Value {
        match h {
            Held::Float(x) => *x,
            Held::Small(x) => self.b.ins().fcvt_from_sint(F64, *x),
            h => {
                let bits = self.any(h).1;
                self.b.ins().bitcast(F64, MemFlagsData::new(), bits)
            }
        }
    }

    /// `x + y`, `x - y` or `x * y`, whose result surely has 64 bits.
    fn small(&mut self, op: BinOp, x: Value, y: Value, s: Bounds, spans: (Span, Span), to: &mut Answer) {
        if !s.unsure() {
            let r = match op {
                BinOp::Add => self.b.ins().iadd(x, y),
                BinOp::Sub => self.b.ins().isub(x, y),
                _ => self.b.ins().imul(x, y),
            };
            return self.answer(to, Held::Small(r));
        }
        let (r, over) = self.checked(op, x, y);
        let (bad, good) = (self.cold(), self.b.create_block());
        self.b.ins().brif(over, bad, &[], good, &[]);
        if self.is_first() {
            self.leave(bad);
            self.b.switch_to_block(good);
            return self.answer(to, Held::Small(r));
        }
        self.b.switch_to_block(bad);
        let site = self.site(spans, false);
        let here = self.here(site);
        self.stops("rythme_too_far", &here);
        self.b.switch_to_block(good);
        self.answer(to, Held::Small(r));
    }

    /// The result, and whether it needs more than 64 bits.
    fn checked(&mut self, op: BinOp, x: Value, y: Value) -> (Value, Value) {
        match op {
            BinOp::Add => self.b.ins().sadd_overflow(x, y),
            BinOp::Sub => self.b.ins().ssub_overflow(x, y),
            _ => self.b.ins().smul_overflow(x, y),
        }
    }

    /// `x op y`, two whole numbers of 64 bits. `positive`: `x` is 0 or more;
    /// `lo` and `hi`: the bounds of `y`.
    fn ints(&mut self, op: BinOp, x: Value, y: Value, positive: bool, (lo, hi): (i64, i64), to: &mut Answer) {
        let cc = match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul => {
                let (r, over) = self.checked(op, x, y);
                let slow = self.slow(to);
                self.unless(over, slow);
                return self.answer(to, Held::Small(r));
            }
            BinOp::Div => {
                if lo <= 0 && hi >= 0 {
                    let slow = self.slow(to);
                    let zero = self.b.ins().icmp_imm_s(IntCC::Equal, y, 0);
                    self.unless(zero, slow);
                }
                let (x, y) = (self.b.ins().fcvt_from_sint(F64, x), self.b.ins().fcvt_from_sint(F64, y));
                let r = self.b.ins().fdiv(x, y);
                return self.answer(to, Held::Float(r));
            }
            // Rounded down, and the remainder has the sign of the divisor.
            BinOp::IntDiv | BinOp::Mod => {
                if lo <= 0 {
                    let slow = self.slow(to);
                    let not_positive = self.b.ins().icmp_imm_s(IntCC::SignedLessThanOrEqual, y, 0);
                    self.unless(not_positive, slow);
                }
                // (By 1, 2, 4, 8...: the bits below it, or those above.)
                let bits = (lo == hi && lo > 0 && lo.count_ones() == 1).then(|| i64::from(lo.trailing_zeros()));
                let r = if let Some(bits) = bits {
                    match op {
                        BinOp::Mod => self.b.ins().band_imm_s(x, lo - 1),
                        _ => self.b.ins().sshr_imm_u(x, bits),
                    }
                } else if positive {
                    match op {
                        BinOp::Mod => self.b.ins().urem(x, y),
                        _ => self.b.ins().udiv(x, y),
                    }
                } else if op == BinOp::Mod {
                    let r = self.b.ins().srem(x, y);
                    let up = self.b.ins().iadd(r, y);
                    let negative = self.b.ins().icmp_imm_s(IntCC::SignedLessThan, r, 0);
                    self.b.ins().select(negative, up, r)
                } else {
                    let q = self.b.ins().sdiv(x, y);
                    let back = self.b.ins().imul(q, y);
                    let above = self.b.ins().icmp(IntCC::SignedGreaterThan, back, x);
                    let above = self.b.ins().uextend(I64, above);
                    self.b.ins().isub(q, above)
                };
                return self.answer(to, Held::Small(r));
            }
            BinOp::Eq => IntCC::Equal,
            BinOp::Ne => IntCC::NotEqual,
            BinOp::Lt => IntCC::SignedLessThan,
            BinOp::Le => IntCC::SignedLessThanOrEqual,
            BinOp::Gt => IntCC::SignedGreaterThan,
            BinOp::Ge => IntCC::SignedGreaterThanOrEqual,
            BinOp::Pow | BinOp::And | BinOp::Or => unreachable!("not here"),
        };
        let r = self.b.ins().icmp(cc, x, y);
        self.answer(to, Held::Bool(r));
    }

    fn floats(&mut self, op: BinOp, x: Value, y: Value, to: &mut Answer) {
        let cc = match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                if op == BinOp::Div {
                    let slow = self.slow(to);
                    let zero = self.b.ins().f64const(0.0);
                    let zero = self.b.ins().fcmp(FloatCC::Equal, y, zero);
                    self.unless(zero, slow);
                }
                let r = match op {
                    BinOp::Add => self.b.ins().fadd(x, y),
                    BinOp::Sub => self.b.ins().fsub(x, y),
                    BinOp::Mul => self.b.ins().fmul(x, y),
                    _ => self.b.ins().fdiv(x, y),
                };
                return self.answer(to, Held::Float(r));
            }
            BinOp::Eq => FloatCC::Equal,
            BinOp::Ne => FloatCC::NotEqual,
            BinOp::Lt => FloatCC::LessThan,
            BinOp::Le => FloatCC::LessThanOrEqual,
            BinOp::Gt => FloatCC::GreaterThan,
            _ => FloatCC::GreaterThanOrEqual,
        };
        if !matches!(op, BinOp::Eq | BinOp::Ne) {
            // `nan` has no order: an error.
            let slow = self.slow(to);
            let nan = self.b.ins().fcmp(FloatCC::Unordered, x, y);
            self.unless(nan, slow);
        }
        let r = self.b.ins().fcmp(cc, x, y);
        self.answer(to, Held::Bool(r));
    }

    /// The other cases of a binary operator: the runtime computes them.
    fn other(&mut self, op: BinOp, a: &Held, b: &Held, spans: (Span, Span), drop: &[Val], to: &mut Answer) {
        let Some(slow) = to.slow else { return };
        self.b.switch_to_block(slow);
        let site = self.site(spans, false);
        let (kind, bits) = self.binary_call(op, a, b, site);
        drop.iter().for_each(|v| self.drop(*v));
        self.received(kind, bits, to);
    }

    /// Goes on with what the runtime gave.
    fn received(&mut self, kind: Value, bits: Value, to: &mut Answer) {
        let h = match to.kind {
            Kind::Any => Held::Any(kind, bits),
            Kind::List(_) => Held::List(kind, bits),
            k => {
                let x = self.narrow(bits, k);
                held(k, &[x])
            }
        };
        self.answer(to, h);
    }

    fn binary_call(&mut self, op: BinOp, a: &Held, b: &Held, site: u32) -> (Value, Value) {
        let i = operator(op);
        let ((ak, ab), (bk, bb)) = (self.any(a), self.any(b));
        let to = self.b.ins().stack_addr(I64, self.room, 0);
        let i = self.int(i.into());
        let [site, fp, kept] = self.here(site);
        self.runtime("rythme_binary", &[to, i, site, fp, kept, ak, ab, bk, bb]);
        let Held::Any(kind, bits) = self.taken() else { unreachable!("any value") };
        (kind, bits)
    }

    fn unary(&mut self, op: UnOp, x: Val, spans: (Span, Span), drop: &[Val], to: &mut Answer) {
        let h = self.get(x);
        let slow = match (op, &h) {
            (UnOp::Neg, Held::Small(x)) if let Kind::Small(s) = to.kind => {
                let zero = self.int(0);
                return self.small(BinOp::Sub, zero, *x, s, spans, to);
            }
            (UnOp::Not, Held::Bool(x)) => {
                let r = self.b.ins().bxor_imm_u(*x, 1);
                return self.answer(to, Held::Bool(r));
            }
            (UnOp::Neg, Held::Float(x)) => {
                let r = self.b.ins().fneg(*x);
                return self.answer(to, Held::Float(r));
            }
            _ => self.slow(to),
        };
        let easy = match (op, &h) {
            (UnOp::Not, Held::Any(..)) => Some(abi::BOOL),
            (UnOp::Neg, Held::Any(..) | Held::Small(_)) => Some(abi::INT),
            _ => None,
        };
        match easy {
            Some(kind) => {
                let yes = self.b.create_block();
                let ok = self.all(&[&h], kind);
                self.b.ins().brif(ok, yes, &[], slow, &[]);
                self.b.switch_to_block(yes);
                let bits = self.any(&h).1;
                if op == UnOp::Not {
                    let x = self.b.ins().ireduce(I8, bits);
                    let r = self.b.ins().bxor_imm_u(x, 1);
                    self.answer(to, Held::Bool(r));
                } else {
                    let zero = self.int(0);
                    let (r, over) = self.b.ins().ssub_overflow(zero, bits);
                    self.unless(over, slow);
                    self.answer(to, Held::Small(r));
                }
            }
            None => {
                self.b.ins().jump(slow, &[]);
            }
        }
        self.b.switch_to_block(slow);
        let site = self.site(spans, false);
        let (kind, bits) = self.any(&h);
        let out = self.b.ins().stack_addr(I64, self.room, 0);
        let not = self.int(i64::from(op == UnOp::Not));
        let [site, fp, kept] = self.here(site);
        self.runtime("rythme_unary", &[out, not, site, fp, kept, kind, bits]);
        drop.iter().for_each(|v| self.drop(*v));
        let Held::Any(kind, bits) = self.taken() else { unreachable!("any value") };
        self.received(kind, bits, to);
    }

    /// Does `x` answer the question of a pattern?
    fn question(&mut self, x: Val, t: &Test, drop: &[Val], to: &mut Answer) {
        let h = self.get(x);
        if let Test::List { n, more } = t {
            let (kind, _) = self.any(&h);
            let (list, count) = (self.is_list(&h), self.length(kind));
            let cc = if *more { IntCC::UnsignedGreaterThanOrEqual } else { IntCC::Equal };
            let enough = self.b.ins().icmp_imm_u(cc, count, i64::from(*n));
            let r = self.b.ins().band(list, enough);
            drop.iter().for_each(|v| self.drop(*v));
            return self.answer(to, Held::Bool(r));
        }
        if let Some(yes) = facts::sure(self.kinds[x.0 as usize], t) {
            drop.iter().for_each(|v| self.drop(*v));
            let r = self.b.ins().iconst(I8, i64::from(yes));
            return self.answer(to, Held::Bool(r));
        }
        if let Test::Key(name) | Test::Field(name) = t {
            let at = self.find(&h, *name, matches!(t, Test::Field(_)));
            let b = &mut self.b;
            let kept = *self.places.entry((x, *name)).or_insert_with(|| b.declare_var(I64));
            self.b.def_var(kept, at);
            let r = self.b.ins().icmp_imm_s(IntCC::SignedGreaterThanOrEqual, at, 0);
            drop.iter().for_each(|v| self.drop(*v));
            return self.answer(to, Held::Bool(r));
        }
        if let Test::Callable = t {
            let kind = self.any(&h).0;
            let tag = self.tag(kind);
            let r = self.b.ins().icmp_imm_s(IntCC::Equal, tag, abi::FUNCTION);
            drop.iter().for_each(|v| self.drop(*v));
            return self.answer(to, Held::Bool(r));
        }
        if let Test::Record | Test::Ctor(..) | Test::Good | Test::Bad = t {
            let r = self.is_made_so(&h, t);
            drop.iter().for_each(|v| self.drop(*v));
            return self.answer(to, Held::Bool(r));
        }
        let (easy, question) = match t {
            Test::Same(Const::Unit) => (Some((abi::UNIT, 0)), None),
            Test::Same(Const::Bool(b)) => (Some((abi::BOOL, i64::from(*b))), None),
            Test::Same(Const::Int(n)) => (Some((abi::INT, *n)), Some(Question::Int(*n))),
            Test::Same(Const::Float(x)) => (None, Some(Question::Float(*x))),
            Test::Same(c) => (None, Some(Question::Constant(self.kept(c)))),
            Test::Between(a, b) => (None, Some(Question::Between(number(*a), number(*b)))),
            Test::Starts(t) => (None, Some(Question::Starts(t.to_string()))),
            _ => unreachable!("refused before"),
        };
        let (kind, bits) = self.any(&h);
        if let Some((k, n)) = easy {
            if question.is_none() {
                // Only this very value: no other kind has an equal one.
                let (same, equal) = (self.b.ins().icmp_imm_s(IntCC::Equal, kind, k), self.b.ins().icmp_imm_s(IntCC::Equal, bits, n));
                let r = self.b.ins().band(same, equal);
                drop.iter().for_each(|v| self.drop(*v));
                return self.answer(to, Held::Bool(r));
            }
            let (yes, slow) = (self.b.create_block(), self.slow(to));
            let same = self.all(&[&Held::Any(kind, bits)], k);
            self.b.ins().brif(same, yes, &[], slow, &[]);
            self.b.switch_to_block(yes);
            let r = self.b.ins().icmp_imm_s(IntCC::Equal, bits, n);
            self.answer(to, Held::Bool(r));
            self.b.switch_to_block(slow);
        }
        let q = index(&mut self.maker.info.questions, question.expect("a question"));
        let q = self.int(q.into());
        let r = self.runtime("rythme_matches", &[q, kind, bits])[0];
        drop.iter().for_each(|v| self.drop(*v));
        let r = self.b.ins().ireduce(I8, r);
        self.answer(to, Held::Bool(r));
    }
}

impl Code<'_, '_, '_> {
    /// Is it a record, or made by this constructor (one of these)?
    fn is_made_so(&mut self, h: &Held, t: &Test) -> Value {
        let (kind, bits) = self.any(h);
        let tag = self.tag(kind);
        if matches!(t, Test::Record) {
            return self.b.ins().icmp_imm_s(IntCC::Equal, tag, abi::RECORD);
        }
        let (yes, after) = (self.b.create_block(), self.b.create_block());
        let answer = self.b.append_block_param(after, I8);
        let made = self.b.ins().icmp_imm_s(IntCC::Equal, tag, abi::VARIANT);
        let no = self.b.ins().iconst(I8, 0);
        self.b.ins().brif(made, yes, &[], after, &[no.into()]);
        self.b.switch_to_block(yes);
        let of = self.made_of(bits);
        let is = |c: &mut Self, n: i64| c.b.ins().icmp_imm_s(IntCC::Equal, of, n);
        let r = match t {
            Test::Ctor(name, n) => match self.maker.p.ctor.get(name) {
                Some(c) if self.maker.p.ctors[*c].fields.len() == *n as usize => is(self, *c as i64),
                _ => no,
            },
            t => {
                let two = if matches!(t, Test::Good) { [abi::SOME, abi::OK] } else { [abi::NONE_VALUE, abi::ERR] };
                let two = two.map(|n| is(self, n));
                self.b.ins().bor(two[0], two[1])
            }
        };
        self.b.ins().jump(after, &[r.into()]);
        self.b.switch_to_block(after);
        answer
    }
}

/// The number of an operator of the runtime.
fn operator(op: BinOp) -> u32 {
    abi::OPERATORS.iter().position(|o| *o == op.symbol()).expect("an operator of the runtime") as u32
}

/// Where the answer of an operation goes.
struct Answer {
    kind: Kind,
    ways: Ways,
    /// The code after the operation, which receives the answer.
    after: Option<(ir::Block, Vec<Value>)>,
    /// The cases that the runtime computes.
    slow: Option<ir::Block>,
}

/// Is the answer true or false, computed without a call in the common case?
fn question(op: &Op) -> bool {
    match op {
        Op::Test(..) => true,
        Op::Binary(op, ..) => matches!(op, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge),
        _ => false,
    }
}
