//! What the machine code and the runtime agree on: the kinds of values, and
//! the tables that the compiler writes in the program. This file is compiled
//! in both.
//!
//! In the machine code, a value of an unknown type is two words: its kind
//! (these numbers), then its bits. A `Bool` is 0 or 1, a Float its bits, an
//! `OBJECT` the address of a counted `Value` of `rythme`.
//!
//! A list is a part of a row of values, which other lists may share. Its
//! first word holds `LIST` (8 bits), the position of its first element in the
//! row (24 bits) and its length (32 bits); its second word is the address of
//! the row: how many lists share it, how many values are written, how many
//! fit, whether it grew already and the kind of the values, then the address of
//! the first one. Whole numbers only, Floats only or Bools only take 8 bytes
//! each, or 1 (a compact list): their kind is in the row. The others take two
//! words each. A compact row may become a wide one, never the other way. The
//! values written never change, unless a single list holds the row. (These are the
//! choices of `rythme`, in `src/buffer.rs`: adding at the end, taking the
//! rest and changing an element cost the same in both.)
//!
//! A record and a value of a `type` are rows too, always whole, whose fourth
//! word says what they are: the names of the fields, or the number of the
//! constructor. A dict and a set are an address that only the runtime reads.
#![allow(dead_code)]

/// A name of the program without a value yet.
pub const NOTHING: i64 = 0;
pub const UNIT: i64 = 1;
pub const BOOL: i64 = 2;
/// A whole number of 64 bits; a larger one is an `OBJECT`.
pub const INT: i64 = 3;
pub const FLOAT: i64 = 4;
pub const OBJECT: i64 = 5;
/// The first 8 bits. (`OBJECT` and more: the values that are counted.)
pub const LIST: i64 = 6;
/// The first 8 bits; the length is where a list has it.
pub const RECORD: i64 = 7;
pub const VARIANT: i64 = 8;
pub const DICT: i64 = 9;
pub const SET: i64 = 10;
/// A function: a row too, with the values it takes from around it, whose
/// fourth word is its number among `Info::callables`, from 1. (`LANGUAGE`:
/// one that `rythme` calls, a function of the language or a constructor; its
/// row holds it, as an `OBJECT`.)
pub const FUNCTION: i64 = 11;
pub const LANGUAGE: i64 = 0;

/// In a row: how many lists share it, how many values are written, how many
/// fit, and where they start.
pub const OWNERS: i32 = 0;
pub const USED: i32 = 8;
pub const ROOM: i32 = 16;
/// The fourth word of a record or of a value of a `type`, then their values.
pub const OF: i32 = 24;
pub const ELEMENTS: i32 = 32;
/// In the row of a list: the kind of its elements (32 bits) when it is compact,
/// 0 otherwise, and the address of the first one.
pub const LAYOUT: i32 = 24;
pub const DATA: i32 = 32;

/// The first constructors of `Info::ctors`: those of the language.
pub const CTORS: [&str; 4] = ["None", "Some", "Ok", "Err"];
pub const NONE_VALUE: i64 = 0;
pub const SOME: i64 = 1;
pub const OK: i64 = 2;
pub const ERR: i64 = 3;

/// Where an instruction keeps the last place of a field: what the value was
/// (the fourth word of its row), then the position of the field, or -1; then
/// what the runtime needs. (`EMPTY`: nothing yet.)
pub const CELL: usize = 24;
pub const EMPTY: i64 = -1;

/// No site, no function.
pub const NONE: u32 = u32::MAX;

/// The operators, as numbers: the place in this list.
pub const OPERATORS: [&str; 13] = ["+", "-", "*", "/", "//", "%", "**", "==", "!=", "<", "<=", ">", ">="];

/// How a function or a line gives up (`rythme_fail`).
pub const NO_CASE: i64 = 0;
pub const NO_MATCH: i64 = 1;
pub const NO_CLAUSE: i64 = 2;
/// The next ones are about a field: their name is a number of `Info::names`.
pub const NO_FIELD: i64 = 3;
pub const NO_METHOD: i64 = 4;
pub const NOT_WRAPPED: i64 = 5;
pub const OUTSIDE: i64 = 6;
/// A promise, with a list of the names it reads and their values.
pub const REQUIRES: i64 = 7;
pub const ENSURES: i64 = 8;
pub const INVARIANT: i64 = 9;
/// The condition of a type: the number of the constructor instead of a name.
pub const RULE: i64 = 10;

/// Why `rythme_wrong` runs: it goes through a value that is not made for it,
/// or empty; what its function answered is not true or false; this answer goes
/// in a set.
pub const VALUE: i64 = 0;
pub const ANSWER: i64 = 1;
pub const KEY: i64 = 2;

/// A place of the source: the file, the first byte, the one after the last.
pub type Place = (u32, u32, u32);

/// The tables of a program.
#[derive(Default, Debug, PartialEq, Clone)]
pub struct Info {
    /// The files: their names, as shown in the messages, and their texts.
    pub sources: Vec<(String, String)>,
    pub constants: Vec<Constant>,
    /// What the patterns ask.
    pub questions: Vec<Question>,
    /// The names of the program that have a value in memory, as `rythme` stores them.
    pub globals: Vec<String>,
    /// The other names that exist (functions), for "did you mean".
    pub known: Vec<String>,
    /// For each file of code, the names its lines give, and where.
    pub given: Vec<Vec<(String, Place)>>,
    /// The functions of the language that it calls.
    pub natives: Vec<String>,
    pub changes: Vec<Change>,
    /// The constructors: `CTORS`, then those of the program.
    pub ctors: Vec<Ctor>,
    /// The fields of the records that the program writes.
    pub shapes: Vec<Vec<String>>,
    /// The names of fields that it reads.
    pub names: Vec<String>,
    pub functions: Vec<Function>,
    /// The functions of the program that are used as values.
    pub callables: Vec<Callable>,
    /// How many places each one has in the table of `Image::entries`: one for
    /// each number of arguments, from 0.
    pub width: u32,
    pub sites: Vec<Site>,
    /// The pieces of machine code, in the order of the table of addresses.
    pub codes: Vec<Code>,
    /// The most bytes of stack that a call takes, for the functions that may be
    /// several times among the calls in progress.
    pub frame: u32,
    /// All the bytes that the others take, once each.
    pub once: u32,
    /// The `async fn`s.
    pub tasks: Vec<Task>,
    /// For each of `globals`, when a task may receive its value although it
    /// holds functions: the names that these functions read (their places in
    /// `globals`). `None`: such a task runs where it is started.
    pub again: Vec<Option<Vec<u32>>>,
    /// The values that the frame of a function owns at a site: where they are,
    /// this many bytes under the frame pointer, two words each.
    pub helds: Vec<Vec<u32>>,
    /// How many times `CELL` bytes `Image::cells` has.
    pub cells: u32,
}

/// The body of an `async fn`.
#[derive(Debug, PartialEq, Clone)]
pub struct Task {
    /// As `rythme` stores it.
    pub name: String,
    /// The function, among `Info::constants`.
    pub constant: u32,
    /// The names that it reads, by their places in `globals`.
    pub reads: Vec<u32>,
    /// The tasks that it starts run on threads too.
    pub apart: bool,
}

/// A value made once, when the program starts.
#[derive(Debug, PartialEq, Clone)]
pub enum Constant {
    Text(String),
    Symbol(String),
    Big(String),
    /// A value of a `type` without fields: the number of its constructor.
    Variant(u32),
    /// A function of the program that takes nothing from around it.
    Function(u32),
    Native(String),
    /// A constructor that is not called there.
    Ctor(u32),
}

/// A function used as a value: its name, where it is, its parameters and its
/// result as the errors show them (`x: Int`), where the default values are.
#[derive(Debug, PartialEq, Clone)]
pub struct Callable {
    pub name: String,
    pub at: Place,
    pub params: Vec<String>,
    pub defaults: Vec<Place>,
    pub ret: String,
}

impl Callable {
    /// The fewest and the most arguments it takes.
    pub fn arities(&self) -> (u32, u32) {
        let max = self.params.len() as u32;
        (max - self.defaults.len() as u32, max)
    }
}

/// A constructor. `stored`: the names that tell it and its type apart from
/// those of another file.
#[derive(Debug, PartialEq, Clone)]
pub struct Ctor {
    pub name: String,
    pub stored: String,
    pub type_name: String,
    pub type_stored: String,
    /// Its place in its type.
    pub index: u32,
    pub fields: Vec<String>,
    /// Where the condition of its type is written, after `where`.
    pub rule: Option<Place>,
    /// Its function, when the constructor is used as a value.
    pub check: Option<u32>,
}

/// Equal to a value, or between two numbers.
#[derive(Debug, PartialEq, Clone)]
pub enum Question {
    Int(i64),
    Float(f64),
    Constant(u32),
    Between(Number, Number),
    /// A text that starts with this one.
    Starts(String),
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Number {
    Int(i64),
    Float(f64),
}

/// `xs[i] = v`, `grid[y][x] += v`, `p.x = v`.
#[derive(Debug, PartialEq, Clone)]
pub struct Change {
    /// The operator, or `NONE`, and its place.
    pub op: u32,
    pub at: Place,
    /// For each index: its place, and the one from the name to `]`. For each
    /// field: its name among `Info::names`, and the place of this name.
    pub steps: Vec<Step>,
    /// The code counts on a whole number of 64 bits there: a larger one stops
    /// the program (`rythme_too_far`).
    pub small: bool,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Step {
    Index(Place, Place),
    Field(u32, Place),
}

/// A function of the program: its name, and its definitions.
#[derive(Debug, PartialEq, Clone)]
pub struct Function {
    pub name: String,
    pub clauses: Vec<Place>,
}

/// An instruction that may fail, or that calls.
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct Site {
    pub at: Place,
    /// The second place, when the message needs one.
    pub extra: Place,
    /// Its function; `NONE` in a line outside of any function.
    pub function: u32,
    /// Its file, among those of `Info::given`.
    pub file: u32,
    /// Its function is not in the list of calls: it was choosing its
    /// definition, or this call replaces it.
    pub hidden: bool,
    /// What the runtime frees when a task stops there: a place in
    /// `Info::helds`, or `NONE`.
    pub held: u32,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Code {
    /// Where the site of the tail call that led here is kept: this many bytes
    /// under the frame pointer. `None`: a usual call led here.
    pub kept: Option<u32>,
    /// For each return address (from the start), the site of the call.
    pub calls: Vec<(u32, u32)>,
}

/// The machine code of a program, put together (`link::assemble`): the
/// runtime puts it in memory and runs it (`load.rs`). A program is the
/// runtime, then these bytes, their length (8 bytes) and [`MACHINE`].
#[derive(Default)]
pub struct Assembled {
    /// The instructions; from its start, each place is counted.
    pub code: Vec<u8>,
    /// What is only read, then what changes, each at the start of a page.
    pub constants: Vec<u8>,
    pub data: Vec<u8>,
    /// How many bytes at 0 come after the data.
    pub zeros: u32,
    /// The places of the addresses of the program itself: they hold a place.
    pub own: Vec<u32>,
    /// The places of the addresses of the functions of the runtime.
    pub outside: Vec<(u32, String)>,
    /// The place of the first table (`Image` in the runtime).
    pub table: u32,
}

/// The largest page of the systems we know.
pub const PAGE: usize = 1 << 16;

pub const MACHINE: &[u8; 16] = b"%RYTHME-MACHINE%";

impl Assembled {
    /// The places where the constants and the data start.
    pub fn parts(&self) -> [usize; 2] {
        let constants = self.code.len().next_multiple_of(PAGE);
        [constants, (constants + self.constants.len()).next_multiple_of(PAGE)]
    }
}

// ----- as bytes -----------------------------------------------------------

pub trait Pack: Sized {
    fn put(&self, out: &mut Vec<u8>);
    /// These bytes come from the compiler, in the same program: never cut.
    fn take(from: &mut &[u8]) -> Self;
}

fn bytes<const N: usize>(from: &mut &[u8]) -> [u8; N] {
    let (head, rest) = from.split_at(N);
    *from = rest;
    head.try_into().expect("this many bytes")
}

macro_rules! number {
    ($($t:ty),*) => {$(
        impl Pack for $t {
            fn put(&self, out: &mut Vec<u8>) {
                out.extend(self.to_le_bytes());
            }
            fn take(from: &mut &[u8]) -> $t {
                <$t>::from_le_bytes(bytes(from))
            }
        }
    )*};
}
number!(u8, u32, i64, f64);

impl Pack for bool {
    fn put(&self, out: &mut Vec<u8>) {
        u8::from(*self).put(out);
    }
    fn take(from: &mut &[u8]) -> bool {
        u8::take(from) != 0
    }
}

impl Pack for String {
    fn put(&self, out: &mut Vec<u8>) {
        (self.len() as u32).put(out);
        out.extend(self.as_bytes());
    }
    fn take(from: &mut &[u8]) -> String {
        let len = u32::take(from) as usize;
        let (head, rest) = from.split_at(len);
        *from = rest;
        String::from_utf8(head.to_vec()).expect("a text")
    }
}

impl<T: Pack> Pack for Vec<T> {
    fn put(&self, out: &mut Vec<u8>) {
        (self.len() as u32).put(out);
        self.iter().for_each(|x| x.put(out));
    }
    fn take(from: &mut &[u8]) -> Vec<T> {
        (0..u32::take(from)).map(|_| T::take(from)).collect()
    }
}

impl<T: Pack> Pack for Option<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.is_some().put(out);
        self.iter().for_each(|x| x.put(out));
    }
    fn take(from: &mut &[u8]) -> Option<T> {
        bool::take(from).then(|| T::take(from))
    }
}

macro_rules! tuple {
    ($($t:ident $i:tt),*) => {
        impl<$($t: Pack),*> Pack for ($($t),*) {
            fn put(&self, out: &mut Vec<u8>) {
                $(self.$i.put(out);)*
            }
            fn take(from: &mut &[u8]) -> Self {
                ($($t::take(from)),*)
            }
        }
    };
}
tuple!(A 0, B 1);
tuple!(A 0, B 1, C 2);

macro_rules! fields {
    ($t:ident $($f:ident)*) => {
        impl Pack for $t {
            fn put(&self, out: &mut Vec<u8>) {
                $(self.$f.put(out);)*
            }
            fn take(from: &mut &[u8]) -> $t {
                $t { $($f: Pack::take(from)),* }
            }
        }
    };
}
fields!(Info sources constants questions globals known given natives changes ctors shapes names functions callables width sites codes frame once tasks again helds cells);
fields!(Task name constant reads apart);
fields!(Function name clauses);
fields!(Callable name at params defaults ret);
fields!(Change op at steps small);
fields!(Ctor name stored type_name type_stored index fields rule check);
fields!(Site at extra function file hidden held);
fields!(Code kept calls);
fields!(Assembled code constants data zeros own outside table);

macro_rules! cases {
    ($t:ident $($n:literal $c:ident($($x:ident),*))*) => {
        impl Pack for $t {
            fn put(&self, out: &mut Vec<u8>) {
                match self {
                    $($t::$c($($x),*) => {
                        out.push($n);
                        $($x.put(out);)*
                    })*
                }
            }
            fn take(from: &mut &[u8]) -> $t {
                match u8::take(from) {
                    $($n => $t::$c($({ let $x = Pack::take(from); $x }),*),)*
                    n => panic!("a table of another version ({n})"),
                }
            }
        }
    };
}
cases!(Constant 0 Text(s) 1 Symbol(s) 2 Big(s) 3 Variant(n) 4 Function(n) 5 Native(s) 6 Ctor(n));
cases!(Step 0 Index(at, whole) 1 Field(name, at));
cases!(Question 0 Int(n) 1 Float(x) 2 Constant(i) 3 Between(a, b) 4 Starts(s));
cases!(Number 0 Int(n) 1 Float(x));
