//! The MIR: blocks of simple instructions, where each value is computed at
//! one place (SSA). `docs/architecture/COMPILER.md` tells its choices.

use std::rc::Rc;

use crate::hir::{Const, FnId, Global, GlobalId, Step, TypeDef};
use crate::syntax::{BinOp, FnDef, Num, PromiseKind, Span, Sym, Ty, UnOp, BOOL, FLOAT, INT, LIST, NUMBER, RECORD, TEXT};
use crate::types::only;

/// A value, computed at one place of the code.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Val(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Block(pub u32);

/// A file: `bodies[FnId]`, then its lines outside of any function.
#[derive(Clone)]
pub struct Module {
    pub bodies: Vec<Body>,
    pub globals: Vec<Global>,
    /// The functions of the top level: they exist before the first line runs.
    pub defs: Vec<(GlobalId, FnId)>,
    pub top: Vec<Body>,
    pub types: Vec<TypeDef>,
    pub tests: Vec<(Rc<str>, Body)>,
}

#[derive(Clone)]
pub struct Body {
    /// The definition as written (`help(f)`, the debugger, the list of
    /// calls); none for a line outside of any function.
    pub def: Option<Rc<FnDef>>,
    /// See `hir::Function::group`.
    pub group: Vec<FnId>,
    /// The types of the values taken from the function around.
    pub captures: Vec<Ty>,
    /// `starts[0]` is `Block(0)`, where a call with all its arguments starts:
    /// they are its parameters. `starts[n]`: where a call with `n` arguments
    /// less starts, when the last parameters have default values.
    pub starts: Vec<Block>,
    pub blocks: Vec<BlockData>,
    pub vals: Vec<ValData>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct ValData {
    /// What is certain; `Ty::Any` otherwise.
    pub ty: Ty,
    /// The name of the program that has this value (debugger, messages).
    pub name: Option<Sym>,
}

/// Instructions without a jump between them, then one way out.
#[derive(Clone)]
pub struct BlockData {
    /// What the blocks that jump here give (instead of a "phi").
    pub params: Vec<Val>,
    pub insts: Vec<Inst>,
    pub end: End,
}

#[derive(Clone)]
pub struct Inst {
    pub out: Val,
    pub op: Op,
    /// The place of its error, and the second one when there are two.
    pub span: (Span, Span),
}

#[derive(Clone)]
pub enum Op {
    Const(Const),
    Captured(u32),
    /// A function of the running function's group, with the values already
    /// taken; the running function itself when it is alone.
    Sibling(FnId),
    /// `true`: it surely has a value (otherwise E003).
    Global(GlobalId, bool),
    /// Does this name of the program have a value?
    Defined(GlobalId),
    SetGlobal(GlobalId, Val),
    Closure(FnId, Vec<Val>),
    /// Places: the whole, the operand.
    Unary(UnOp, Val),
    /// Never `and` nor `or`: they are jumps. Place: the operator.
    Binary(BinOp, Val, Val),
    Range(Val, Val),
    /// Places: the whole, the index.
    Index(Val, Val),
    /// A question of a pattern, of `x.f` or of `x?`.
    Test(Val, Test),
    /// The field of a value that has it: a `Test` just said so.
    Field(Val, Sym),
    /// The part `i` of a variant or of a list: a `Test` said that it exists.
    Part(Val, u32),
    /// What is left: the list after its first `i` elements, the text after
    /// its first `i` bytes. A `Test` said that they exist.
    Rest(Val, u32),
    List(Vec<Val>),
    /// A list being built, and more. Places: the list (E023), the item (E005).
    Append(Val, Val, Spread),
    /// The same list, or E023 when it is too long.
    Sized(Val),
    /// Different names.
    Record(Vec<(Sym, Val)>),
    /// A record being built, with these fields; then with those of another
    /// one (E005): what comes last wins.
    With(Val, Vec<(Sym, Val)>),
    Merge(Val, Val),
    /// A text made of these values, as they are shown (E023).
    Text(Vec<Val>),
    Call(Callee, Vec<Val>),
    /// The list that a `for` with this many names goes through: the pairs of
    /// a dict, the elements of a set. Places: the value (E005), the `for` (E004).
    Items(Val, u8),
    /// One more turn of a loop: the limit of steps, the debugger.
    Turn,
    /// `from` with another value at the end of `path`. Everything is
    /// checked first: after an error, nothing has changed. Places: the whole,
    /// `from`; the others are in the path.
    Change {
        from: Val,
        path: Vec<Step<Val>>,
        op: Option<(BinOp, Span)>,
        value: Val,
    },
}

#[derive(Clone, Debug)]
pub enum Test {
    /// A record.
    Record,
    /// A record that has this field.
    Key(Sym),
    /// A record, or a variant, that has this field.
    Field(Sym),
    /// Made by this constructor, with this many parts.
    Ctor(Sym, u32),
    /// A list of `n` elements, or of at least `n`.
    List {
        n: u32,
        more: bool,
    },
    /// Equal to this value, as a pattern says it.
    Same(Const),
    Between(Num, Num),
    /// A text that starts with this one.
    Starts(Rc<str>),
    /// A function, of the program or of the language, or a constructor.
    Callable,
    /// `Some(x)` or `Ok(x)` of the language.
    Good,
    /// `None` or `Err(e)` of the language.
    Bad,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spread {
    One,
    All,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Callee {
    /// A function of the file, known, with the right number of arguments.
    Fn(FnId),
    /// A function of the running function's group (see `Op::Sibling`).
    Sibling(FnId),
    /// A function of the language, by its place in the table.
    Native(u32),
    /// What this value is, is known when the call runs.
    Val(Val),
}

#[derive(Clone)]
pub struct Goto {
    pub to: Block,
    pub args: Vec<Val>,
}

#[derive(Clone)]
pub enum End {
    Goto(Goto),
    /// The value is a Bool, or E005 at the place.
    If(Val, Goto, Goto, Span),
    /// The element of `list` at the position `at`: `body` receives it, then
    /// the next position, then its arguments; or `done` after the last one.
    Next {
        list: Val,
        at: Val,
        body: Goto,
        done: Goto,
    },
    Return(Val),
    /// The call replaces the function: the stack does not grow. `test`: it is
    /// the right side of `and` or `or`, its result is a Bool or E005.
    TailCall {
        f: Callee,
        args: Vec<Val>,
        test: bool,
        span: Span,
    },
    /// The program stops.
    Fail(Why, Val, Span),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// E006: no case of a `match` for this value.
    NoCase,
    /// E006: `pattern = value`, a `for`.
    NoMatch,
    /// E006: no definition for these arguments (a list). Shown at the call.
    NoClause,
    /// E010: neither a field nor a function.
    NoField(Sym),
    /// E003: `x.f(a)` without a function `f`.
    NoMethod(Sym),
    /// E016: `?` on something else than an Option or a Result.
    NotWrapped,
    /// E016: `?` outside of a function.
    Outside,
    /// E029: a promise, with the names it reads and their values: a list of
    /// `[name value]`. A `requires` is shown at the call.
    Broken(PromiseKind),
    /// E029: the condition of the type of this constructor, on this list of
    /// fields. (Constructors see to it themselves, but in machine code.)
    Rule(Sym),
}

/// What an instruction does besides giving its value, from the least to the most.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Effect {
    /// Nothing: when nobody reads its value, it can go; it can also move, as
    /// long as it stays after the `Test` that allows it.
    None,
    /// It reads a name of the program: it can go, but not cross what acts.
    Reads,
    /// It may stop the program with an error: it stays, and in its place
    /// among those that act.
    Fails,
    /// It writes, reads the world, changes a name, calls something.
    Acts,
}

impl Op {
    /// `ty`: the types of the values read, which make some errors impossible.
    pub fn effect<'t>(&self, ty: impl Fn(Val) -> &'t Ty) -> Effect {
        let is = |v: Val, kinds| only(ty(v), kinds);
        let safe = |yes| if yes { Effect::None } else { Effect::Fails };
        match self {
            Op::Const(_) | Op::Captured(_) | Op::Sibling(_) | Op::Closure(..) | Op::List(_) | Op::Record(_) | Op::With(..) => Effect::None,
            Op::Test(..) | Op::Field(..) | Op::Part(..) | Op::Rest(..) | Op::Append(_, _, Spread::One) => Effect::None,
            Op::Global(_, true) | Op::Defined(_) => Effect::Reads,
            Op::Unary(UnOp::Not, x) => safe(is(*x, BOOL)),
            Op::Unary(UnOp::Neg, x) => safe(is(*x, NUMBER)),
            Op::Binary(op, a, b) => safe(match op {
                BinOp::Eq | BinOp::Ne => true,
                // (`nan` cannot be compared.)
                BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => is(*a, INT) && is(*b, INT) || is(*a, TEXT) && is(*b, TEXT),
                // (Two whole numbers may give one that is too large.)
                BinOp::Add | BinOp::Sub | BinOp::Mul => is(*a, NUMBER) && is(*b, NUMBER) && (is(*a, FLOAT) || is(*b, FLOAT)),
                _ => false,
            }),
            Op::Merge(_, x) => safe(is(*x, RECORD)),
            Op::Items(x, n) => safe(is(*x, LIST) && *n == 1),
            Op::Call(..) | Op::SetGlobal(..) | Op::Turn => Effect::Acts,
            Op::Global(_, false) | Op::Range(..) | Op::Index(..) | Op::Append(..) | Op::Sized(_) | Op::Text(_) | Op::Change { .. } => {
                Effect::Fails
            }
        }
    }

    /// Calls `f` on each value it reads.
    pub fn each(&mut self, f: &mut dyn FnMut(&mut Val)) {
        match self {
            Op::Const(_) | Op::Captured(_) | Op::Sibling(_) | Op::Global(..) | Op::Defined(_) | Op::Turn => {}
            Op::SetGlobal(_, a)
            | Op::Unary(_, a)
            | Op::Test(a, _)
            | Op::Field(a, _)
            | Op::Part(a, _)
            | Op::Rest(a, _)
            | Op::Sized(a)
            | Op::Items(a, _) => f(a),
            Op::Binary(_, a, b) | Op::Range(a, b) | Op::Index(a, b) | Op::Append(a, b, _) | Op::Merge(a, b) => {
                f(a);
                f(b);
            }
            Op::Closure(_, vs) | Op::List(vs) | Op::Text(vs) => vs.iter_mut().for_each(f),
            Op::Record(fields) => fields.iter_mut().for_each(|(_, v)| f(v)),
            Op::With(r, fields) => {
                f(r);
                fields.iter_mut().for_each(|(_, v)| f(v));
            }
            Op::Call(callee, args) => {
                callee.each(f);
                args.iter_mut().for_each(f);
            }
            Op::Change { from, path, value, .. } => {
                f(from);
                path.iter_mut().for_each(|s| {
                    if let Step::Index(i, ..) = s {
                        f(i);
                    }
                });
                f(value);
            }
        }
    }

    pub fn reads(&self) -> Vec<Val> {
        let mut out = Vec::new();
        self.clone().each(&mut |v| out.push(*v));
        out
    }
}

impl Callee {
    fn each(&mut self, f: &mut dyn FnMut(&mut Val)) {
        if let Callee::Val(v) = self {
            f(v);
        }
    }
}

impl End {
    pub fn gotos(&self) -> Vec<&Goto> {
        match self {
            End::Goto(g) => vec![g],
            End::If(_, a, b, _) => vec![a, b],
            End::Next { body, done, .. } => vec![body, done],
            End::Return(_) | End::TailCall { .. } | End::Fail(..) => vec![],
        }
    }

    pub fn gotos_mut(&mut self) -> Vec<&mut Goto> {
        match self {
            End::Goto(g) => vec![g],
            End::If(_, a, b, _) => vec![a, b],
            End::Next { body, done, .. } => vec![body, done],
            End::Return(_) | End::TailCall { .. } | End::Fail(..) => vec![],
        }
    }

    /// Calls `f` on each value it reads itself, not those it gives to blocks.
    pub fn each_own(&mut self, f: &mut dyn FnMut(&mut Val)) {
        match self {
            End::Goto(_) => {}
            End::If(v, ..) | End::Return(v) | End::Fail(_, v, _) => f(v),
            End::Next { list, at, .. } => {
                f(list);
                f(at);
            }
            End::TailCall { f: callee, args, .. } => {
                callee.each(f);
                args.iter_mut().for_each(f);
            }
        }
    }

    /// Calls `f` on each value it reads.
    pub fn each(&mut self, f: &mut dyn FnMut(&mut Val)) {
        self.each_own(f);
        self.gotos_mut().into_iter().flat_map(|g| g.args.iter_mut()).for_each(f);
    }

    pub fn reads(&self) -> Vec<Val> {
        let mut out = Vec::new();
        self.clone().each(&mut |v| out.push(*v));
        out
    }

    /// How many values the jump number `i` gives before its arguments: the
    /// element and the next position, for the body of a `for`.
    pub fn given(&self, i: usize) -> usize {
        if matches!(self, End::Next { .. }) && i == 0 {
            2
        } else {
            0
        }
    }
}

impl Body {
    pub fn block(&self, b: Block) -> &BlockData {
        &self.blocks[b.0 as usize]
    }

    pub fn ty(&self, v: Val) -> &Ty {
        &self.vals[v.0 as usize].ty
    }

    pub fn arity(&self) -> usize {
        self.blocks[0].params.len()
    }

    /// The fewest and the most arguments that a call gives.
    pub fn arities(&self) -> (u32, u32) {
        let max = self.arity();
        ((max + 1 - self.starts.len()) as u32, max as u32)
    }

    /// The jumps that come to each block: from which block, and its number there.
    pub fn sources(&self) -> Vec<Vec<(Block, usize)>> {
        let mut out = vec![Vec::new(); self.blocks.len()];
        for (b, data) in self.blocks.iter().enumerate() {
            for (i, g) in data.end.gotos().iter().enumerate() {
                out[g.to.0 as usize].push((Block(b as u32), i));
            }
        }
        out
    }

    /// The blocks that a call can reach: b0 and what follows it, then what
    /// only the other starts reach. In each part, a block comes after those
    /// that surely run before it.
    pub fn order(&self) -> Vec<Block> {
        let mut seen = vec![false; self.blocks.len()];
        let mut out = Vec::with_capacity(self.blocks.len());
        for &start in &self.starts {
            let from = out.len();
            let mut stack = vec![(start, false)];
            while let Some((b, done)) = stack.pop() {
                if done {
                    out.push(b);
                } else if !std::mem::replace(&mut seen[b.0 as usize], true) {
                    stack.push((b, true));
                    // The first way is visited last: it comes first in the end.
                    let next: Vec<Block> = self.block(b).end.gotos().iter().map(|g| g.to).collect();
                    stack.extend(next.into_iter().filter(|b| !seen[b.0 as usize]).map(|b| (b, false)));
                }
            }
            out[from..].reverse();
        }
        out
    }

    /// Keeps the blocks that a call can reach, in the order of `order`, and
    /// numbers the values as they come in the text.
    pub fn tidy(&mut self) {
        let order = self.order();
        let mut place = vec![None; self.blocks.len()];
        for (i, b) in order.iter().enumerate() {
            place[b.0 as usize] = Some(Block(i as u32));
        }
        let mut old: Vec<Option<BlockData>> = std::mem::take(&mut self.blocks).into_iter().map(Some).collect();
        self.blocks = order.iter().map(|b| old[b.0 as usize].take().expect("each block once")).collect();
        let new = |b: &mut Block| *b = place[b.0 as usize].expect("a block that is kept");
        self.blocks.iter_mut().flat_map(|b| b.end.gotos_mut()).for_each(|g| new(&mut g.to));
        self.starts.iter_mut().for_each(new);

        let old = std::mem::take(&mut self.vals);
        let mut place = vec![None; old.len()];
        for block in &self.blocks {
            for v in block.params.iter().copied().chain(block.insts.iter().map(|i| i.out)) {
                place[v.0 as usize] = Some(Val(self.vals.len() as u32));
                self.vals.push(old[v.0 as usize].clone());
            }
        }
        self.each_val(&mut |v| *v = place[v.0 as usize].expect("a value computed before"));
    }

    /// Calls `f` on each value, where it is computed and where it is read.
    pub fn each_val(&mut self, f: &mut dyn FnMut(&mut Val)) {
        for block in &mut self.blocks {
            block.params.iter_mut().for_each(&mut *f);
            for i in &mut block.insts {
                i.op.each(f);
                f(&mut i.out);
            }
            block.end.each(f);
        }
    }
}

impl Module {
    /// Every body: the functions, the lines, the tests.
    pub fn each_body(&self) -> impl Iterator<Item = &Body> {
        self.bodies.iter().chain(&self.top).chain(self.tests.iter().map(|t| &t.1))
    }

    pub fn each_body_mut(&mut self) -> impl Iterator<Item = &mut Body> {
        self.bodies.iter_mut().chain(&mut self.top).chain(self.tests.iter_mut().map(|t| &mut t.1))
    }

    /// The fewest and the most arguments that each function takes.
    pub fn arities(&self) -> Vec<(u32, u32)> {
        self.bodies.iter().map(Body::arities).collect()
    }
}
