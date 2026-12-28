//! The bytecode virtual machine: functions run as lists of instructions on
//! registers, instead of walking the syntax tree.
//!
//! - [`gen`] turns the tree prepared by `compile` (where each local name is
//!   already a numbered slot) into instructions, once per function;
//! - [`run`] runs them.
//!
//! **Registers.** Each running function has a frame on the value stack of the
//! interpreter: its arguments in the first slots, then its local names (the
//! slots of `compile`), then the temporary values of its expressions. An
//! instruction names the registers it reads and writes (`Binary { op, dst,
//! a, b }`), so that `n - 1` or `x < v` is one instruction that reads its
//! operands where they are, without copying them: values hold reference
//! counts, and every copy avoided is work saved. (A stack machine would need
//! three instructions and two copies for `n - 1`.)
//!
//! **Calls.** A call of a function of the program pushes a frame on the value
//! stack, notes in `Interp::waiting` where the caller goes on, and goes to
//! the callee's instructions in the same loop (`run::exec`): it takes
//! nothing on the machine's stack. The arguments of a call are evaluated
//! into the last registers of the caller, which become the first slots of
//! the callee: they are not copied. A call in tail position puts its
//! arguments in place of the frame of its caller, so that a function that
//! calls itself (or another one) last loops forever without growing any
//! stack. Built-in functions that call functions of the program (`map`,
//! `fold`...) enter `exec` again (`Interp::call_given`). The limit of nested
//! calls (E014) counts every call; the machine's stack is measured each time
//! `exec` is entered (`interp::set_stack_budget`).
//!
//! **Same behavior.** Every instruction does what the tree-walking
//! interpreter of Rythme 1.0 did, in the same order: the same values, the
//! same errors with the same places, the same calls seen by the debugger and
//! counted by the limit of calls (`Interp::set_step_limit`).

use std::rc::Rc;

use crate::ast::{BinOp, FnDef, UnOp};
use crate::compile::{FnCode, Pat, Scope, Sibling, StopInfo};
use crate::source::Span;
use crate::symbol::Sym;
use crate::value::{Shape, Value};

mod change;
pub use change::{dict_field, dict_help, fixed_type, parts_help, set_part, text_help};
pub mod gen;
mod machine;
pub mod run;
mod stack;

pub use stack::Stack;

/// A register: a slot of the frame of the running function.
pub type Reg = u32;

/// A position in the instructions of a chunk.
pub type Pc = u32;

/// One instruction. The places used by the messages of its errors are kept
/// beside the instructions (`Chunk::spans`), and what does not fit in a few
/// numbers in tables of the chunk (`Chunk::fields`...): instructions stay
/// small, which keeps the loop that runs them fast.
#[derive(Clone, Copy, Debug)]
pub enum Op {
    // ----- values ------------------------------------------------------
    /// `dst = src`
    Move {
        dst: Reg,
        src: Reg,
    },
    /// `dst = src`, leaving `()` in `src`: its last use, an argument of a
    /// call in tail position (the frame ends with the call, and nothing
    /// after it in the call reads `src`).
    Take {
        dst: Reg,
        src: Reg,
    },
    /// `dst = consts[k]`
    Const {
        dst: Reg,
        k: u32,
    },
    /// `dst = n`, a small whole number written in the code.
    Int {
        dst: Reg,
        n: i32,
    },
    /// The value number `i` captured by the closure of the running function.
    Captured {
        dst: Reg,
        i: u32,
    },
    /// A name of the program, `globals[g]` (E003 when it has no value).
    Global {
        dst: Reg,
        g: u32,
    },
    /// The function number `i` of the group of the running function, as a value.
    Sibling {
        dst: Reg,
        i: u32,
    },
    /// A new closure of `lambdas[f]`, with the values it captures from this frame.
    Closure {
        dst: Reg,
        f: u32,
    },
    /// The local functions `groups[g]`, written one after the other, in their slots.
    Group {
        g: u32,
    },
    /// The running function, in the slot where it sees itself by its name.
    SetSelf {
        dst: Reg,
    },

    // ----- operators ---------------------------------------------------
    /// `dst = a op b` (every operator but `and` and `or`); span: the operator.
    Binary {
        op: BinOp,
        dst: Reg,
        a: Reg,
        b: Reg,
    },
    /// `dst = a op n`, for a small whole number written in the code (`n * 2`).
    BinaryInt {
        op: BinOp,
        dst: Reg,
        a: Reg,
        n: i32,
    },
    /// `dst = a + b`: the most common operator, on its own.
    Add {
        dst: Reg,
        a: Reg,
        b: Reg,
    },
    /// `dst = a + n` (`acc + 1`).
    AddInt {
        dst: Reg,
        a: Reg,
        n: i32,
    },
    /// `dst = a - n` (`n - 1`).
    SubInt {
        dst: Reg,
        a: Reg,
        n: i32,
    },
    /// `dst = a - b`
    Sub {
        dst: Reg,
        a: Reg,
        b: Reg,
    },
    /// `dst = a * b`
    Mul {
        dst: Reg,
        a: Reg,
        b: Reg,
    },
    /// `dst = a * n` (`x * 2`).
    MulInt {
        dst: Reg,
        a: Reg,
        n: i32,
    },
    /// `dst = a % n`, for `n` greater than 0 (`x % 2`).
    ModInt {
        dst: Reg,
        a: Reg,
        n: i32,
    },
    /// `dst = a // n`, for `n` greater than 0 (`x // 2`).
    DivInt {
        dst: Reg,
        a: Reg,
        n: i32,
    },
    /// `-x`, `not x`; spans: the expression, the operand.
    Unary {
        op: UnOp,
        dst: Reg,
        src: Reg,
    },
    /// `obj[idx]`; spans: the expression, the index.
    Index {
        dst: Reg,
        obj: Reg,
        idx: Reg,
    },
    /// `a..b`
    Range {
        dst: Reg,
        a: Reg,
        b: Reg,
    },
    /// `src?`: the value inside `Some` / `Ok`, or the running function
    /// returns `src` (`None`, `Err`).
    Try {
        dst: Reg,
        src: Reg,
    },
    /// `src?` in a function with an `ensures`: `dst` becomes the value inside
    /// `Some` / `Ok`, or the result `src`, with a jump to where it is checked.
    TryOr {
        dst: Reg,
        src: Reg,
        to: Pc,
    },
    /// `src.name`: a field, or the function `name` called with `src`
    /// (`fields[site]`); spans: the expression, the name.
    Field {
        dst: Reg,
        src: Reg,
        site: u32,
    },

    // ----- building values ---------------------------------------------
    /// The list of the `n` values from register `first` on (taken from them).
    List {
        dst: Reg,
        first: Reg,
        n: u32,
    },
    /// An empty list with room for `cap` elements, to add to.
    ListNew {
        dst: Reg,
        cap: u32,
    },
    /// `[..src, ...]`: the list `src`, to add to; span: `..src`.
    ListFrom {
        dst: Reg,
        src: Reg,
    },
    /// Adds `src` at the end of the list `dst`.
    ListPush {
        dst: Reg,
        src: Reg,
    },
    /// Adds the elements of the list `src` at the end of `dst`; spans: the list, `..src`.
    ListSpread {
        dst: Reg,
        src: Reg,
    },
    /// The list `dst` is not too long (after `ListFrom`); span: the list.
    ListCheck {
        dst: Reg,
    },
    /// The record with the fields of `shapes[shape]` and the values from register `first` on.
    Record {
        dst: Reg,
        shape: u32,
        first: Reg,
    },
    /// An empty record, to add fields to.
    RecordNew {
        dst: Reg,
    },
    /// The field `strs[key]` of the record `dst` becomes `src`.
    RecordSet {
        dst: Reg,
        key: u32,
        src: Reg,
    },
    /// The fields of `updates[site]` of the record `dst` take the values of
    /// their registers (`{..r a: x b: y}`).
    RecordSets {
        dst: Reg,
        site: u32,
    },
    /// The fields of the record `src` in the record `dst` (`first`: it is a
    /// copy of `src`); span: `..src`.
    RecordSpread {
        dst: Reg,
        src: Reg,
        first: bool,
    },
    /// Adds the text `strs[k]` at the end of the text `dst`; with `cap`, `dst`
    /// starts with it, with room for `cap` bytes. Span: the text.
    TextLit {
        dst: Reg,
        k: u32,
        cap: u32,
    },
    /// Adds the value of `src`, shown, at the end of the text `dst`; with
    /// `cap`, `dst` starts with it (with `head`, a text `src` itself, to add
    /// to in the room after it). Span: the text.
    TextVal {
        dst: Reg,
        src: Reg,
        cap: u32,
        head: bool,
    },

    // ----- control -----------------------------------------------------
    Jump {
        to: Pc,
    },
    /// Jumps back to the start of a loop, counted as a call is (a loop that
    /// never ends is stopped where calls are limited). Span: the loop.
    Loop {
        to: Pc,
    },
    /// What a `for` with `names` names goes through, in `list`, becomes a
    /// list: a list as it is, the elements of a set, the `[key value]` pairs
    /// of a dict. E005 for anything else, E004 for the wrong number of
    /// names. Spans: what it goes through, the `for` and its names.
    ForPrep {
        list: Reg,
        names: u8,
    },
    /// What `for i in a..b` goes through, with one name: the last number goes
    /// to `list` and the first to the register after it, without making the
    /// list; or the list (and the position 0), when the numbers are not
    /// small enough or not whole. Span: the range.
    ForRange {
        list: Reg,
        a: Reg,
        b: Reg,
    },
    /// The element of `list` at the position kept in the register after
    /// `list` (a whole number) goes to `dst`, and the position to the next
    /// one; after the last element, jumps to `to`. After `ForRange`, the
    /// number in the register after `list` itself goes to `dst`, up to the
    /// one in `list`. Spans: the loop, what it goes through.
    ForNext {
        list: Reg,
        dst: Reg,
        to: Pc,
    },
    /// `Loop` and `ForNext` in one, at the end of the body of a `for`: jumps
    /// back to `to`, the start of the body, with the next element in `dst`;
    /// after the last one, goes on. Spans: as `ForNext`.
    ForTurn {
        list: Reg,
        dst: Reg,
        to: Pc,
    },
    /// The name of the program `globals[g]` gets the value of `src`.
    /// `free`: `src` is a temporary value, which moves to the name.
    SetGlobal {
        g: u32,
        src: Reg,
        free: bool,
    },
    /// Before the call of `xs = set_at(xs i x)` or `xs = update_at(xs i f)`
    /// (`replaces[site]`): when the call surely gives a new list, `xs` gets
    /// it at once, and the call is not made (jumps to `done`). The list
    /// changes where it is when no other value shares it, so that a loop
    /// does not copy it each time. Otherwise (a wrong position, another
    /// function of this name...), nothing is done and the call follows.
    /// The same for a name of the program and `d = put(d k v)`, `update`,
    /// `push` or `remove`, on a dict or a set. Span: the call.
    Replace {
        site: u32,
        done: Pc,
    },
    /// `xs[idx] = src`, or `xs[idx] op= src`, for the local name `list`: done
    /// at once, skipping the next instruction, when it is a list that
    /// nothing else shares and the change surely works. Otherwise nothing is
    /// done, and the next instruction, the `Change` that says the same,
    /// does it or says what is wrong.
    /// (`free`: `src` is a temporary value, which moves to the list.)
    SetItem {
        free: bool,
        list: Reg,
        idx: Reg,
        src: Reg,
    },
    ItemOp {
        op: BinOp,
        list: Reg,
        idx: Reg,
        src: Reg,
    },
    /// `p.x = 3`, `grid[y][x] += 1` (`changes[site]`): the name gets its
    /// value with another one for this part. The value changes where it is
    /// when nothing else shares it, so that a loop does not copy it each
    /// time. On an error, the name keeps its value.
    Change {
        site: u32,
    },
    /// Jumps when `cond` is `when`; E005 when it is not a Bool. Span: the condition.
    JumpIf {
        cond: Reg,
        when: bool,
        to: Pc,
    },
    /// Jumps when the comparison `a op b` is `when`; span: the operator.
    /// `jumps`: for whole numbers, whether it jumps when `a` is less than,
    /// equal to or greater than `b` (bits 0, 1, 2), found when it is made.
    JumpCmp {
        op: BinOp,
        jumps: u8,
        when: bool,
        a: Reg,
        b: Reg,
        to: Pc,
    },
    /// Jumps when the comparison `a op n` is `when`; span: the operator.
    JumpCmpInt {
        op: BinOp,
        jumps: u8,
        when: bool,
        a: Reg,
        n: i32,
        to: Pc,
    },
    /// `Loop` and `JumpCmp` in one, at the end of the body of a `while` with
    /// a comparison: jumps back to `to`, the start of the body, when it is
    /// true. Spans: the loop, the operator.
    LoopCmp {
        op: BinOp,
        jumps: u8,
        a: Reg,
        b: Reg,
        to: Pc,
    },
    /// `Loop` and `JumpCmpInt` in one (see `LoopCmp`).
    LoopCmpInt {
        op: BinOp,
        jumps: u8,
        a: Reg,
        n: i32,
        to: Pc,
    },
    /// Gives the names of the pattern `pats[pat]` the parts of `src`, or
    /// jumps to `fail` when it does not match.
    Match {
        src: Reg,
        pat: u32,
        fail: Pc,
    },
    /// The same for a constructor whose parts are names or `_` (`ctors[site]`).
    MatchCtor {
        src: Reg,
        site: u32,
        fail: Pc,
    },
    /// `pattern = src`; E006 when it does not match. Span: the pattern.
    Let {
        src: Reg,
        pat: u32,
    },
    /// No case of a `match` handles `src`; span: the value matched.
    NoCase {
        src: Reg,
    },
    /// No definition of the running function accepts its `argc` arguments.
    NoClause {
        argc: u32,
    },
    /// The condition of `promises[p]` is false (E029).
    Broken {
        p: u32,
    },
    /// A place where the debugger may pause (`stops[info]`), shown at the span.
    Stop {
        info: u32,
    },

    // ----- calls -------------------------------------------------------
    /// Calls the function in register `f` with the `argc` values after it;
    /// the result goes to `dst`. Span: the call.
    Call {
        dst: Reg,
        f: Reg,
        argc: u32,
    },
    /// The same call in tail position: the callee replaces the running
    /// function. `test`: its result must be true or false (the right side of
    /// `and` / `or`).
    /// The registers from `free` on hold no memory (see `Return`).
    TailCall {
        f: Reg,
        argc: u32,
        test: bool,
        free: Reg,
    },
    /// Calls the function named by `globals[g]`, a name of the program that
    /// surely has a value, with the arguments from `args` on: read at the
    /// call, after them.
    CallGlobal {
        argc: u8,
        dst: Reg,
        g: u32,
        args: Reg,
    },
    /// The same call in tail position (`calls[site]`).
    TailCallGlobal {
        site: u32,
        test: bool,
        free: Reg,
    },
    /// Calls a function of the group of the running function (`siblings[site]`).
    CallSibling {
        dst: Reg,
        site: u32,
    },
    TailCallSibling {
        site: u32,
        test: bool,
        free: Reg,
    },
    /// `recv.name(args)`, with `recv` in `f + 1`: puts in `f` the field `name`
    /// of `recv`, or else the function `name` (`methods[site]`). Spans: the
    /// call, the name.
    MethodFn {
        site: u32,
        f: Reg,
    },
    /// Calls the function of `MethodFn` with the arguments after `f + 1`
    /// (and `recv` first, when it is not a field).
    CallMethod {
        dst: Reg,
        site: u32,
        f: Reg,
    },
    TailCallMethod {
        site: u32,
        f: Reg,
        test: bool,
    },
    /// The running function gives `src` as its result. The registers of its
    /// frame from `free` on hold no memory: only those before are freed.
    Return {
        src: Reg,
        free: Reg,
    },
}

/// Where a function called by `Op::Field` or `Op::MethodFn` comes from.
#[derive(Clone, Copy, Debug)]
pub enum Callee {
    /// A name of the program: `globals[g]`.
    Global(u32),
    Local(Reg),
    Captured(u32),
    Sibling(u32),
}

/// `value.name` (see `Op::Field`).
pub struct FieldSite {
    pub key: Rc<str>,
    pub func: Callee,
    /// The register for the value when the function is called with it.
    pub arg: Reg,
    /// The fields of the last record read here, and the position of `key`
    /// in them: the same for every record with the same fields.
    pub seen: ShapeSeen,
}

/// The positions of names in the fields of records with one shape, kept by
/// an instruction (`FieldSite`, `UpdateSite`): records with the same fields
/// (`Rc<Shape>`) have each name at the same position. The shape is kept
/// alive, so that its address is never one of another shape; and a shape
/// kept here is shared, so it never changes (`Rc::make_mut` copies it).
pub struct ShapeSeen {
    /// Its address, only compared.
    pub addr: std::cell::Cell<*const Shape>,
    pub shape: std::cell::RefCell<Option<Rc<Shape>>>,
    pub at: std::cell::RefCell<Vec<usize>>,
}

impl Default for ShapeSeen {
    fn default() -> ShapeSeen {
        ShapeSeen { addr: std::cell::Cell::new(std::ptr::null()), shape: Default::default(), at: Default::default() }
    }
}

impl ShapeSeen {
    /// The positions seen for the fields of `r`, if they are the same as last time.
    #[inline(always)]
    pub fn get(&self, r: &crate::value::Record) -> Option<std::cell::Ref<'_, Vec<usize>>> {
        std::ptr::eq(self.addr.get(), Rc::as_ptr(r.shape())).then(|| self.at.borrow())
    }

    /// Keeps the positions `at` of the fields of `r`.
    pub fn keep(&self, r: &crate::value::Record, at: Vec<usize>) {
        self.addr.set(Rc::as_ptr(r.shape()));
        *self.shape.borrow_mut() = Some(r.shape().clone());
        *self.at.borrow_mut() = at;
    }
}

/// `value.name(args)` (see `Op::MethodFn`).
pub struct MethodSite {
    /// The name as written (for the message when there is no such function).
    pub name: Sym,
    /// The name as a record key.
    pub key: Rc<str>,
    pub func: Callee,
    /// The number of arguments written.
    pub argc: u32,
}

/// A name of the program read by the code (`Op::Global`).
pub struct GlobalSite {
    pub name: Sym,
    /// The local names visible there (for "did you mean").
    pub scope: Scope,
    /// Its value, read when the names of the program had this stamp
    /// (`Globals::stamp`): still its value while they have it.
    pub seen: std::cell::Cell<u64>,
    pub value: std::cell::RefCell<Seen>,
    /// The address of the function of `value` (null when it is not one), to
    /// tell at once whether a call is a call of the running function. It is
    /// only compared, never followed.
    pub func: std::cell::Cell<*const crate::value::Closure>,
}

/// A value of a name of the program, as an instruction keeps it. A function
/// is kept without counting as a reference, since its code may be the code
/// that keeps it (a cycle would never be freed); values that may hold
/// functions are not kept.
#[derive(Default)]
pub enum Seen {
    #[default]
    Nothing,
    Plain(Value),
    Func(std::rc::Weak<crate::value::Closure>),
}

/// A call of a function of the group of the running function.
pub struct SiblingSite {
    /// Its position in the group.
    pub i: u32,
    /// The register of the first argument.
    pub args: Reg,
    pub argc: u32,
}

/// A call of a name of the program that surely has a value (`Op::TailCallGlobal`).
pub struct CallSite {
    /// The name: `globals[g]`.
    pub g: u32,
    /// The register of the first argument.
    pub args: Reg,
    pub argc: u32,
}

/// A constructor pattern whose parts are names or `_` (`Op::MatchCtor`).
pub struct CtorSite {
    /// The constructor, as the interpreter stores it (`CtorInfo::id`).
    pub id: Sym,
    /// For each field, the slot of its name (none for `_`).
    pub binds: Box<[Option<Reg>]>,
    /// Nothing reads the value matched once it matches (see
    /// `gen::last_uses`): when no other value shares it, its fields move
    /// to the names instead of being copied.
    pub last: bool,
}

/// A call that gives a name its own list with another element, or its own
/// dict with another key (`Op::Replace`).
pub struct ReplaceSite {
    pub func: ReplaceFn,
    /// The register of the first argument: the list, the position, then the
    /// element or the function. How many there are (3 for a list).
    pub args: Reg,
    pub argc: u32,
    /// The first register of those before the arguments that nothing reads
    /// before the call writes it.
    pub unused: Reg,
    /// The name that is the first argument and gets the result.
    pub name: ReplaceName,
}

/// Where the function called is (see `ReplaceSite`).
#[derive(Clone, Copy)]
pub enum ReplaceFn {
    /// A name of the program that surely has a value: `globals[g]`.
    Global(u32),
    /// A register: the function of `Op::Call` or of `Op::MethodFn`.
    Reg(Reg),
}

/// The name changed (see `ReplaceSite`).
#[derive(Clone, Copy)]
pub enum ReplaceName {
    Local(Reg),
    /// A name of the program, as it is stored.
    Global(Sym),
}

/// A name that gets its value with another one for one part (`Op::Change`).
pub struct ChangeSite {
    pub name: ReplaceName,
    /// The place of the name.
    pub from: Span,
    /// The way to the part, at least one step.
    pub path: Box<[ChangeStep]>,
    /// The operator of `+=`, and its place.
    pub op: Option<(BinOp, Span)>,
    /// The register of the value; `free`: a temporary one, which moves.
    pub value: Reg,
    pub free: bool,
    /// The first register of those that nothing uses here.
    pub unused: Reg,
}

pub enum ChangeStep {
    /// `.x`, and the place of `x`.
    Field(Rc<str>, Span),
    /// `[i]`: the register of `i`, its place, and the place of the whole
    /// (`grid[y]`).
    Index(Reg, Span, Span),
}

/// The fields set by `{..r a: x b: y}` (`Op::RecordSets`).
pub struct UpdateSite {
    pub keys: Box<[Rc<str>]>,
    /// The register of the value of the first one; the others follow.
    pub first: Reg,
    /// The register of `r`, copied to the record being updated.
    pub from: Reg,
    /// Nothing reads `from` after the update (see `gen::last_uses`): it is
    /// freed first, so that the record updated, when no other value shares
    /// it, changes in place instead of being copied.
    pub last: bool,
    /// The positions of `keys` in the fields of the last record updated here.
    pub seen: ShapeSeen,
}

/// Local functions written one after the other (see `compile::Stmt::Group`).
pub struct GroupSite {
    /// The slot of each named one, with its position in the group.
    pub slots: Vec<(u32, u32)>,
    pub group: Rc<[Sibling]>,
}

/// The instructions of a function or of a top-level expression, and what
/// they refer to.
#[derive(Default)]
pub struct Chunk {
    pub ops: Vec<Op>,
    /// For each instruction, the places shown by its errors (see `Op`): the
    /// first one, and a second one for the few that need two.
    pub spans: Vec<(Span, Span)>,
    /// The size of the frame: arguments, local names and temporary values.
    pub regs: usize,
    pub consts: Vec<Value>,
    /// The names of the program used.
    pub globals: Vec<GlobalSite>,
    /// Texts: names of record fields, pieces of texts.
    pub strs: Vec<Rc<str>>,
    pub pats: Vec<Pat>,
    pub shapes: Vec<Rc<Shape>>,
    pub lambdas: Vec<(Rc<FnDef>, Rc<FnCode>)>,
    pub groups: Vec<GroupSite>,
    pub fields: Vec<FieldSite>,
    pub methods: Vec<MethodSite>,
    pub siblings: Vec<SiblingSite>,
    pub calls: Vec<CallSite>,
    pub ctors: Vec<CtorSite>,
    pub updates: Vec<UpdateSite>,
    pub replaces: Vec<ReplaceSite>,
    pub changes: Vec<ChangeSite>,
    pub stops: Vec<Rc<StopInfo>>,
    pub promises: Vec<Rc<crate::compile::Promise>>,
    /// Where the instructions that choose a definition of the function are
    /// (its tests and guards, `start..end`): an error there does not show
    /// the function in the trace of calls, since its body did not start.
    pub choosing: Vec<(Pc, Pc)>,
}

impl Chunk {
    /// Checks what the loop of `run` relies on to read instructions and
    /// registers without checking each time: the chunk ends with an
    /// instruction that does not go on to the next one, every jump goes to an
    /// instruction, and every register named is a register of the frame.
    /// (A failure is a mistake of `gen`.)
    pub fn check(&self) {
        let n = self.ops.len();
        assert!(matches!(
            self.ops.last(),
            Some(
                Op::Return { .. }
                    | Op::TailCall { .. }
                    | Op::TailCallGlobal { .. }
                    | Op::TailCallSibling { .. }
                    | Op::TailCallMethod { .. }
                    | Op::NoCase { .. }
                    | Op::NoClause { .. }
                    | Op::Jump { .. }
            )
        ));
        assert_eq!(self.spans.len(), n);
        let regs = self.regs;
        // The registers `from..to` are in the frame.
        let range = |from: Reg, to: u64| assert!(from as u64 <= to && to <= regs as u64, "registers {from}..{to} of {regs}");
        let one = |r: Reg| range(r, r as u64 + 1);
        let target = |to: Pc| assert!((to as usize) < n, "a jump to {to} of {n}");
        for (pc, op) in self.ops.iter().enumerate() {
            match *op {
                Op::Move { dst, src } => {
                    one(dst);
                    one(src);
                }
                Op::Take { dst, src } => {
                    one(dst);
                    one(src);
                    assert_ne!(dst, src, "a value taken to its own register");
                }
                Op::Const { dst, k } => {
                    one(dst);
                    assert!((k as usize) < self.consts.len());
                }
                Op::Int { dst, .. }
                | Op::Captured { dst, .. }
                | Op::Global { dst, .. }
                | Op::Sibling { dst, .. }
                | Op::Closure { dst, .. }
                | Op::SetSelf { dst }
                | Op::ListNew { dst, .. }
                | Op::ListCheck { dst }
                | Op::RecordNew { dst }
                | Op::TextLit { dst, .. } => one(dst),
                Op::Group { g } => self.groups[g as usize].slots.iter().for_each(|&(slot, _)| one(slot)),
                Op::Binary { dst, a, b, .. }
                | Op::Add { dst, a, b }
                | Op::Sub { dst, a, b }
                | Op::Mul { dst, a, b }
                | Op::Index { dst, obj: a, idx: b }
                | Op::Range { dst, a, b } => {
                    one(dst);
                    one(a);
                    one(b);
                }
                Op::BinaryInt { dst, a, .. }
                | Op::AddInt { dst, a, .. }
                | Op::SubInt { dst, a, .. }
                | Op::MulInt { dst, a, .. }
                | Op::ModInt { dst, a, .. }
                | Op::DivInt { dst, a, .. }
                | Op::Unary { dst, src: a, .. }
                | Op::Try { dst, src: a }
                | Op::ListFrom { dst, src: a }
                | Op::ListPush { dst, src: a }
                | Op::ListSpread { dst, src: a }
                | Op::RecordSet { dst, src: a, .. }
                | Op::RecordSpread { dst, src: a, .. }
                | Op::TextVal { dst, src: a, .. } => {
                    one(dst);
                    one(a);
                }
                Op::Field { dst, src, site } => {
                    one(dst);
                    one(src);
                    one(self.fields[site as usize].arg);
                }
                Op::List { dst, first, n } => {
                    one(dst);
                    range(first, first as u64 + n as u64);
                }
                Op::Record { dst, shape, first } => {
                    one(dst);
                    range(first, first as u64 + self.shapes[shape as usize].len() as u64);
                }
                Op::Jump { to } | Op::Loop { to } => target(to),
                Op::ForPrep { list, .. } => one(list),
                Op::ForRange { list, a, b } => {
                    range(list, list as u64 + 2);
                    one(a);
                    one(b);
                }
                Op::ForNext { list, dst, to } | Op::ForTurn { list, dst, to } => {
                    range(list, list as u64 + 2);
                    one(dst);
                    target(to);
                }
                Op::SetGlobal { src, .. } => one(src),
                Op::Replace { site, done } => {
                    target(done);
                    let s = &self.replaces[site as usize];
                    range(s.args, s.args as u64 + s.argc as u64);
                    assert!(s.unused < s.args, "unused registers before the arguments");
                    if let ReplaceFn::Reg(f) = s.func {
                        one(f);
                    }
                    if let ReplaceName::Local(slot) = s.name {
                        one(slot);
                        assert!(slot < s.args, "a name after the arguments");
                    }
                }
                Op::SetItem { list, idx, src, .. } | Op::ItemOp { list, idx, src, .. } => {
                    one(list);
                    one(idx);
                    one(src);
                    assert!(list != idx && list != src, "an index or a value in the name changed");
                    assert!(matches!(self.ops.get(pc + 1), Some(Op::Change { .. })), "a change to go on with");
                    assert!(pc + 2 < n, "an instruction after a change");
                }
                Op::Change { site } => {
                    let s = &self.changes[site as usize];
                    one(s.value);
                    let mut read = vec![s.value];
                    for step in s.path.iter() {
                        if let ChangeStep::Index(r, ..) = step {
                            one(*r);
                            read.push(*r);
                        }
                    }
                    if let ReplaceName::Local(slot) = s.name {
                        one(slot);
                        assert!(!read.contains(&slot), "an index or a value in the name changed");
                    }
                    assert!(s.unused as usize <= regs && read.iter().all(|r| *r < s.unused), "a register both used and unused");
                }
                Op::JumpIf { cond, to, .. } => {
                    one(cond);
                    target(to);
                }
                Op::JumpCmp { a, b, to, .. } | Op::LoopCmp { a, b, to, .. } => {
                    one(a);
                    one(b);
                    target(to);
                }
                Op::JumpCmpInt { a, to, .. } | Op::LoopCmpInt { a, to, .. } => {
                    one(a);
                    target(to);
                }
                Op::Match { src, fail, .. } => {
                    one(src);
                    target(fail);
                }
                Op::MatchCtor { src, site, fail } => {
                    one(src);
                    target(fail);
                    self.ctors[site as usize].binds.iter().flatten().for_each(|&slot| one(slot));
                }
                Op::RecordSets { dst, site } => {
                    one(dst);
                    let s = &self.updates[site as usize];
                    range(s.first, s.first as u64 + s.keys.len() as u64);
                }
                Op::CallGlobal { argc, dst, g, args } => {
                    one(dst);
                    assert!((g as usize) < self.globals.len());
                    range(args, args as u64 + argc as u64);
                    assert!(dst < args, "a result before the frame of the call");
                }
                Op::TailCallGlobal { site, .. } => {
                    let s = &self.calls[site as usize];
                    range(s.args, s.args as u64 + s.argc as u64);
                }
                Op::Let { src, .. } | Op::NoCase { src } | Op::Return { src, .. } => one(src),
                Op::NoClause { argc } => assert!(argc as usize <= regs),
                Op::Broken { p } => self.promises[p as usize].shown.iter().for_each(|(_, s)| {
                    if let crate::compile::Shown::Local(slot) = s {
                        one(*slot);
                    }
                }),
                Op::TryOr { dst, src, to } => {
                    one(dst);
                    one(src);
                    target(to);
                }
                Op::Stop { .. } => {}
                Op::Call { dst, f, argc } => {
                    one(dst);
                    assert!(dst <= f, "a result before the frame of the call");
                    range(f, f as u64 + 1 + argc as u64);
                }
                Op::TailCall { f, argc, .. } => range(f, f as u64 + 1 + argc as u64),
                Op::CallSibling { dst, site } => {
                    one(dst);
                    let s = &self.siblings[site as usize];
                    assert!(dst < s.args, "a result before the frame of the call");
                    range(s.args, s.args as u64 + s.argc as u64);
                }
                Op::TailCallSibling { site, .. } => {
                    let s = &self.siblings[site as usize];
                    range(s.args, s.args as u64 + s.argc as u64);
                }
                Op::MethodFn { site, f } | Op::TailCallMethod { site, f, .. } => {
                    range(f, f as u64 + 2 + self.methods[site as usize].argc as u64);
                }
                Op::CallMethod { dst, site, f } => {
                    one(dst);
                    assert!(dst <= f, "a result before the frame of the call");
                    range(f, f as u64 + 2 + self.methods[site as usize].argc as u64);
                }
            }
        }
    }

    /// The place of the instruction at `pc`.
    #[inline(never)]
    pub fn span(&self, pc: usize) -> Span {
        self.spans[pc].0
    }

    /// The second place of the instruction at `pc` (see `Op`).
    #[inline(never)]
    pub fn span2(&self, pc: usize) -> Span {
        self.spans[pc].1
    }

    /// Whether the instruction at `pc` chooses a definition (see `choosing`).
    pub fn chooses(&self, pc: usize) -> bool {
        self.choosing.iter().any(|&(start, end)| (start as usize..end as usize).contains(&pc))
    }
}

/// For `Op::JumpCmp`: whether a comparison `op` of whole numbers jumps when
/// it is `when`, for each order of its operands (bit 0: less, 1: equal, 2: greater).
pub fn jumps(op: BinOp, when: bool) -> u8 {
    let holds = |o: std::cmp::Ordering| match op {
        BinOp::Eq => o.is_eq(),
        BinOp::Ne => o.is_ne(),
        BinOp::Lt => o.is_lt(),
        BinOp::Le => o.is_le(),
        BinOp::Gt => o.is_gt(),
        _ => o.is_ge(),
    };
    [std::cmp::Ordering::Less, std::cmp::Ordering::Equal, std::cmp::Ordering::Greater]
        .iter()
        .enumerate()
        .map(|(i, &o)| u8::from(holds(o) == when) << i)
        .sum()
}

#[cfg(test)]
pub mod tests {
    use super::Op;
    use crate::interp::{Interp, Mode};

    /// The name of each kind of instruction, in the order of `kind`.
    const KINDS: [&str; 72] = [
        "Move",
        "Const",
        "Captured",
        "Global",
        "Sibling",
        "Closure",
        "Group",
        "SetSelf",
        "Binary",
        "BinaryInt",
        "Add",
        "AddInt",
        "SubInt",
        "Unary",
        "Index",
        "Range",
        "Try",
        "Field",
        "List",
        "ListNew",
        "ListFrom",
        "ListPush",
        "ListSpread",
        "ListCheck",
        "Record",
        "RecordNew",
        "RecordSet",
        "RecordSets",
        "RecordSpread",
        "TextLit",
        "TextVal",
        "Jump",
        "JumpIf",
        "JumpCmp",
        "JumpCmpInt",
        "Match",
        "MatchCtor",
        "Let",
        "NoCase",
        "NoClause",
        "Stop",
        "Call",
        "TailCall",
        "CallGlobal",
        "TailCallGlobal",
        "CallSibling",
        "TailCallSibling",
        "MethodFn",
        "CallMethod",
        "TailCallMethod",
        "Return",
        "Take",
        "Loop",
        "ForPrep",
        "ForNext",
        "SetGlobal",
        "Replace",
        "Change",
        "TryOr",
        "Broken",
        "Int",
        "Sub",
        "Mul",
        "MulInt",
        "ModInt",
        "DivInt",
        "ForRange",
        "ForTurn",
        "LoopCmp",
        "LoopCmpInt",
        "SetItem",
        "ItemOp",
    ];

    /// The number of the kind of `op` in `KINDS` (a new instruction must be added to both).
    fn kind(op: &Op) -> usize {
        match op {
            Op::Move { .. } => 0,
            Op::Const { .. } => 1,
            Op::Captured { .. } => 2,
            Op::Global { .. } => 3,
            Op::Sibling { .. } => 4,
            Op::Closure { .. } => 5,
            Op::Group { .. } => 6,
            Op::SetSelf { .. } => 7,
            Op::Binary { .. } => 8,
            Op::BinaryInt { .. } => 9,
            Op::Add { .. } => 10,
            Op::AddInt { .. } => 11,
            Op::SubInt { .. } => 12,
            Op::Unary { .. } => 13,
            Op::Index { .. } => 14,
            Op::Range { .. } => 15,
            Op::Try { .. } => 16,
            Op::Field { .. } => 17,
            Op::List { .. } => 18,
            Op::ListNew { .. } => 19,
            Op::ListFrom { .. } => 20,
            Op::ListPush { .. } => 21,
            Op::ListSpread { .. } => 22,
            Op::ListCheck { .. } => 23,
            Op::Record { .. } => 24,
            Op::RecordNew { .. } => 25,
            Op::RecordSet { .. } => 26,
            Op::RecordSets { .. } => 27,
            Op::RecordSpread { .. } => 28,
            Op::TextLit { .. } => 29,
            Op::TextVal { .. } => 30,
            Op::Jump { .. } => 31,
            Op::JumpIf { .. } => 32,
            Op::JumpCmp { .. } => 33,
            Op::JumpCmpInt { .. } => 34,
            Op::Match { .. } => 35,
            Op::MatchCtor { .. } => 36,
            Op::Let { .. } => 37,
            Op::NoCase { .. } => 38,
            Op::NoClause { .. } => 39,
            Op::Stop { .. } => 40,
            Op::Call { .. } => 41,
            Op::TailCall { .. } => 42,
            Op::CallGlobal { .. } => 43,
            Op::TailCallGlobal { .. } => 44,
            Op::CallSibling { .. } => 45,
            Op::TailCallSibling { .. } => 46,
            Op::MethodFn { .. } => 47,
            Op::CallMethod { .. } => 48,
            Op::TailCallMethod { .. } => 49,
            Op::Return { .. } => 50,
            Op::Take { .. } => 51,
            Op::Loop { .. } => 52,
            Op::ForPrep { .. } => 53,
            Op::ForNext { .. } => 54,
            Op::SetGlobal { .. } => 55,
            Op::Replace { .. } => 56,
            Op::Change { .. } => 57,
            Op::TryOr { .. } => 58,
            Op::Broken { .. } => 59,
            Op::Int { .. } => 60,
            Op::Sub { .. } => 61,
            Op::Mul { .. } => 62,
            Op::MulInt { .. } => 63,
            Op::ModInt { .. } => 64,
            Op::DivInt { .. } => 65,
            Op::ForRange { .. } => 66,
            Op::ForTurn { .. } => 67,
            Op::LoopCmp { .. } => 68,
            Op::LoopCmpInt { .. } => 69,
            Op::SetItem { .. } => 70,
            Op::ItemOp { .. } => 71,
        }
    }

    thread_local! {
        /// The kinds of instructions run by this thread (bit `kind`).
        static SEEN: std::cell::Cell<u128> = const { std::cell::Cell::new(0) };
    }

    /// Called by `run` before each instruction, in tests.
    pub fn saw(op: &Op) {
        SEEN.with(|s| s.set(s.get() | 1 << kind(op)));
    }

    /// The kinds of instructions this thread did not run.
    fn not_seen() -> Vec<&'static str> {
        let seen = SEEN.with(|s| s.get());
        KINDS.iter().enumerate().filter(|&(i, _)| seen & 1 << i == 0).map(|(_, k)| *k).collect()
    }

    #[test]
    fn instructions_stay_small() {
        assert!(std::mem::size_of::<super::Op>() <= 16, "{}", std::mem::size_of::<super::Op>());
    }

    /// The value of the last line of `code`, or its error (with its code).
    fn run(code: &str) -> String {
        let file = crate::source::add("vm.ry", code);
        let items = crate::parser::parse(crate::lexer::lex(code, file).unwrap()).unwrap();
        let mut it = Interp::new();
        match it.exec_items(&items, Mode::Run) {
            Ok(v) => v.map(|v| v.repr()).unwrap_or_default(),
            Err(d) => {
                // The functions of a short trace.
                let names: Vec<&str> = d.trace.iter().take_while(|_| d.trace.len() <= 8).map(|(name, _)| name.as_str()).collect();
                format!("error[{}] {} {}", d.code, d.trace.len(), names.join(" ")).trim_end().to_string()
            }
        }
    }

    /// Runs `code` as under the debugger, reading the stack at each place where
    /// it may pause: its value and how many places (see `debug` for the real one).
    fn debug(code: &str) -> String {
        use crate::diagnostic::{Diagnostic, Fallible};
        use crate::source::Span;
        use crate::value::Value;
        use std::rc::Rc;
        #[derive(Default)]
        struct Stops(Rc<std::cell::Cell<usize>>);
        impl crate::watcher::Watcher for Stops {
            fn turn(&mut self, _: Span) {}
            fn stop(&mut self, it: &mut Interp, _: Span, info: &Rc<crate::compile::StopInfo>, base: usize) {
                self.0.set(self.0.get() + 1);
                for (_, slot) in &info.names {
                    let _ = it.stack_values().get(base + *slot as usize).map(|v| v.repr());
                }
            }
            fn call(&mut self, it: &mut Interp, _: &Value, _: Option<u32>, base: usize, argc: usize, _: Span) -> Fallible<()> {
                let _ = it.stack_values().get(base..base + argc).map(<[Value]>::to_vec);
                Ok(())
            }
            fn returned(&mut self, _: &mut Interp, r: Fallible<Value>) -> Fallible<Value> {
                r
            }
            fn error(&mut self, _: &mut Interp, d: Box<Diagnostic>) -> Box<Diagnostic> {
                d
            }
        }
        let stops = Stops::default();
        let count = stops.0.clone();
        let file = crate::source::add("debugged.ry", code);
        let items = crate::parser::parse(crate::lexer::lex(code, file).unwrap()).unwrap();
        let mut it = Interp::new();
        it.watched = true;
        it.steps_left = 0;
        it.debugger = Some(Box::new(stops));
        let r = match it.exec_items(&items, Mode::Run) {
            Ok(v) => format!("ok {}", v.map(|v| v.repr()).unwrap_or_default()),
            Err(d) => format!("error[{}]", d.code),
        };
        format!("{r}, stops {}", count.get())
    }

    /// Programs that go through every kind of instruction: run under Miri
    /// (`cargo +nightly miri test -p rythme-vm --lib vm`), they check the unsafe code of `run`.
    #[test]
    fn programs_run_through_the_registers() {
        let cases = [
            ("fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)\nfib(12)", "144"),
            // A list changed where it is, or copied when it is shared.
            (
                "fn f(xs)\n  old = xs\n  for i in 0..2 do xs = set_at(xs i i * 7)\n  for i in 0..1 do xs = xs.update_at(i fn(x) = x + len(xs))\n  [old xs]\nend\n\
                 a = [1 2 3]\nb = a\nfor i in 0..1 do a = set_at(a i [a])\n[f(b) a b]",
                "[[[1 2 3] [3 10 14]] [[[1 2 3]] [[[[1 2 3]] 2 3]] 3] [1 2 3]]",
            ),
            // One part of a value, where it is or in a copy; loops left early.
            (
                "fn f(p)\n  old = p\n  p.x = [1 2 3]\n  p.x[-1] += p.n\n  for i in 0..5 do\n    if i == 1 then continue\n    if i > 2 then break\n    p.x[i] = [i]\n  end\n  \
                 p.d[\"k\"] = p.x\n  [old p]\nend\nf({n: 4 d: dict()})",
                "[{n: 4 d: dict()} {n: 4 d: dict(\"k\" => [[0] 2 [2]]) x: [[0] 2 [2]]}]",
            ),
            ("fn f(a b = a + 1 c = [a b]) = [a b c]\n[f(1) f(1 5) f(1 5 0) map([7] f)]", "[[1 2 [1 2]] [1 5 [1 5]] [1 5 0] [[7 8 [7 8]]]]"),
            ("xs = [1 2]\nxs[2] = 0", "error[E007] 0"),
            // Loops in the frame of their function, and names that change.
            (
                "total = 0\nfor x in [1 2 3] do total += x\nfor k v in dict([[\"a\" 1]]) do total += v\nfor [a b] in [[1 2]] do total += a * b\n\
                 fn first(xs)\n  i = 0\n  while i < len(xs) do\n    if xs[i] > 1 then return [i xs[i]]\n    i += 1\n  end\n  None\nend\n\
                 [total first([1 5]) first([])]",
                "[9 [1 5] None]",
            ),
            // The instructions of the most common loops, with whole numbers, `Float`s and large numbers.
            (
                "fn f(n)\n  xs = [0 0.5 9223372036854775807 0]\n  old = [xs]\n  s = 0\n  for i in 0..n do\n    xs[0] += i * i - 1\n    xs[1] *= 2.0\n    xs[2] += 1\n    xs[-1] = [i]\n    \
                 x = i\n    while x != 0 do x = if x % 2 == 0 then x // 2 else x - 1\n    s = s + i % 3 * i // 2\n  end\n  k = 0\n  while k < n do k += 1\n  \
                 t = 1.5\n  while t < n do t = t * t - 0.25 + t\n  c = s * 2 - k\n  for i in 5..1 do c = i\n  for i in 9223372036854775806..9223372036854775807 do c -= i\n  [xs old c t]\nend\nf(4)",
                "[[25 16.0 9223372036854775812 [4]] [[0 0.5 9223372036854775807 0]] -18446744073709551609 15.5]",
            ),
            ("fn f(xs)\n  for i in 0..2 do xs[i] = i\n  xs\nend\nf([7 8])", "error[E007] 1 f"),
            ("fn count(0, acc) = acc\nfn count(n, acc) = count(n - 1, acc + 1)\ncount(300, 0)", "300"),
            ("fn add(n) = fn(x) = x + n\nmap([1 2 3], add(10))", "[11 12 13]"),
            ("type T = L | N(l, v, r)\nfn ins(L, x) = N(L, x, L)\nfn ins(N(l, v, r), x) = if x < v then N(ins(l, x), v, r) else N(l, v, ins(r, x))\nfn sum(L) = 0\nfn sum(N(l, v, r)) = sum(l) + v + sum(r)\nsum(fold([5 3 8 1], L, ins))", "17"),
            ("r = {a: 1 b: [2]}\ns = {..r, a: r.a + 1, c: \"x{r.b}\"}\n[s, s.c, s[\"a\"]]", "[{a: 2 b: [2] c: \"x[2]\"} \"x[2]\" 2]"),
            ("fn f(xs)\n  [a, ..rest] = xs\n  m = match a\n    0 -> \"zero\"\n    k if k > 1 -> \"big {k}\"\n    _ -> \"one\"\n  end\n  [m, ..rest, len(rest)]\nend\nf([2 7 9])", "[\"big 2\" 7 9 2]"),
            ("fn even(0) = true\nfn even(n) = odd(n - 1)\nfn odd(0) = false\nfn odd(n) = even(n - 1)\n[even(10), odd(7), not even(3)]", "[true true true]"),
            ("fn g(n)\n  fn a(0) = 0\n  fn a(k) = b(k - 1) + 1\n  fn b(k) = a(k)\n  a(n)\nend\n[g(20), 1..3, [1 2] |> sum, (\"ab\" |> upper)]", "[20 [1 2 3] 3 \"AB\"]"),
            ("fn h(x) = Some(x)?\nfn k(x) = None?\n[h(1), k(2)]", "[1 None]"),
            ("fn bad(n) = n - \"a\"\nfn outer(n) = 1 + bad(n)\nouter(1)", "error[E005] 2 bad outer"),
            ("fn deep(n) = 1 + deep(n + 1)\ndeep(0)", "error[E014] 40"),
            (
                "fn outer(n)\n  fn a(k) = k + 1\n  fn b(k) = map([k, n], a)\n  go = fn(k) = if k == 0 then 0 else go(k - 1)\n  [b(n), go(3)]\nend\n\
                 fn app(f, x) = f(x) * x\nfn up(r) = r.go(\"ab\")\nfn pick(b, x) = if b then x * 2 else x == 3\n\
                 fn ends(xs, r) = [[..xs, 1], {a: len(xs), ..r}, {..r, b: 2, c: 3}]\nfn firsts([a, ..rest]) = a\nfn firsts([]) = 0\n\
                 [outer(4), app(fn(x) = x + 1, 5), up({go: upper}), {go: lower}.go(\"CD\"), pick(true, 4), pick(false, 3), ends([7], {b: 1}), firsts([5 6]), firsts([])]",
                "[[[5 5] 0] 30 \"AB\" \"cd\" 8 true [[7 1] {a: 1 b: 1} {b: 2 c: 3}] 5 0]",
            ),
            ("fn f(0) = 1\nfn g(n) = f(n) + 1\ng(2)", "error[E006] 1 g"),
            // The positions of fields kept by the instructions that read and update them.
            (
                "rs = [{a: 1 b: 0} {a: 2 b: 0} {b: 5 a: 3}]\n[fold(rs, 0, fn(acc, r) = acc + r.a), fold(1..3, {n: 0 m: 1}, fn(s, i) = {..s, n: s.n + i})]",
                "[6 {n: 6 m: 1}]",
            ),
            // Promises: a result checked wherever the function ends, and the
            // parameters as the call gave them.
            (
                "fn half(n)\n  requires n % 2 == 0\n  ensures result * 2 == n\n  n = n // 2\n  n\nend\n\
                 fn f(xs, k)\n  ensures result == None or k > 0\n  ensures not (result == [k])\n  for x in xs do\n    invariant k >= 0\n    if x > 9 then return [x]\n  end\n  \
                 while k < 2 do\n    invariant k < 3\n    k += 1\n  end\n  y = first(xs)?\n  k = Some(y + k)?\n  if k > 4 then k else [k ..xs]\nend\n\
                 [half(6) f([] 1) f([1 10] 1) f([1 2] 1) f([3 4] 1)]",
                "[3 None [10] [3 1 2] 5]",
            ),
            ("fn half(n)\n  requires n % 2 == 0\n  n // 2\nend\nfn g(n) = half(n) + 1\ng(3)", "error[E029] 1 g"),
            ("fn g(n)\n  ensures result > n\n  n\nend\nfn h(n) = g(n) + 1\nh(3)", "error[E029] 2 g h"),
            ("type Age = Age(v) where v >= 0\nfn f(n) = Age(n)\nfn g(n) = Age(n).v\n[f(1) g(2) map([3] Age)]", "[Age(1) 2 [Age(3)]]"),
            ("type Age = Age(v) where v >= 0\nfn f(n) = Age(n)\nf(-1)", "error[E029] 0"),
            ("x = Some(2)\nmatch x\n  None -> 0\nend", "error[E006] 0"),
            // Functions of a group that call each other last, in one frame;
            // the trace of an error names the one that failed.
            ("fn g(n)\n  fn a(k) = if k == 0 then [1 2][k + 7] else b(k - 1)\n  fn b(k) = 1 * c(k)\n  fn c(k) = a(k)\n  fn d(k) = c(k)\n  1 + d(n)\nend\ng(3)", "error[E007] 5 a b b b g"),
            // Functions entered in the loop that end with a call of something
            // else: a built-in function that calls back, a function that lacks
            // an argument, a constructor with a condition, a function with a
            // larger frame; the stack grows meanwhile.
            (
                "fn wide(a b)\n  c = [a b]\n  d = [c c]\n  [d ..map([1 2] fn(x) = [x a b ..c])]\nend\nfn deep(n) = if n == 0 then [] else [n ..deep(n - 1)]\n\
                 fn some(a b = [a]) = [b ..deep(a)]\ntype Age = Age(v) where v >= 0\nfn m(xs) = map(xs fn(x) = len(deep(x * 9)))\nfn d(n) = some(n)\nfn w(n) = wide(n [n])\n\
                 fn g(n) = Age(n)\nfn t(n) = n > 1 and len(d(n)) > 2\nfn f(n)\n  a = [m([n 5]) d(n) w(n) g(n) t(n) t(n + 2)]\n  a\nend\n[len(f(2)) f(1)]",
                "[6 [[9 45] [[1] 1] [[[1 [1]] [1 [1]]] [1 1 [1] 1 [1]] [2 1 [1] 1 [1]]] Age(1) false true]]",
            ),
            ("fn up(xs i) = xs[i]\nfn d(a b = up(a 7)) = [a b]\nfn mid(n) = d([n])\nfn top(n) = [mid(n)]\ntop(1)", "error[E007] 3 up d top"),
            ("fn bad(x) = x.a + [][3]\nfn m(xs) = map(xs bad)\nfn top(n) = 1 + sum(m([{a: n}]))\ntop(1)", "error[E007] 2 bad top"),
            (
                "fn g(n)\n  fn a(k) = if k == 0 then b(1 2 3) else a(k - 1)\n  fn b(x y z) = [x y z ..map([k(x)] fn(v) = v + y)]\n  fn k(x) = if x > 5 then x else k(x + 1)\n  [a(n) k(n)]\nend\ng(3)",
                "[[1 2 3 8] 6]",
            ),
            // Values moved at their last use (`Take`, `CtorSite::last`,
            // `UpdateSite::last`): those still read elsewhere stay as they are.
            (
                "type T = L | N(l, v, r)\nfn ins(L, x) = N(L, x, L)\nfn ins(N(l, v, r), x) = if x < v then N(ins(l, x), v, r) else N(l, v, ins(r, x))\n\
                 fn up(s) = [{..s, a: s.a + 1}, s]\nfn keep(N(l, v, r)) = [l, N(l, v, r)]\nt = fold([2 1 3], L, ins)\nu = ins(t, 0)\n\
                 [t, keep(t), up({a: 1 b: 2}), map([1 2], fn(i) = {..{a: i, b: [i]}, a: i + 1}), u == t]",
                "[N(N(L 1 L) 2 N(L 3 L)) [N(L 1 L) N(N(L 1 L) 2 N(L 3 L))] [{a: 2 b: 2} {a: 1 b: 2}] [{a: 2 b: [1]} {a: 3 b: [2]}] false]",
            ),
        ];
        // More stack than the budget of nested calls (4 MB), as `rythme` has.
        let runs = std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(move || {
                let got = cases.map(|(code, _)| run(code));
                // The places where the debugger pauses, with what it reads there.
                let debugged = debug(cases[14].0);
                (got, debugged, not_seen())
            })
            .unwrap();
        let (got, debugged, missing) = runs.join().unwrap();
        assert!(debugged.starts_with("ok [20 [1 2 3] 3 \"AB\"], stops "), "{debugged}");
        for ((code, expected), got) in cases.iter().zip(got) {
            assert_eq!(&got, expected, "{code}");
        }
        assert!(missing.is_empty(), "instructions that no program runs: {missing:?}");
    }
}
