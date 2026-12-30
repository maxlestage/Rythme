# Rythme reference manual

*[Version française →](reference.fr.md)*

This manual describes the Rythme language and its tools, as implemented by
the `rythme` interpreter, version 5.10.0. It is meant to be complete and
precise: someone who wants to write a second implementation of Rythme should
find every rule here. It is also meant to be read by students: each rule
comes with a short program and the exact output it gives.

For a gentler introduction, run `rythme learn` (a course, step by step), read the
[README](../README.md) and the [examples](../examples), or try the
playground on the [website](https://maxlestage.github.io/Rythme/).

**How to read the examples.** Every program in this manual was saved in a
`.ry` file and run with `rythme --lang en`; the block that follows it is the
real output, error messages included, followed by the exit code when it
matters. When a rule and the interpreter disagree, the interpreter is right
and this manual has a bug.

**Stability.** Rythme 1.0 was the first stable version. Rythme 2.0 was the
first to remove things: old names of functions (see
[6](#6-standard-library)). Rythme 3.0 removed the second ways of writing
the same thing, taken from Ruby, so that each thing has one way to be
written (error E028, see [5.6](#56-error-and-warning-codes)). Rythme 4.0
made the language closer to what a beginner expects: a name can be given a
new value ([4.2](#42-giving-a-name-a-new-value)), loops change the names
around them, and `while` and `return` exist
([3.18](#318-repeating-while), [3.19](#319-leaving-a-function-return)).
Rythme 4.1 added `break` and `continue`
([3.20](#320-leaving-a-loop-break-and-continue)), default values for
parameters ([4.5](#45-functions)), a new value for a part of a value
(`xs[0] = 9`, [4.2](#42-giving-a-name-a-new-value)), and functions that work
with files and with programs in other languages
([6](#6-standard-library)). Rythme 5.0 added promises, checked while the
program runs ([4.12](#412-promises-requires-ensures-invariant-where)), and `rythme verify`, which
proves some of them ([7.13](#713-what-is-proved-rythme-verify)). What this
manual describes (the syntax, the values, the rules of evaluation, the
built-in functions, the error and warning codes, `rythme.toml` and the
commands) holds for every 5.x version, as the [stability
promise](../README.md#stability-promise) says: later versions add to it,
and anything to be removed first gives a warning for a whole minor version.
The wording of the messages shown in the examples may still improve; their
codes stay. What changed from version to version is in the
[changelog](../CHANGELOG.md).

## Contents

1. [Lexical structure](#1-lexical-structure)
2. [Values and types](#2-values-and-types)
3. [Expressions](#3-expressions)
4. [Definitions](#4-definitions)
5. [Errors](#5-errors)
6. [Standard library](#6-standard-library)
7. [Tools](#7-tools)
- [Appendix A. Grammar](#appendix-a-grammar)
- [Appendix B. Limits of the implementation](#appendix-b-limits-of-the-implementation)

---

## 1. Lexical structure

### 1.1 Source files

A Rythme program is a text file encoded in UTF-8. By convention its name
ends with `.ry`; `rythme` runs other files too, after a warning. A byte order
mark at the very start of the file is ignored. Lines end with `\n` or
`\r\n`: a `\r` is treated as a space, and a `\r\n` inside a text becomes
`\n`.

A file is a sequence of *items* separated by new lines. An item is a
definition (`name = ...`, `fn`, `type`, `test`, `use`) or an expression.

### 1.2 Comments

`#` starts a comment that runs to the end of the line. Inside a text, `#` is
an ordinary character.

`##` starts a **documentation comment** when it is the first thing on its line
(only spaces before it). Consecutive `##` lines are joined, one space after
`##` is removed, and the text documents the next `fn` definition: `help(f)`
in a program and `:doc f` in the REPL show it. A blank line between the `##`
lines and the definition detaches them; ordinary `#` comment lines do not.
A `##` that follows code on the same line is an ordinary comment. Doc comments
written above a `type` document the type: `help` shows them for each of its
constructors (see [4.7](#47-types)). `rythme doc` makes the documentation of
whole files from them (see [7.6](#76-documentation-rythme-doc)).

```rythme
# An ordinary comment: from `#` to the end of the line.
answer = 6 * 7  # a comment can follow code

## Area of a rectangle.
## A documentation comment can span several lines.
fn area(width height) = width * height

help(area)
```

```text
area(width height)
  Area of a rectangle.
  A documentation comment can span several lines.
  defined at 01-comments.ry:6:4
```

### 1.3 Spaces and indentation

Spaces and tabs separate tokens and are otherwise ignored. **Indentation has
no meaning**: blocks are closed by the keyword `end`, not by indentation. The
examples use two spaces per level, which is the convention.

### 1.4 Names

A name starts with a letter or `_`, followed by letters, digits and `_`.
"Letter" and "digit" are meant in the Unicode sense, so accented letters and
other alphabets are allowed. Names are case-sensitive.

The **first character** decides the kind of name:

- an **uppercase** letter: a type or a constructor (`Shape`, `Circle`, `Some`);
- anything else (a lowercase letter, `_`, or a letter without case such as
  日): an ordinary name, for values, functions, parameters and fields.

`_` alone is the *wildcard*: it may only appear in patterns (`_` used as a
value is error E001). Names that start with `_` are never reported as unused
(W001). A number immediately followed by a letter, such as `2x`, is an error
(E018): Rythme never multiplies implicitly.

```rythme
prénom = "Ada"           # letters with accents are allowed
_draft = 0               # a name may start with `_`
item2 = 2                # digits are allowed after the first character
日本 = "Japan"           # any alphabetic character
type Answer = Yes | No   # an uppercase first letter: a type or a constructor
r = {type: "a keyword as a field name" "full name": "a text as a field name"}
print(prénom item2 日本 Yes r.type r["full name"])
```

```text
Ada 2 Japan Yes a keyword as a field name a text as a field name
```

**Names ending with `?`.** The name of a function that answers a question
may end with `?`, as in Ruby: `fn adult?(person) = ...`, `adult?(ada)`.
Since `?` is also the operator that stops on `None` or `Err`
([5.2](#52-the--operator)), the rule is precise: a name directly followed by
`?` (no space between them) is one name ending with `?`

- after `fn` (`fn adult?(p)`), or when `(` directly follows the `?`
  (`adult?(ada)`);
- otherwise, when a function of that name is defined with `fn` in the same
  file, or when it is one of the names removed in Rythme 2.0 (`even?`,
  `empty?`... see [6](#6-standard-library)), so that its error names the
  function to write instead.

In every other case, `?` is the operator: `value?`, `parse_int(t)?`,
`x |> parse_int?`. To apply the operator to a value whose name is also the
name of such a function, write `(value)?` or `value ?`. Only functions can
have a name ending with `?` (E001 for `ok? = 1`), and `is_even` and the
other names keep working.

```rythme
fn adult?(person) = person.age >= 18
ada = {name: "Ada" age: 36}
print(adult?(ada) is_even(4) contains([1 2] 2) is_empty([]))
print(ada |> adult?)
print([1 2 3 4] |> filter(is_even))
fn first_double(xs)
  x = first(xs)?             # `first` is not followed by `(`: the operator
  Some(x * 2)
end
print(first_double([5]) first_double([]))
```

```text
true true true true
true
[2 4]
Some(10) None
```

### 1.5 Keywords and reserved words

Rythme has 18 keywords:

```text
and  do  else  end  false  fn  for  if  match  not  or  return  test  then
true  type  use  while
```

They cannot be used as names. They can be used as **field names**, after a dot
or before `:` in a record (`r.type`, `{type: 1}`), but not in the short form
`{type}`. `as` is not a keyword: it means something only after the path of
a `use` (`use geometry as geo`). `unless` is not a keyword either: the Ruby
form `unless condition then a else b` was removed in Rythme 3.0 (E028,
`rythme fix` writes `if not condition then a else b`); anywhere else,
`unless` is a name like any other. `async` and
`await` are not keywords either ([4.11](#411-tasks-async-fn-and-await)):
`async` starts an `async fn` only right before `fn` and a function name, and
`await` is the built-in function `await`, which can also be written without
parentheses before a name, a constructor or a list (`await task`); anywhere
else, both are names like any other. `in` is not a keyword: it means
something only between the names of a `for` and what it goes through
([3.17](#317-going-through-a-list-for)); anywhere else it is a name.
`break` and `continue` are not keywords either: written alone, they act on
the loop around them ([3.20](#320-leaving-a-loop-break-and-continue)), and a
program may still use them as names. `requires`, `ensures`, `invariant` and
`where` are not keywords: they mean something only where a promise is written
([4.12](#412-promises-requires-ensures-invariant-where)).

The following words, taken from other languages, are **reserved**: using one
as a name is an error (E001) whose message explains how to do the same thing
in Rythme. Like keywords, they are allowed as field names.

```text
let  var  const  def  function  class  elif  elsif  import  try  catch
except  raise  throw  null  nil  lambda  switch
```

### 1.6 Numbers

**Whole numbers (Int)** are written in decimal (`42`), in hexadecimal after
`0x` (`0xFF`, digits in either case) or in binary after `0b` (`0b1010`). The
prefixes are lowercase only; there is no octal notation. `_` may separate
digits anywhere after the first one (`1_000_000`, `0xFF_FF`). Whole numbers
have no size limit (see 2.1): a literal of more than 100000 digits is error
E023, in every base; a hexadecimal or binary literal with a wrong digit or no
digit (`0b12`, `0x`) is error E018.

**Decimal numbers (Float)** have digits on both sides of the point (`3.14`,
`2.0`), an exponent (`1e3`, `1.5e-3`, `6.02E23`), or both. `.5` and `5.` are
not numbers; `5.max(3)` is a method call on the Int 5 (see [3.8](#38-fields-and-method-calls)). `_` is
allowed in the integer and decimal parts but not in the exponent. A Float
literal too large to represent becomes `inf`.

There are no negative literals: `-7` is the operator `-` applied to `7`.

```rythme
print(42 -7 1_000_000 0xFF 0b1010)
print(3.14 2.0 1e3 1.5e-3 6.02E23)
print(9223372036854775807 -9223372036854775808 123456789012345678901234567890)
```

```text
42 -7 1000000 255 10
3.14 2.0 1000.0 0.0015 6.02e23
9223372036854775807 -9223372036854775808 123456789012345678901234567890
```

### 1.7 Texts

A text is written between straight double quotes `"`. It may span several
lines; the line breaks are part of the text. Single quotes, backquotes and
typographic quotes are errors (E018). A text that is never closed is error
E002.

Escape sequences:

| Write | To get |
|-------|--------|
| `\n` | a new line |
| `\t` | a tab |
| `\r` | a carriage return |
| `\0` | the character U+0000 |
| `\\` | a backslash |
| `\"` | a double quote |
| `\{` and `\}` | braces |
| `\#` | `#`; `\#{` gives `#{`, written as it is |
| `\u{e9}` | the character with this hexadecimal code point (here é) |

Any other `\` sequence is error E018.

**Interpolation.** `{expression}` inside a text inserts the value of the
expression, shown as `print` would show it (texts without quotes). Any
expression is allowed, including records and other texts; braces inside it
are matched, and new lines inside the braces are ignored. An empty `{}` is an
error (E001). To write a literal `{`, use `\{`. A `}` that does not close an
interpolation is an ordinary character (`\}` is also accepted). The Ruby
form `#{expression}` was removed in Rythme 3.0 (E028, `rythme fix` writes
`{expression}`); `\#{` still writes `#{` as it is.

Texts used as a pattern, as the name of a test or as the path of `use` must
be plain texts, without interpolation.

```rythme
name = "Ada"
print("Hello, {name}! 2 + 2 = {2 + 2}")
print("tab:\t| quote: \" | backslash: \\ | braces: \{ and }")
print("\u{e9}t\u{e9} \u{1F3B5}")
print("a text can span
several lines")
print("{ {x: 1}.x } and {"nested {name}"}")
print("{name}, {2 * 21}, \#{name}")
```

```text
Hello, Ada! 2 + 2 = 4
tab:	| quote: " | backslash: \ | braces: { and }
été 🎵
a text can span
several lines
1 and nested Ada
Ada, 42, #{name}
```

### 1.8 Operators and punctuation

```text
+  -  *  /  //  %  **  ==  !=  <  <=  >  >=  |>  ..  .  ,  :  =  ->  ?  |
+=  -=  *=  /=  (  )  [  ]  {  }  ;
```

Some symbols of other languages are recognized only to explain what to write
instead, and are always errors: `=>`, `++`, `&&`,
`||`, `!` (alone), `&`, `...`, `'`, `` ` ``, `^`, `$`, and typographic quotes.

Characters often copied from a document or a web page are errors too
(E018), with what to do: the lookalikes of operators (`−` `–` `×` `÷` `≠`
`≤` `≥` `→`, full-width punctuation such as `（`) name the character to write
instead; invisible characters (a non-breaking or other special space, a
zero-width space, a byte order mark that is not at the start of the file, a
control character) are named by their code, such as `U+00A0`, since they
cannot be seen in the message.

```rythme
price = 6 × 7
```

```text
error[E018]: unexpected character `×`
 --> 08-lookalike.ry:1:11
  |
1 | price = 6 × 7
  |           ^
  |
  = help: write `*` instead
  = more about this error: `rythme explain E018`
```

### 1.9 New lines, `;` and continuation lines

A new line ends a statement. `;` is exactly equivalent to a new line, so
`a = 1; b = 2` is two statements. Blank lines and lines holding only a
comment count as nothing.

New lines are **ignored inside `( )`, `[ ]` and `{ }`**, except inside a block
(`do`, a function body on several lines, `match`) written within the
brackets, where they count again.

Outside brackets, an expression **continues on the next line** when:

1. the line ends with something that needs a continuation: a binary operator
   (`or and == != < <= > >= |> .. + - * / // % **`), the `=` of a definition,
   the `->` of a `match` case, `then`, `else`, or the `=` and `|` of a `type`;
2. or the next line starts with one of these tokens:
   `|>` `.` `+` `*` `/` `//` `%` `**` `==` `!=` `<` `<=` `>` `>=` `and` `or`
   `..`, or with `then` or `else` (for an `if`), or with `|` (in a `type`).

A line that starts with `-` is **not** a continuation: it is a new statement,
because `-x` is also a valid expression on its own. A call `(...)`, an index
`[...]` and `?` must start on the same line as what they apply to. `not` and
the unary `-` must have their operand on the same line.

```rythme
total = 1 +
  2                       # the line ends with an operator: it continues
result = [1 2 3 4]
  |> filter(is_even)      # the next line starts with |>: it continues
  |> map(fn(x) = x * 10)
point = {
  x: 1                   # inside ( ), [ ] and { }, new lines do not count
  y: 2
}
kind = if total > 2
  then "big"              # `then` and `else` may start a line
  else "small"
a = 1; b = 2              # `;` is the same as a new line
print(total result point kind a + b)
```

```text
3 [20 40] {x: 1 y: 2} big 3
```

A line that starts with `-` is a separate statement, and its value is lost:

```rythme
price = 10
discount = 3
total = price
  - discount
print(total)
```

```text
error[E024]: this line computes a value but does nothing with it
 --> 06-minus.ry:4:3
  |
4 |   - discount
  |   ^^^^^^^^^^ this value is lost
  |
  = help: a line that starts with `-` is a new statement. To continue the line above,
      end that line with `-` instead:
        total = price -
          discount
  = more about this error: `rythme explain E024`
```

---

## 2. Values and types

All values are **immutable**: no operation changes a value; "changing"
something means building a new value. Rythme is dynamically typed: values
carry their type, and every operation checks the types it receives, and
converts nothing, except `+`, which writes a number in the text it joins.

| Type (`type_of`) | Values | Examples |
|------------------|--------|----------|
| `Int` | whole numbers, of any size | `42`, `-7`, `0xFF` |
| `Float` | decimal numbers, 64 bits | `3.14`, `2.0`, `1e3` |
| `Text` | texts | `"hello"`, `"total: {x}"` |
| `Bool` | `true`, `false` | |
| `Unit` | `()`, "no interesting value" | `()` |
| `Symbol` | names used as values | `:ok`, `:error` |
| `List` | ordered sequences | `[1 2 3]`, `1..5`, `[]` |
| `Record` | named fields | `{name: "Ada" born: 1815}` |
| `Dict` | dictionaries: a value for each key, keys of any kind | `dict([["Ada" 36]])`, `dict()` |
| `Set` | sets: values without repetition | `set([1 2 3])`, `set()` |
| `Function` | functions, built-ins, constructors with fields | `fn(x) = x + 1`, `print`, `Some` |
| `Option` | `Some(value)`, `None` | `Some(3)` |
| `Result` | `Ok(value)`, `Err(error)` | `Err("oops")` |
| your types | the variants of a `type` | `Circle(2.0)` |

```rythme
type Shape = Circle(radius) | Square(side)
fn double(x) = x * 2
samples = [42 3.5 "hi" true () [1 2] 1..3 {a: 1} Some(1) None Ok(1) Circle(2) double print Circle]
print(map(samples type_of))
```

```text
["Int" "Float" "Text" "Bool" "Unit" "List" "List" "Record" "Option" "Option" "Result" "Shape" "Function" "Function" "Function"]
```

### 2.1 Int

Whole numbers of any size, always exact: they grow as needed, like in Python
or Ruby, and never wrap around. The usual numbers, from −9223372036854775808
to 9223372036854775807 (64 bits), are computed fastest; beyond, the result is
still an Int, with all its digits. `+`, `-`, `*`, `//`, `%`, `**`, the
comparisons (with Floats too, see 2.11), `abs`, `gcd`, `lcm`, `is_even`,
`text`, `int`, `parse_int`, `to_json` and `parse_json` work exactly on all
of them; a function that needs a position or a count (`take`, `get`,
`repeat`...) refuses a number beyond 64 bits (E023), and `[...]` says it is
out of range (E007).

```rythme
big = 9223372036854775807
print(big + 1 big * big)
fn factorial(n) = if n == 0 then 1 else n * factorial(n - 1)
print(factorial(25) 2 ** 100)
huge = 2 ** 64
print(-huge // 3 huge / 3 -huge % 3)
print(type_of(2 ** 64) 2 ** 64 - 2 ** 64 + 1)
```

```text
9223372036854775808 85070591730234615847396907784232501249
15511210043330985984000000 1267650600228229401496703205376
-6148914691236517206 6.148914691236517e18 2
Int 1
```

A whole number has at most 100000 digits: beyond, the program stops with
E023 rather than filling the memory (a number that large usually comes from
a calculation that grows without end).

```rythme
print(len(text(10 ** 99999)))
print(10 ** 100000)
```

```text
100000
error[E023]: this whole number would be too large (more than 100000 digits)
 --> 11-int.ry:2:10
  |
2 | print(10 ** 100000)
  |          ^^
  |
  = help: does it grow without end, in a function that calls itself? For an approximate value, use a decimal number (Float), like `2.0 ** 1000`
  = more about this error: `rythme explain E023`
```

Exit code: 1.

### 2.2 Float

IEEE 754 double-precision numbers. Results that are too large become `inf` or
`-inf`, and undefined results are `nan`; but a **division by zero is always
an error** (E008), for Floats as for Ints, and so is `0 ** -n`, which is
`1 / 0 ** n`. A computation that has no value among real numbers is error
E023 rather than `nan`: a negative number to a fractional power
(`(-8.0) ** 0.5`), `sqrt` of a negative number, `log` of 0 or of a negative
number, `asin` and `acos` outside −1...1.

A Float is always printed with a decimal point or an exponent, so that it
cannot be confused with an Int: `2.0`, `0.5`, `1e16`. Values whose absolute
value is at least 10¹⁶ or below 10⁻⁵ (except 0) use the exponent notation;
the others are written in full with the fewest digits that read back as the
same number.

```rythme
print(7 / 2 6 / 3 0.1 + 0.2 1 / 3)
print(1e15 1e16 0.00001 0.000001)
huge = 10.0 ** 400
print(huge -huge huge - huge 2.0 ** 100)
print(1.0 / 0)
```

```text
3.5 2.0 0.30000000000000004 0.3333333333333333
1000000000000000.0 1e16 0.00001 1e-6
inf -inf nan 1.2676506002282294e30
error[E008]: division by zero
 --> 12-float.ry:5:11
  |
5 | print(1.0 / 0)
  |           ^
  |
  = help: check the divisor first: `if b == 0 then ... else a / b`,
      or return a Result: `if b == 0 then Err("division by zero") else Ok(a / b)`
  = more about this error: `rythme explain E008`
```

### 2.3 Text

A text is a sequence of Unicode characters (code points). `len`, indexes and
`slice` count characters, not bytes: `len("été")` is 3.

A text holds at most 100 MB (100 000 000 bytes) in UTF-8: 1 byte for a
letter without accent, a digit or a space, 2 for `é`, 4 for an emoji, so
100 000 000 characters for a text without accents. Building a longer one,
with `+`, `{...}`, `join`, `replace`, `repeat`, `pad_left` or `pad_right`,
is error E023. This
limit, like the limit of the length of lists (see [2.6](#26-list)), stops a
value that grows without end before the memory of the computer runs out:

```rythme
fn double_text(t) = double_text(t + t)   # never stops
double_text("ab")
```

```text
error[E023]: this text would be too large (more than 100 MB)
 --> 13-too-large.ry:1:35
  |
1 | fn double_text(t) = double_text(t + t)   # never stops
  |                                   ^
  |
  = help: does it grow in a function that calls itself? Check that the function always reaches a case where it stops
  = call trace (most recent first):
      in `double_text` called at 13-too-large.ry:1:21
  = more about this error: `rythme explain E023`
```

### 2.4 Bool

`true` and `false`. Conditions (`if`, guards, `and`, `or`, `not`, `filter`...)
must be Bools: there is no "truthiness", so `if 1 then ...` or
`if list then ...` is error E005.

### 2.5 Unit

`()` is the only value of type `Unit`. It is the result of functions that
only have an effect (`print`, `each`; `write_file` gives `Ok(())`), of an
empty block and of a block that ends with a definition. The REPL and
`rythme -e` do not display it.

### 2.6 List

An ordered, immutable sequence of values of any types (`[1 "two" 3.0]` is
valid). Positions start at 0. Lists are built with `[...]`, with ranges, with
`+` and with the list functions.

A **range** `a..b` is the list of the whole numbers from `a` to `b`, both
included. It is an ordinary list (`type_of(1..3)` is `"List"`). It is empty
when `b < a`, both ends must be Ints (E005 otherwise), and it may hold at most
50 000 000 elements (E023).

The same limit holds for every list: building a list of more than
50 000 000 elements, with `+`, `..xs` inside brackets, `repeat`, `flatten`,
`flat_map` or `chars`, is error E023 too (see [2.3](#23-text)).

### 2.7 Record

A set of fields, each with a name (any text) and a value. Fields keep the
order in which they were written: this order is used for printing and by
`keys`, `values` and `entries`, but not by equality. A field name that is not
a plain name (`"full name"`) is written as a text.

### 2.8 Function

Named functions, anonymous functions, built-in functions and constructors
with fields are all values of type `Function`: they can be passed as
arguments, returned, and stored in lists and records.

### 2.9 Option and Result

Two types are predefined, as if they were written:

```text
type Option = Some(value) | None
type Result = Ok(value) | Err(error)
```

`Option` is for a value that may be missing, `Result` for an operation that
may fail (see [5.1](#51-errors-are-values)). Their fields have names, so
`Some(3).value` is `3` and `Err("oops").error` is `"oops"`. They are part of
the language: defining a type `Option` or `Result`, or a constructor `Some`,
`None`, `Ok` or `Err`, is error E011.

### 2.10 Your own types

`type` defines a new type and its variants (see [4.7](#47-types)). A value of
such a type prints as its constructor followed by its fields:
`Circle(2.0)`, `Leaf`.

### 2.11 Equality

`==` and `!=` accept **any two values** and never fail:

- an Int and a Float are equal when they have the same numeric value
  (`1 == 1.0`), compared exactly: the Int is not rounded to a Float first, so
  `9007199254740993 == 9007199254740992.0` is `false`;
- texts, Bools and `()` are equal when identical;
- lists are equal when they have the same length and equal elements, in order;
- records are equal when they have the same field names with equal values,
  whatever the order of the fields;
- variants are equal when they have the same type, the same constructor and
  equal fields;
- dicts are equal when they have the same keys with equal values, and sets
  when they have the same elements;
- functions are equal only to themselves (the same function value);
- values of different kinds are never equal (`"1" == 1` is `false`);
- `nan` is not equal to anything, not even itself.

```rythme
type Color = Red | Green
print(1 == 1.0 [1 2] == [1 2] {a: 1 b: 2} == {b: 2 a: 1})
print(Some(1) == Some(1) Red != Green "1" == 1 [] == {})
```

```text
true true true
true true false false
```

### 2.12 Order

`<`, `<=`, `>` and `>=` compare:

- numbers, Int and Float mixed, by their exact value;
- texts, character by character by Unicode code point (so `"Z" < "a"`, and
  accented letters come after `z`: this is not dictionary order);
- Bools (`false < true`), and `()` with itself;
- lists, element by element, a shorter list coming first when it is a prefix
  of the other;
- two values of the **same type**: first by constructor, in the order of the
  type's definition (`None < Some(x)`, `Ok(x) < Err(e)`, and for
  `type Size = Small | Medium | Large`, `Small < Medium < Large`), then field
  by field;
- sets, element by element in their order, like lists; and dicts the same
  way, as the lists of their `[key value]` pairs. This is not inclusion:
  `set([1 2]) < set([1 3])` is `true` (use `is_subset` for inclusion).

Anything else (records, functions, values of two different types, a number
and a text...) is error E005. `sort`, `sort_by`, `min` and `max` use the same
order and fail the same way.

```rythme
type Size = Small | Medium | Large
print(1 < 2.5 "Zebra" < "apple" "apple" < "banana" false < true)
print([1 2] < [1 3] [1 2] < [1 2 0] Some(1) < Some(2))
print(sort(["pear" "Fig" "apple" "été"]))
print(None < Some(1) Ok(5) < Err(1) Small < Large)
print(sort([Some(2) None Some(1)]))
```

```text
true true true true
true true true
["Fig" "apple" "pear" "été"]
true true true
[None Some(1) Some(2)]
```

When the kinds of the values are certain, as here, the error is found before
the program runs (see [5.5](#55-the-check-before-running)):

```rythme
print({a: 1} < {a: 2})
```

```text
error[E005]: cannot use `<` with Record and Record
 --> 14b-ordering.ry:1:14
  |
1 | print({a: 1} < {a: 2})
  |              ^ Record {a: 1} < Record {a: 2}
  |
  = more about this error: `rythme explain E005`
```

### 2.13 How values are shown

Every value has two written forms:

- the **display** form, used by `print`, by `{...}` in texts, by `text(x)` and
  by `join`: a text is shown as is, without quotes;
- the **code** form, used by `debug`, by the REPL and `rythme -e`, inside lists
  and records, and in error messages: a text is shown between quotes, with
  `"`, `\`, new lines, tabs, carriage returns and `{` escaped.

Apart from texts, both forms are the same:

| Value | Shown as |
|-------|----------|
| Int | `42`, `-7` |
| Float | see [2.2](#22-float): `2.0`, `0.5`, `1e16`, `inf`, `-inf`, `nan` |
| Bool | `true`, `false` |
| Unit | `()` |
| List | `[1 "a" 2.0]` |
| Record | `{name: "Ada" "full name": "Ada L."}`: a field name is written as a text when it is not a plain name |
| variant | `None`, `Some(3)`, `Circle(2.0)` |
| Dict | `dict("Ada" => 36 [0 0] => "start")`, `dict()`: the pairs in the order of the keys |
| Set | `set(1 2 3)`, `set()`: the elements in order |
| function | `<fn name>` for a named function or a built-in, `<fn>` for an anonymous one |
| constructor with fields | `<constructor Circle>` (in French: `<constructeur Circle>`) |
| Symbol | `:ok` |

`print` writes its arguments separated by one space, then a new line, on the
standard output. `debug(x)` writes `[debug file:line:column]` and the code form
of `x` on the **error output**, then returns `x` unchanged, so it can be put in
the middle of a pipeline.

```rythme
items = ["a" "b"]
print("text" 42 2.0 items {name: "Ada" "full name": "Ada L."} None ())
print(text(items) "{items}" text("plain"))
size = debug(items) |> len
print(size)
print([print Some None fn(v) = v])
```

```text
text 42 2.0 ["a" "b"] {name: "Ada" "full name": "Ada L."} None ()
["a" "b"] ["a" "b"] plain
[debug 15-print.ry:4:8] ["a" "b"]
2
[<fn print> <constructor Some> None <fn>]
```

### 2.14 Symbol

A **symbol** is a name used as a value, as in Ruby: `:ok`, `:error`,
`:pending`. It is written `:` directly followed by a name, and shown the same
way; a `?` right after the name is part of it, as in Ruby (`:even?`). Two symbols are equal when their names are; they are ordered by name;
they are never equal to a text (`:ok == "ok"` is false, and the checker warns,
W006). They are used in `match` patterns, and `to_json` writes them as texts.

A `:` is the one of a record when it follows a field name that follows `{`
or `,` (`{status:ok}` is the field `status` with the value of `ok`);
everywhere else, `:name` is a symbol: `{status: :ok}`, `[:a :b]`,
`f(:ok)`.

```rythme
status = :pending
fn label(s) = match s
  :ok -> "done"
  :pending -> "waiting"
  _ -> "unknown"
end
print(status label(status) type_of(:ok) :a < :b :ok == :ok)
print({status: :ok count: 2} to_json([:ok 1]) text(:ok))
```

```text
:pending waiting Symbol true true
{status: :ok count: 2} ["ok", 1] :ok
```

### 2.15 Dict and Set

A **dict** (dictionary) gives a value for each of its keys; a **set** holds
values without repetition. Like every value, they never change. They have no
syntax of their own: they are built with the functions `dict` and `set`, and
used with the functions of the [standard library](#6-standard-library).

- `dict()` is the empty dict; `dict(pairs)` takes a list of `[key value]`
  pairs (when a key comes several times, its last value wins);
  `dict(record)` takes the names of the fields as keys (texts).
- `set()` is the empty set; `set(list)` keeps each element once.
- Keys and elements may be any value but a function or `nan` (E023):
  numbers (whole numbers of any size too), texts, symbols, Bools, `()`,
  lists, records, variants, dicts and sets. Two
  keys are the same key when they are equal (`==`, see [2.11](#211-equality)):
  `1` and `1.0` are one key, and so are `{x: 1 y: 2}` and `{y: 2 x: 1}`;
  the key that stays is the one put first.
- They are kept **in the order of their keys**, whatever the order they were
  built in: the order of [2.12](#212-order), extended to all of these values
  (values of different kinds go in the order `()`, Bools, numbers, texts,
  symbols, lists, records, variants, dicts, sets; symbols by their names;
  records by their field names in
  alphabetical order, then by their values). This order is used for
  printing, by `keys`, `values`, `entries`, `filter`, `map_values` and
  `to_json`.
- `dict[key]` gives the value of a key, E010 if there is none (see
  [3.7](#37-indexing)); `get(dict key)` gives an Option.
- They are persistent balanced trees: `get`, `contains`, `[...]`, `put`, `push`
  and `remove` take a time in O(log n), and a new dict or set shares almost
  all of the old one instead of copying it.
- They print as `dict(key => value, ...)` and `set(a, b, ...)`. These forms
  only show what they hold: in code, write `dict([[key value] ...])` and
  `set([a b ...])`.

```rythme
ages = dict([["Bob" 25] ["Ada" 36]])
print(ages ages["Ada"] get(ages "Eve") len(ages))
older = put(ages "Bob" 26)
print(older ages)
print(set([3 1 3 2]) set([1 1.0]) dict({x: 1 y: 2}))
grid = dict([[[0 0] "start"] [[2 1] "goal"]])
print(grid[[2 1]] keys(grid))
print(type_of(ages) type_of(set()) dict() == dict([]))
```

```text
dict("Ada" => 36 "Bob" => 25) 36 None 2
dict("Ada" => 36 "Bob" => 26) dict("Ada" => 36 "Bob" => 25)
set(1 2 3) set(1) dict("x" => 1 "y" => 2)
goal [[0 0] [2 1]]
Dict Set true
```

```rythme
type Color = Red | Green
print(dict([[1 "a"]]) == dict([[1.0 "a"]]) set([[1 2] [1]]) == set([[1] [1 2]]))
print(set([1 2]) < set([1 3]) sort([set([2]) set([1 3]) set()]))
print(set([Green Red 2 "x" [1] ()]))
```

```text
true true
true [set() set(1 3) set(2)]
set(() 2 "x" [1] Red Green)
```

`for k v in d do ... end` ([3.17](#317-going-through-a-list-for)) goes
through the pairs of a dict, and `each`, `filter` and `reject` give a
function of two parameters the key and the value of each pair
(`filter(d fn(k v) = v > 40)`). Symbols and whole numbers of any size are
keys like the others:

```rythme
ages = dict([[:ada 36] [:alan 41]])
for name age in ages do
  print(name age)
end
print(contains(ages :ada) len(ages) filter(ages fn(_ age) = age > 40))
seen = set([10 ** 20 1 10 ** 20])
print(seen contains(seen 1) len(seen) to_json(ages))
```

```text
:ada 36
:alan 41
true 2 dict(:alan => 41)
set(1 100000000000000000000) true 2 {"ada": 36, "alan": 41}
```

A function cannot be a key (functions cannot be compared):

```rythme
fn double(x) = x * 2
print(set([1 double]))
```

```text
error[E023]: `set`: <fn double> cannot be a key of a dict, nor an element of a set
 --> 16-set.ry:2:7
  |
2 | print(set([1 double]))
  |       ^^^^^^^^^^^^^^^
  |
  = help: keys and elements must be values that can be compared: anything but functions and `nan`
  = more about this error: `rythme explain E023`
```

---

## 3. Expressions

Everything that gives a value is an expression, including `if`, `match` and
blocks. Expressions are evaluated **from left to right**: operands, arguments,
list elements and record fields, in the order they are written.

### 3.1 Operators: precedence and associativity

From the tightest binding to the loosest:

| Level | Operators | Associativity |
|-------|-----------|---------------|
| 1 | call `f(...)`, index `x[i]`, field `x.f`, `?` | left to right |
| 2 | `**` | right (`2 ** 3 ** 2` is `2 ** 9`); its right operand may start with `-` |
| 3 | unary `-` | prefix (`-a * b` is `(-a) * b`; `-2 ** 2` is `-(2 ** 2)`) |
| 4 | `*` `/` `//` `%` | left |
| 5 | `+` `-` | left |
| 6 | `..` | none: one range per expression |
| 7 | `\|>` | left |
| 8 | `==` `!=` `<` `<=` `>` `>=` | none: `a < b < c` is an error |
| 9 | `not` | prefix (`not a == b` is `not (a == b)`) |
| 10 | `and` | left |
| 11 | `or` | left |

Two extra rules prevent common misreadings, both reported as E001: a
comparison cannot be chained (`0 < x < 10`; write `0 < x and x < 10`), and an
arithmetic operator or `..` cannot directly follow a `|>` step
(`x |> f + 1`; write `(x |> f) + 1`).

```rythme
fn inc(x) = x + 1
print((2 + 3) * 4 2 + 3 * 4)          # 20 14
print(2 ** 3 ** 2 -2 ** 2 2 ** -1)  # ** groups to the right and before unary -
print(10 - 3 - 2 7 // 2 * 2)          # left to right
print(1 + 2 |> inc)                    # |> comes after arithmetic: inc(3)
print(1..3 |> map(inc))                # .. comes before |>
print(5 |> inc == 6)                   # |> comes before comparisons
print(not 1 == 2 not true and false)  # not comes after comparisons, before and
print(true or false and false)         # and comes before or
```

```text
20 14
512 -4 0.5
5 6
4
[2 3 4]
true
true false
true
```

```rythme
x = 5
print(0 < x < 10)
```

```text
error[E001]: comparisons cannot be chained
 --> 22-chained.ry:2:13
  |
2 | print(0 < x < 10)
  |             ^
  |
  = help: combine them with `and`: `a < b and b < c`
  = more about this error: `rythme explain E001`
```

```rythme
fn inc(x) = x + 1
print(1 |> inc + 1)
```

```text
error[E001]: `+` cannot follow a `|>` step directly
 --> 24-pipe-error.ry:2:16
  |
2 | print(1 |> inc + 1)
  |                ^
  |
  = help: `|>` comes after the calculations: put the pipeline in parentheses,
      like `(x |> f) + 1`, or continue it with a function: `x |> f |> fn(v) = v + 1`
  = more about this error: `rythme explain E001`
```

### 3.2 Arithmetic

| Operation | Ints | With a Float | Other values |
|-----------|------|--------------|--------------|
| `a + b` | Int, exact at any size | Float | two texts: joined; a text and a number, in any order: joined, the number written as `text` does (`"age: " + 36` is `"age: 36"`, `"1" + 1` is `"11"`); two lists: joined; otherwise E005 |
| `a - b`, `a * b` | Int, exact at any size | Float | E005 |
| `a / b` | **always a Float** (`6 / 3` is `2.0`) | Float | E005 |
| `a // b` | Int, rounded down (toward −∞) | Float, rounded down | E005 |
| `a % b` | Int, with the sign of `b` | Float: the exact remainder, with the sign of `b` | E005 |
| `a ** b` | Int if `b >= 0`, exact at any size, Float if `b < 0` (`0 ** -n` is E008) | Float (E023 for a negative number to a fractional power) | E005 |
| `-a` | Int | Float | E005 |

`/`, `//` and `%` by zero are error E008, for Ints and Floats. Rythme never
converts between texts and numbers: `"1" + 1` is E005 (write `"{x}"`,
`text(x)`, `int(t)` or `float(t)`).

```rythme
print(7 / 2 7 // 2 7 % 3 2 ** 10 2 ** -1)
print(-7 // 2 -7 % 3 7 % -3)
print(7.5 // 2 7.5 % 2 1 + 2.0 9 ** 0.5)
print("ab" + "cd" [1 2] + [3])
```

```text
3.5 3 1 1024 0.5
-4 2 -2
3.0 1.5 3.0 3.0
abcd [1 2 3]
```

### 3.3 Comparisons and logic

`==` and `!=` follow [2.11](#211-equality); `<`, `<=`, `>`, `>=` follow
[2.12](#212-order).

`and`, `or` and `not` need Bools (E005 otherwise). `and` and `or` are
**short-circuit**: the right side is evaluated only when the left side does
not decide the result (`false and ...` is `false` without evaluating `...`).

### 3.4 Ranges

`a..b` builds the list `[a, a + 1, ..., b]`, see [2.6](#26-list). Both sides
are arithmetic expressions: `1..n + 1` is `1..(n + 1)`. In a pattern, `1..9`
is not a list but any number from 1 to 9 (see [3.10](#310-match-and-patterns)).

### 3.5 Calls

`f(a b)` evaluates `f`, then the arguments from left to right, then calls
the function. A trailing comma is allowed, and new lines inside the
parentheses are ignored. The number of arguments must be the number
of parameters (E004); the last ones may be left out when their parameters have
a default value ([4.5](#45-functions)), and some built-ins accept a range of
counts too. Calling a value
that is not a function is error E009, and so is `None()`: a constructor
without fields is a value, not a function. There are no named arguments and
no partial application. A call always has its parentheses
([3.15](#315-calls-always-have-parentheses)); to give a value to a function
step after step, use `|>` ([3.6](#36-pipes-)).

### 3.6 Pipes `|>`

`x |> step` passes `x` as the **first argument** of a call. The step is a
function, possibly followed by its other arguments:

| Written | Means |
|---------|-------|
| `x \|> f` | `f(x)` |
| `x \|> f(a b)` | `f(x a b)` |
| `x \|> r.f` | `r.f(x)`: the function stored in the field `f` of `r` |
| `x \|> geometry.area(a)` | `geometry.area(x a)`: a function of a module, see [3.8](#38-fields-and-method-calls) |
| `x \|> fn(v) = ...` | the anonymous function applied to `x` |
| `x \|> f?`, `x \|> f[0]`, `x \|> f(a).name` | `f(x)?`, `f(x)[0]`, `f(x a).name`: what follows the step applies to its result |

A `.name` written right after the function of a step, before any
parentheses, belongs to the function (`x |> r.f` calls the field `f` of `r`);
written after the parentheses, it applies to the result.

The head of a step is a single simple expression: a name, a constructor, an
anonymous function or an expression in parentheses. The body of an anonymous
function extends as far right as possible, so such a step should be the last
one (or be put in parentheses). Pipes have a lower precedence than arithmetic
and `..`, and a higher one than comparisons (see [3.1](#31-operators-precedence-and-associativity)).
A line that starts with `|>` continues the previous line.

```rythme
fn add(a b) = a + b
tools = {double: fn(x) = x * 2}
print(3 |> add(10))                     # add(3, 10)
print(3 |> tools.double)                # tools.double(3)
print(3 |> Some)                        # Some(3)
print(" Hi " |> trim |> upper)          # upper(trim(" Hi "))
print([1 2 3] |> map(fn(x) = x * 2) |> sum)
print([4 5] |> reverse[0])             # [0] applies to reverse([4 5])
print(3 |> fn(x) = x * 100)             # an anonymous function as a step
fn total(a b)
  x = a |> parse_int?                   # ? applies to parse_int(a)
  Ok(x + b)
end
print(total("2" 3) total("two" 3))
```

```text
13
6
Some(3)
HI
12
5
300
Ok(5) Err("\"two\" is not a whole number")
```

### 3.7 Indexing

| Written | Gives | When it fails |
|---------|-------|---------------|
| `list[i]` | the element at position `i` (from 0); `-1` is the last, `-2` the one before... | E007 out of range, E005 if `i` is not an Int |
| `text[i]` | the character at position `i`, as a text | E007, E005 |
| `record["name"]` | the field with this name | E010 if there is none |
| `dict[key]` | the value of this key | E010 if there is none |

`get(x i)` does the same but returns an Option instead of failing. To give an
element a new value, write `list[i] = value`
([4.2](#42-giving-a-name-a-new-value)).

### 3.8 Fields and method calls

`value.name` reads a field: the field of a record, or the field of a variant
named in its `type` (`Circle(2).radius`). A missing field is error E010. The
name after the dot may be any name, a keyword or a reserved word.

`value.name(args)` is a **method-style call**:

- if `value` is a record that has a field `name`, it calls the function stored
  in that field with `args` (the record itself is not passed);
- otherwise it calls the function `name` visible at that place with
  `(value, args...)`: `"hi".upper()` is `upper("hi")`, `10.max(20)` is
  `max(10 20)`.

`value.name` **without parentheses** reads the field `name` when the value
has one (a record field, or a field of a variant); when it has none, it calls
the function `name` with the value: `xs.sum` is `sum(xs)`, `"hi".upper` is
`upper("hi")`, `shape.area` is `area(shape)` when `Circle` has no field
`area`. The field always wins, so existing records keep their meaning. A
name ending with `?` works the same way: `ada.adult?`, `xs.is_empty`. When there
is neither a field nor a function, it is error E010.

The checker warns (W005) when no function and no record field of the file has
this name. A line that starts with `.` continues the previous line, so method
calls can be chained over several lines, one step per line, the way Ruby
programs are written (blank lines and comments may come between the steps).

```rythme
type Shape = Circle(radius)
xs = [10 20 30]
ada = {name: "Ada" "full name": "Ada Lovelace"}
print(xs[0] xs[-1] "été"[1] ada.name ada["full name"] Circle(2).radius)
print("hello".upper() [3 1 2].sort() 10.max(20))
calc = {twice: fn(x) = x * 2}
print(calc.twice(21))                   # the function stored in the field
print(get(xs 5))
print(xs[5])
```

```text
10 30 t Ada Ada Lovelace 2
HELLO [1 2 3] 20
42
None
error[E007]: index 5 is out of range: the list has 3 element(s)
 --> 25-access.ry:9:10
  |
9 | print(xs[5])
  |          ^ no element here
  |
  = help: valid indices go from 0 to 2 (or -1 for the last element)
  = help: to get an Option instead of an error, use `get(x 5)`
  = more about this error: `rythme explain E007`
```

Without parentheses, and over several lines:

```rythme
xs = [3 1 4 1 5 9 2 6]
print(xs.sum xs.len xs.sort.first "rythme".upper xs.unique.len)
top = xs
  .sort
  .reverse
  # the three largest
  .first(3)
print(top)
point = {x: 1 sum: "a field"}
print(point.sum)                        # the field wins over the function
```

```text
31 8 Some(1) RYTHME 7
[9 6 5]
a field
```

### 3.9 `if`

```text
if condition then value else other_value

if condition then
  statements
else if other_condition then
  statements
else
  statements
end
```

The condition must be a Bool (E005). Only the chosen branch is evaluated.
On one line, each branch is a single expression; when the `if` is a
statement, a branch may also give a value to a name
(`if x > best then best = x`, see
[4.2](#42-giving-a-name-a-new-value)). When a branch starts on
the line after `then` or `else`, the branches hold statements, like a block
([3.11](#311-blocks-and-do)), and one `end` closes the whole chain. The value
of the `if` is the value of the chosen branch.

```rythme
fn sign(n) = if n < 0 then "negative" else if n == 0 then "zero" else "positive"
print(sign(-2) sign(0) sign(3))
fn describe(n)
  if n > 100 then
    print("a big number")
    "big"
  else
    "small"
  end
end
print(describe(500))
```

```text
negative zero positive
a big number
big
```

**Without `else`**, an `if` does something, or nothing. It may be a
statement, the last line of a function or of a block, the body after the `=`
of a function, a branch or a case. It gives `()` when the condition is false.

```rythme
stock = 3
if stock < 5 then print("only {stock} left")
if stock == 0 then
  print("sold out")
end
for n in 1..5 do if n > 3 then print(n) end
```

```text
only 3 left
4
5
```

When the value of an `if` is used, the `else` is needed (E019): after a `=`,
as an argument, in a text... and in the last line of a function, when the
branch only computes a value.

```rythme
x = 5
label = if x > 0 then "positive"
```

```text
error[E019]: this `if` has no `else`
 --> 26b-if-error.ry:2:9
  |
2 | label = if x > 0 then "positive"
  |         ^^ its value is used: it needs both cases
  |
3 | 
  | - expected `else` here
  |
  = help: to give a value, `if` needs both cases:
        if age >= 18 then "adult" else "minor"
  = more about this error: `rythme explain E019`
```

**The `end` may be left out** when each branch is a single expression, with an
`else`, as before Rythme 3.0.1: a program is first read this way, so that it
keeps its meaning. When it cannot be, an `end` closes the `if` at the same
indentation; when the code is not indented, every `if` on several lines
needs its `end`. `rythme fmt` keeps the form of the author. Without `end`, a
second line under the `else` is not part of it: the checker warns (W013).

**`if not`** tests the opposite of a condition: `not` comes after the
comparisons ([3.1](#31-operators-precedence-and-associativity)), so
`if not stock > 0` is `if not (stock > 0)`. The Ruby form
`unless condition then a else b` was removed in Rythme 3.0: it is error
E028, and `rythme fix` writes `if not condition then a else b`.

```rythme
fn describe(stock) = if not stock > 0 then "sold out" else "{stock} left"
print(describe(0) describe(3))
```

```text
sold out 3 left
```

### 3.10 `match` and patterns

```text
match subject
  pattern -> result
  pattern if guard -> result
  ...
end
```

The subject is written on the same line as `match`; each case starts on its
own line (or after a `;`), and `end` closes the `match`. There must be at
least one case, and no `|` before a case. The result may start on the line
after `->`. It is one expression: for a result on several lines, write
`Ok(x) -> do`, the lines, then `end` (or call a function); indented lines
under a case are not part of it, and the error says so.

The cases are tried **in order**. The first case whose pattern matches the
value, and whose guard (if any) is `true`, is chosen; the names bound by the
pattern are visible in its guard and its result. If no case matches, the
program stops with error E006. Before running, the checker warns about
forgotten cases it can prove (W002), about cases placed after a case that
accepts everything or the same values, and empty ranges (W004), and about
ranges that overlap (W010).

| Pattern | Matches |
|---------|---------|
| `_` | anything; binds nothing |
| `name` | anything; binds it to `name` |
| `42`, `-1`, `2.5`, `-0.5` | a number equal to this one (an Int pattern matches an equal Float, and the other way round: `0` matches `0.0`) |
| `1..9`, `-5..-1`, `0.0..0.5` | a number from the first to the second, both included: an Int or a Float (`89.5` matches `0..100` but neither `0..89` nor `90..100`). The bounds are numbers written in the code |
| `"text"` | exactly this text (no `{...}` in a pattern) |
| `"Mr " + name`, `"#" + _` | a text that starts with this text; `name` is bound to the rest of the text (after `+` comes a name or `_`) |
| `true`, `false` | this Bool |
| `()` | the unit value |
| `Leaf`, `None` | this constructor without fields |
| `Circle(p)`, `Rect(p1 p2)` | a variant of this constructor whose fields match the patterns |
| `[]`, `[p]`, `[p1 p2]` | a list of exactly this length whose elements match |
| `[p1 ..rest]`, `[p1 ..]`, `[..rest]` | a list of at least this length; `rest` is bound to the remaining elements. `..` must come last |
| `{name}`, `{name age: p}`, `{"full name": p}`, `{name ..}` | a record that has at least these fields (it may have others); `{name}` is short for `{name: name}`; a `..` among the fields changes nothing (`{name ..}` is `{name}`), and `{name, ..others}` is E001: the other fields cannot be given a name; `{}` matches any record |
| `p1 \| p2 \| p3` | any of the alternatives; alternatives cannot bind names (E001) |
| `(p)` | the same as `p` |

A name may appear only once in a pattern (E011): to compare two parts, use
two names and a guard, `[a, b] if a == b -> ...`. A constructor used in a
pattern must exist (E003) and have the right number of fields (E004).

```rythme
type Shape = Circle(radius) | Rect(width height) | Dot

fn describe(value) = match value
  0 -> "the number zero"
  -1 | -2 -> "minus one or minus two"
  2.5 -> "two and a half"
  "hi" -> "a greeting"
  true -> "true"
  () -> "the unit value"
  [] -> "an empty list"
  [x] -> "a list with one element, {x}"
  [first ..rest] if len(rest) > 3 -> "a long list starting with {first}"
  [first second ..] -> "a list starting with {first}, {second}"
  {name age: 36} -> "{name}, 36 years old"
  {name} -> "a record with a name: {name}"
  Circle(r) -> "a circle of radius {r}"
  Rect(w h) if w == h -> "a square"
  Rect(_ _) | Dot -> "a rectangle or a dot"
  Some(Some(v)) -> "an Option inside an Option: {v}"
  _ -> "something else"
end

samples = [0 -2 2.5 "hi" true () [] [7] 1..10 [1 2 3]
  {name: "Ada" age: 36} {name: "Alan" age: 41} Circle(1) Rect(2 2) Dot Some(Some(4)) 0.0 99]
samples |> each(fn(v) = print(describe(v)))
```

```text
the number zero
minus one or minus two
two and a half
a greeting
true
the unit value
an empty list
a list with one element, 7
a long list starting with 1
a list starting with 1, 2
Ada, 36 years old
a record with a name: Alan
a circle of radius 1
a square
a rectangle or a dot
an Option inside an Option: 4
the number zero
something else
```

When no case matches:

```rythme
fn name(n) = match n
  1 -> "one"
  2 -> "two"
end
print(name(1))
print(name(3))
```

```text
warning[W002]: this `match` does not handle every case
 --> 27b-nomatch.ry:1:14
  |
1 | fn name(n) = match n
  |              ^^^^^^^
  |
  = note: not handled: `_`
  = help: add a last case `_ -> ...` for all the other values

one
error[E006]: no case of this `match` handles Int 3
 --> 27b-nomatch.ry:1:20
  |
1 | fn name(n) = match n
  |                    ^ this value
  |
  = help: add a case for this value, or a last case `_ -> ...` that handles everything else
  = call trace (most recent first):
      in `name` called at 27b-nomatch.ry:6:7
  = more about this error: `rythme explain E006`
```

Ranges and the start of a text:

```rythme
fn grade(score) = match score
  90..100 -> "A"
  70..89 -> "B"
  0..69 -> "C"
  _ -> "not a score"
end

fn coin(0.0..0.5) = "heads"
fn coin(_) = "tails"

fn polite("Mr " + name) = "Dear Mister {name}"
fn polite("Ms " + name) = "Dear Madam {name}"
fn polite(name) = "Dear {name}"

print([95 70 100.0 89.5 -3] |> map(grade))
print(coin(0.25) coin(0.75) coin(-2))
print(polite("Mr Smith") "/" polite("Ms Lee") "/" polite("Ada"))
```

```text
["A" "B" "A" "not a score" "not a score"]
heads tails tails
Dear Mister Smith / Dear Madam Lee / Dear Ada
```

A range never covers every number, so a `match` on numbers still needs a last
case `_` (W002). The checker reports, before running, a range that shares
numbers with a range before it (W010: these numbers always go to the first
one), a case whose numbers are all handled by the cases before it, even by
several of them together (W004), and an empty range like `99..65` (W004):

```rythme
fn age_group(age) = match age
  0..18 -> "young"
  18..64 -> "adult"
  20..30 -> "twenties"
  99..65 -> "senior"
  _ -> "older"
end
print(age_group(18))
```

```text
warning[W010]: these ranges overlap
 --> 54-ranges.ry:3:3
  |
3 |   18..64 -> "adult"
  |   ^^^^^^ 18 is also here
  |
2 |   0..18 -> "young"
  |   ----- 18 goes here, the first that fits
  |
  = help: both ends of a range are included: make the ranges follow each other without overlapping, like `0..9` then `10..19`

warning[W004]: this case can never be reached
 --> 54-ranges.ry:4:3
  |
4 |   20..30 -> "twenties"
  |   ^^^^^^
  |
3 |   18..64 -> "adult"
  |   ------ this case already handles these values
  |
  = help: a value goes to the first case that fits: remove this case, or change it

warning[W004]: this range never matches
 --> 54-ranges.ry:5:3
  |
5 |   99..65 -> "senior"
  |   ^^^^^^ no number goes from 99 up to 65
  |
  = help: a range goes from the smaller number to the larger one: `65..99`

young
```

Only the start of a text can be matched: for its end, or for bounds that are
names, use a guard (`s if ends_with(s "!") -> ...`,
`n if n >= low -> ...`).

Patterns are also used in definitions (`[a b] = list`, see
[4.1](#41-names)) and in function parameters (see [4.5](#45-functions)).

### 3.11 Blocks and `do`

A **block** is a sequence of statements, one per line, closed by `end`. The
body of a function written on several lines, the body of a `test` written on
several lines, the body of a `for` or of a `while` written on several lines
([3.17](#317-going-through-a-list-for)) and `do ... end` are blocks. A
statement gives a value to names (`pattern = expression`,
`name += expression`, `xs[0] = expression`), defines a local `fn`, is `break`
or `continue` in a loop, or is an expression.

- The value of a block is the value of its **last statement**, when it is an
  expression. When the last statement is a definition, or the block is empty,
  the value is `()`.
- An expression statement that is not the last one must have an effect: it
  must call a function, use `?` or `return`, loop, or give a new value to a
  name of the code around it. Otherwise its value would be lost, and this
  is error E024. In the body of a loop, whose value nothing uses, this is
  true of the last one too: `for x in xs do total + x` is an error.
- `do ... end` is an expression: a block written anywhere a value is
  expected. It opens a new scope (see [4.3](#43-scopes-and-shadowing)). It
  may be written on one line: `do 1 + 1 end`.
- `type`, `test` and `use` are only allowed at the top level of a file.

```rythme
fn describe(n)
  kind = if n % 2 == 0 then "even" else "odd"
  "{n} is {kind}"                 # the last line gives the result
end
fn nothing()
end
area = do
  width = 3
  height = 4
  width * height
end
print(do 1 + 1 end describe(7) nothing() area)
```

```text
2 7 is odd () 12
```

### 3.12 Anonymous functions

```text
fn(parameters) = expression

fn(parameters)
  statements
end
```

An anonymous function is a value. Its parameters are patterns, like those of
named functions, and the last ones may have a default value
(`fn(x n = 2) = x * n`). It can use the names visible where it is written (it is a
**closure**): made inside a function, it keeps the values that the names of
that function had when it was made; the names of the top level are read when
it runs ([4.2](#42-giving-a-name-a-new-value)). The body of the one-line form
extends as far right as possible. An anonymous function has
a single definition and no guard: use `match` inside it to choose between
cases. When it is defined by `name = fn(...) ...`, at the top level or
inside a block, the function can call itself by `name` (in a function, a
name that already had a value is read as it was: `f = fn(x) = f(x) + 1`
calls the function that `f` was). A named function (`fn name(...)`) cannot be written
inside an expression (E001). An anonymous function is the only way to write
a function without a name: Ruby blocks were removed in Rythme 3.0
([3.14](#314-functions-given-to-calls)).

```rythme
double = fn(x) = x * 2
fn adder(n) = fn(x) = x + n           # the anonymous function keeps n
add10 = adder(10)
show = fn(x)
  y = x * 2
  "value: {y}"
end
print(double(4) add10(5) show(3))
print([[1 2] [3 4]] |> map(fn([a b]) = a * b))
fn countdown(n)
  step = fn(k) = if k == 0 then "liftoff" else "{k} " + step(k - 1)
  step(n)
end
print(countdown(3))
```

```text
8 15 value: 6
[2 12]
3 2 1 liftoff
```

### 3.13 Lists and records

`[a b c]` builds a list. `..xs` inside the brackets inserts all the
elements of the list `xs`, at any position (`[0 ..xs 9]`); spreading a
value that is not a list is E005.

`{name: value ...}` builds a record. The field name may be a name, a
keyword, a reserved word, a capitalized name or a text (`{"full name": x}`).
`{name}` is short for `{name: name}`. `..r` copies all the fields of the
record `r`. The items are processed from left to right: a later field with
the same name replaces the earlier value but keeps its position. Writing the
same field name twice explicitly is E011. **This is how a record is
"updated"**: `{..ada born: 1816}` is a new record; `ada` does not change.
When the name `ada` itself must have the new record, `ada.born = 1816` is
shorter ([4.2](#42-giving-a-name-a-new-value)).

Trailing commas are allowed in both.

```rythme
ada = {name: "Ada" born: 1815}
print({..ada born: 1816} {..ada city: "London"} {city: "Paris" born: 0 ..ada})
name = "Grace"
print({name born: 1906})
xs = [1 2]
print([0 ..xs 3] xs + [9] 1..5 5..1)
```

```text
{name: "Ada" born: 1816} {name: "Ada" born: 1815 city: "London"} {city: "Paris" born: 1815 name: "Ada"}
{name: "Grace" born: 1906}
[0 1 2 3] [1 2 9] [1 2 3 4 5] []
```

### 3.14 Functions given to calls

A function given to another function is an argument like any other, written
inside the parentheses of the call: the name of a function (`map(xs len)`),
or an anonymous function ([3.12](#312-anonymous-functions)), on one line
(`fn(x) = x * 2`) or on several lines, from `fn(x)` to its `end`.

- The body of `fn(x) = ...` extends as far right as possible: give such a
  function as the last argument (`fold(xs 0 fn(sum x) = sum + x)`), or put
  it between parentheses.
- Its parameters are patterns, as in any function: `fn([a b]) = a * b`,
  `fn({name ..}) = name`; a dict gives `each`, `filter` and `reject` the key
  and the value (`fn(k v) = ...`).
- To do something with each element (print it, write it to a file), a `for`
  loop ([3.17](#317-going-through-a-list-for)) is simpler than `each` with a
  function.

```rythme
names = ["Ada" "Grace" "Alan"]
print(names |> map(len))                      # the name of a function
print(names |> filter(fn(n) = len(n) > 3))    # a function on one line
total = [1 2 3] |> fold(0 fn(sum x) = sum + x)
described = names |> map(fn(name)             # on several lines, up to `end`
  n = len(name)
  "{name}: {n} letters"
end)
print(total described)
for [i name] in enumerate(names) do print(i name) end
```

```text
[3 5 4]
["Grace" "Alan"]
6 ["Ada: 3 letters" "Grace: 5 letters" "Alan: 4 letters"]
0 Ada
1 Grace
2 Alan
```

**Before Rythme 3.0**, a function could also be given as a Ruby **block**,
written after the call: `xs.map do |x| x * 2 end`, `xs.filter { |x| x > 2 }`,
`f(xs) do |x| ... end`. Blocks were removed in 3.0: each one is error E028,
and `rythme fix` moves the function inside the parentheses
(`xs.map(fn(x) = x * 2)`, `f(xs fn(x) ...)`) and writes a block given
to `each` as a `for` loop.

```rythme
xs = [1 2 3]
print(xs.map do |x| x * 2 end)
```

```text
error[E028]: a block `do |x| ... end` was removed in Rythme 3.0
 --> 30-block.ry:2:14
  |
2 | print(xs.map do |x| x * 2 end)
  |              ^^ a block
  |
  = note: Rythme 3.0 has one way to write each thing; `rythme fix` rewrites this for you
  = help: give the function inside the parentheses of the call: `xs.map(fn(x) = x * 2)`
  = more about this error: `rythme explain E028`
```

### 3.15 Calls always have parentheses

A call always puts its arguments between parentheses, even when there is
only one or none: `print("Hello")`, `print(x y)`, `today()`. `await task`
([4.11](#411-tasks-async-fn-and-await)) is the only call written without
them.

**Before Rythme 3.0**, a statement could call a function without
parentheses, as in Ruby: `print "Hello"`, `print x y`, `assert_eq a b`.
This was removed in 3.0: it is error E028, and `rythme fix` adds the
parentheses (`print("Hello")`, `print(x y)`).

```rythme
name = "Ada"
print "Hello, {name}!"
```

```text
error[E028]: a call without parentheses was removed in Rythme 3.0
 --> sample.ry:2:1
  |
2 | print "Hello, {name}!"
  | ^^^^^ write `print(...)`
  |
  = note: Rythme 3.0 has one way to write each thing; `rythme fix` rewrites this for you
  = help: a call always puts its arguments between parentheses: `print("Hello")`, `print(x y)`
  = more about this error: `rythme explain E028`
```

### 3.16 Without commas: a space separates the values

As in REBOL, the commas between the elements of a bracket may be left out:
`[1 2 3]` is `[1, 2, 3]`, `f(a b)` is `f(a, b)`, `{name: "Ada" age: 36}` is
`{name: "Ada", age: 36}`. It works everywhere elements follow each other:
lists, the arguments of a call, records, the parameters of a function
(`fn area(w h)`, `fn(acc x)`), patterns (`[first ..rest]`, `Rect(w h)`), types
(`Result(Int Text)`, `{name: Text age: Int}`) and the fields of a variant.

**A space separates the values.** Among elements, a `-` or a `..` after a
space and touching what follows, a `[` after a space and a `(` after a
space start a new element: `[1 -2]` is two numbers, `[x -1]` two values,
`[[1] [2]]` two lists, `[xs [0]]` a list and `[0]`, `[f (x)]` a function and
a value, `[0 ..rest]` puts the elements of `rest` after `0`. Without the
space, or with a space on both sides of `-`, it is one value: `x - 1`,
`x-1`, `xs[0]`, `f(x)`. The rule is the same with commas: `[x -1, 2]` is
three values, `[x - 1, 2]` two.

`rythme fmt` writes code without commas, and values are shown the same way,
as they are written in code: `print([1 -2])` shows `[1 -2]`,
`print([[1] [2]])` shows `[[1] [2]]`. No value is shown with a comma.

```rythme
xs = [3 1 2]
p = {name: "Ada" age: 36}
fn area(w h) = w * h
print(len(xs) area(2 3) p.name)
print([[1 2] [3 4]] {..p age: 37})
fn total([]) = 0
fn total([x ..rest]) = x + total(rest)
print(total(xs) map(xs fn(x) = x * 10))
n = 10
print("n:" n [n - 1] [n -1] [0 ..xs] max(3 -1))
```

```text
3 6 Ada
[[1 2] [3 4]] {name: "Ada" age: 37}
6 [30 10 20]
n: 10 [9] [10 -1] [0 3 1 2] 3
```

Outside a sequence of elements, there is only one value: after `=`, in an
operation, in the condition of an `if`, its branch after `then` and what a
`for` goes through, `x -1` subtracts, `xs [0]` is an index and `f (x)` a
call. They look like two values, so the checker warns (W012), and
`rythme fix` and `rythme fmt` write them `x - 1`, `xs[0]` and `f(x)`. Among
elements, W012 also points at a function followed by a value in parentheses
(`[f (x)]`, surely a call), and at a space that separates two values in a
bracket whose other elements are separated by commas (`[x -1, 2]`).

**Before Rythme 2.2.** Rythme 2.1 read a bracket with its commas first, and
without them only when that failed: `[1 -2]` was `[-1]`, `[x -1]` was
`[x - 1]`, `max(3 -1)` was `max(2)`, `[[1] [2]]` an index and `[xs [0]]` was
`[xs[0]]`; values were shown with a comma there: `[1, -2]`. W012 finds what
changes meaning in code written for 2.1 (`[x -1, 2]`, `[f (x)]`), and
`rythme fmt` writes the new form.

### 3.17 Going through a list: `for`

```text
for pattern in expression do
  statements
end
```

`for x in xs do ... end` runs its body once for each element of `xs`, in
order: `each(xs f)` ([6](#6-standard-library)) does the same for a function
`f` already written. The loop gives `()`.

The body runs **in the code the loop is written in**: it reads the names
around the loop, and it may give them new values
([4.2](#42-giving-a-name-a-new-value)). A name first given a value in the
body, like the names after `for`, belongs to the body: it is new at each
turn and gone after the loop. `return` ([3.19](#319-leaving-a-function-return))
and `?` in the body leave the function the loop is in. What the loop goes
through is computed once, before the first turn.

To compute a value from a whole list, `map`, `filter`, `fold` or `sum` are
often shorter than a loop. `break` leaves the loop before its end, and
`continue` goes on with its next turn
([3.20](#320-leaving-a-loop-break-and-continue)).

- What follows `for` is a pattern, as for the parameters of a function
  ([3.10](#310-match-and-patterns)): `for [i x] in enumerate(xs)` takes each
  pair apart, `for {name age} in people` each record, `for Some(x) in xs`
  each `Some`; it may have a type (`for x: Int in xs`).
- The name of the loop is **a name of its own**: a new value for it, or for a
  part of it, does not change the list. To change the list, use the index:
  `for [i e] in enumerate(enemies) do enemies[i].hp -= 1`. A change of the
  name that nothing reads afterwards gives warning W001, which says this.
- What the loop goes through may be a list (`1..5` too), a dict or a set
  ([2.15](#215-dict-and-set)). A dict gives two names, the key and the value
  (`for key value in ages`), in the order of its keys; a set gives its
  elements in order.
- The body is a block ([3.11](#311-blocks-and-do)) closed by `end`. **On
  one line, `end` is not needed**: when a statement follows `do` on the same
  line, the loop is that one statement (`for x in xs do print(x)`), and the
  next line is not part of it. (`for x in xs do print(x) end`, with its
  `end` on the same line, is accepted too.)
- `in` means something only there: elsewhere it is a name like any other.

```rythme
for x in [3 1 2] do
  print("item {x}")
end
for [i name] in enumerate(["Ada" "Alan"]) do print("{i}: {name}")
people = [{name: "Ada" age: 36} {name: "Alan" age: 41}]
oldest = people[0]
for person in people do
  if person.age > oldest.age then
    oldest = person
  end
end
print("the oldest is {oldest.name}")
for name age in dict([["Ada" 36] ["Alan" 41]]) do print(name age)
total = 0
for row in 1..3 do
  for col in 1..3 do total += row * col
end
print(total)
```

```text
item 3
item 1
item 2
0: Ada
1: Alan
the oldest is Alan
Ada 36
Alan 41
36
```

The errors say what to write: `for x in 5` is error E005 (the loop goes
through a list, a dict or a set), two names on a list or one on a dict are
E004, and a missing `in` or `do` is E001, with the shape of a loop:

```rythme
for x in 5 do print(x)
```

```text
error[E005]: `for` goes through a list, a dict or a set, but got Int 5
 --> loop.ry:1:10
  |
1 | for x in 5 do print(x)
  |          ^ not a list
  |
  = help: a loop is written `for x in list do ... end`; `for i in 1..5 do ... end` counts from 1 to 5
  = more about this error: `rythme explain E005`
```

### 3.18 Repeating: `while`

```text
while condition do
  statements
end
```

`while condition do ... end` computes the condition; while it is `true`, it
runs its body and starts again. Like `for`, it runs in the code it is
written in, gives `()`, and is complete without `end` when its body follows
`do` on the same line. The condition must be `true` or `false` (E005). A
loop whose body changes nothing the condition reads never ends, unless
`break` leaves it ([3.20](#320-leaving-a-loop-break-and-continue)): stop the
program with Ctrl+C (in the playground, with the **Stop** button).

```rythme
n = 27
steps = 0
while n != 1 do
  n = if n % 2 == 0 then n // 2 else 3 * n + 1
  steps += 1
end
print("{steps} steps")
power = 1
while power < 1000 do power *= 2
print(power)
```

```text
111 steps
1024
```

### 3.19 Leaving a function: `return`

The value of a function is the value of its last line ([4.5](#45-functions)):
most functions need no `return`. `return value` leaves the function at
once, with this value, from anywhere in its body: a branch of an `if`, a
loop. `return` alone gives `()`. It leaves the function it is written in (an
anonymous function, when it is in one), and it is only allowed inside a
function or a test (E016).

```rythme
fn index_of_first_negative(xs)
  for [i x] in enumerate(xs) do
    if x < 0 then return i
  end
  -1
end
fn describe(n)
  if n < 0 then return "negative"
  if n == 0 then return "zero"
  "positive"
end
print(index_of_first_negative([3 -1 -2]) index_of_first_negative([]) describe(0))
```

```text
1 -1 zero
```

```rythme
return 1
```

```text
error[E016]: `return` can only be used inside a function
 --> return.ry:1:1
  |
1 | return 1
  | ^^^^^^^^
  |
  = help: outside of a function, the code runs to its last line: put what follows in an `if`
  = more about this error: `rythme explain E016`
```

### 3.20 Leaving a loop: `break` and `continue`

`break` leaves the loop at once: the program goes on after its `end`.
`continue` goes on with the next turn: the rest of the body does not run this
time. Both are written alone, on their own line or after `then`, `else`, `->`
or `do`, and give no value.

```rythme
for x in [3 8 -1 5] do
  if x < 0 then break         # the loop stops here: 5 is never read
  if x == 3 then continue     # nothing more for 3
  print(x)
end
n = 0
while true do                 # a loop that only `break` can stop
  n += 1
  if n * n > 50 then break
end
print("{n} is the first number whose square is over 50")
```

```text
8
8 is the first number whose square is over 50
```

They act on the **nearest** `for` or `while` around them, through the `if`,
`match` and `do` in between. To leave two loops at once, put them in a
function and use `return` ([3.19](#319-leaving-a-function-return)).

A function is not a loop: in a function given to `each` or `map`, or outside
of any loop, they are error E016.

```rythme
each([1 2 3] fn(x) = if x > 2 then break)
```

```text
error[E016]: `break` can only be used in a loop
 --> break.ry:1:36
  |
1 | each([1 2 3] fn(x) = if x > 2 then break)
  |                                    ^^^^^ no loop around it
  |
  = help: a function given to `each` or `map` cannot stop it: use a loop, which `break` leaves:
        for x in xs do
          if x > 3 then break
          print(x)
        end
  = more about this error: `rythme explain E016`
```

They are not keywords: a program written before Rythme 4.1 that has a
name `break` or `continue` runs as before, and in that file the word is this
name.

---

## 4. Definitions

### 4.1 Names

`pattern = expression` gives names to a value, at the top level or in a
block. The left side is usually a name, but may be any pattern of `match`
(see [3.10](#310-match-and-patterns)) that takes the value apart: `_`, a list
pattern (`[a b]`, `[first ..rest]`, `[first ..]`), a record pattern
(`{name born: year}`, `{name ..}`), a constructor pattern (`Some(v)`) or a
literal. If the value does not match, the program stops with E006 (found
before running when the kind of the value is certain). The value may start
on the line after `=`.

As in `match`, `{name, ..others}` is E001: the other fields of a record
cannot be given a name (write `{name ..}`, or use `remove`). A guard is not
allowed (use `match`), and alternatives (`|`) only inside brackets, where
they cannot give names: `Some(1 | 2) = x` only checks the value.

```rythme
[a b] = [1 2]
{name born: year} = {name: "Ada" born: 1815 city: "London"}
[head ..tail] = 1..4
[top ..] = ["x" "y" "z"]
{city ..} = {name: "Ada" city: "London"}
Some(v) = Some(5)
print(a b name year head tail top city v)
[x y] = [1 2 3]
```

```text
1 2 Ada 1815 1 [2 3 4] x London 5
error[E006]: the value List [1 2 3] does not match this pattern
 --> 40-bindings.ry:8:1
  |
8 | [x y] = [1 2 3]
  | ^^^^^
  |
  = help: use `match` to handle the different possible shapes of a value
  = more about this error: `rythme explain E006`
```

```rythme
ada = {name: "Ada" born: 1815}
{name ..others} = ada
```

```text
error[E001]: a record pattern cannot give a name to the other fields
 --> 40b-rest.ry:2:9
  |
2 | {name ..others} = ada
  |         ^^^^^^
  |
  = help: write `{name ..}` to ignore the other fields; for a record without some fields, use `remove(record "name")`
  = more about this error: `rythme explain E001`
```

### 4.2 Giving a name a new value

`name = expression`, for a name that already has a value, gives it a new
one: the expression is computed first (it may read the old value), then the
name means the new value. `name += expression` is `name = name + expression`,
and `-=`, `*=`, `/=` work the same way. A pattern gives new values to those
of its names that have one: `[a b] = [b a]` swaps `a` and `b`.

```rythme
total = 1
total = total + 1
total += 10
total *= 2
name = "Ada"
name += " Lovelace"
[a b] = [1 2]
[a b] = [b a]
print(total name a b)
```

```text
24 Ada Lovelace 2 1
```

On one line, a branch of an `if` that is a statement, and a case of a
`match`, may give a value to a name:

```rythme
best = 0
evens = 0
for x in [3 8 5] do
  if x > best then best = x
  match x % 2
    0 -> evens += 1
    _ -> ()
  end
end
print(best evens)
```

```text
8 1
```

**Values themselves never change.** No function changes the list,
the record or the dict it is given: `push(xs 4)` gives a new list, and `xs` stays as it is
until the name is given the new list. Another name for the old value keeps
it, so that a value given to a function, or kept in a list, is never changed
behind your back.

```rythme
xs = [1 2]
ys = xs
xs = push(xs 3)
print(xs ys)
```

```text
[1 2 3] [1 2]
```

**A part of a value gets a new value through its name.** `xs[0] = 9` means
exactly `xs = set_at(xs 0 9)`, `p.x = 3` means `p = {..p x: 3}`, and
`d["k"] = 2` means `d = put(d "k" 2)`: the name gets a new value, and another
name for the old one keeps it. `+=`, `-=`, `*=` and `/=` work too, and a part
may be deeper: `game.player.score += 1`, `grid[y][x] = 1`. A loop may fill a
long list this way: the list is not copied at each turn.

```rythme
xs = [1 2]
ys = xs
xs[0] = 9
p = {x: 1 home: {rooms: [2 3]}}
p.home.rooms[-1] += 1
print(xs ys p)
```

```text
[9 2] [1 2] {x: 1 home: {rooms: [2 4]}}
```

- What is changed is a **name**, then one part or more (`.field` or
  `[index]`): a call or a value written in the code has no name to change
  (E001), and a name must have a value first (E003).
- In a **list**, the position must exist (E007): to add an element, write
  `xs += [x]`. `xs[-1]` is the last one.
- In a **dict**, a new key is added. In a **record**, `=` may add a field, and
  `p.x += 1` needs the field to be there (E010).
- A **text** changes only as a whole (`s = replace(s "a" "b")`), and a value of
  one of your types is built again with its constructor (E005).
- The name of a `for` is a name like the others: `e.hp -= 1` changes `e`, not
  the list it comes from ([3.17](#317-going-through-a-list-for)).
- Each index, then the value, is computed once, from left to right.

```rythme
stock = dict([["apples" 3]])
stock["pears"] = 5
stock["apples"] += 1
print(stock)
xs = [3 1 2]
xs[5] = 1
```

```text
dict("apples" => 4 "pears" => 5)
error[E007]: index 5 is out of range: the list has 3 element(s)
 --> part.ry:6:4
  |
6 | xs[5] = 1
  |    ^ no element here
  |
  = help: valid indices go from 0 to 2 (or -1 for the last element)
  = help: to add an element at the end of a list, use `xs += [x]`
  = more about this error: `rythme explain E007`
```

**A function cannot change a name defined outside of it.** In a function
(named or anonymous) and in a test, `name = expression` gives a new value
to a name of this function (a parameter, or a name it has given a value
to), or else makes a new name that belongs to it: what a function does to
its names stays inside it. A part follows the same rule: `xs[0] = 9` in a
function changes only a `xs` of this function. To change a name of the code
that calls it, a function gives the new value back, and the caller keeps it.
Writing `score = score + 1` in a function, for a `score` defined outside of it, is
error E011, found before the program runs:

```rythme
score = 0
fn hit()
  score = score + 1
end
hit()
```

```text
error[E011]: `score` is defined outside of this function, which cannot change it
 --> 41-outside.ry:3:3
  |
3 |   score = score + 1
  |   ^^^^^ changed here
  |
1 | score = 0
  | ----- defined here
  |
  = help: a function cannot change a `score` defined outside of it: make the new value the last line of `hit`, and keep it where you call it:
        score = hit()
  = more about this error: `rythme explain E011`
```

```rythme
score = 0
fn hit(score) = score + 1
score = hit(score)
score = hit(score)
print(score)
```

```text
2
```

A function reads the names of the top level **when it runs**: it sees the
values they have then. An anonymous function made inside a function keeps
the values that the names of that function had **when it was made**: a
later change of these names does not change what it sees.

```rythme
factor = 2
fn scale(x) = x * factor
factor = 10
print(scale(4))
fn make()
  n = 1
  get = fn() = n
  n = 2
  [get() n]
end
print(make())
```

```text
40
[1 2]
```

A function, a type, a constructor and a used file keep their names: giving
a value to the name of a function of the same scope is E011.

### 4.3 Scopes and shadowing

A scope is: the top level of a file; one definition of a function (its
parameters and the statements of its body share a single scope); each `do`
block, each branch of an `if` on several lines, each body of a loop; each
`match` case; each anonymous function.

- `name = value` gives a new value to the name when the same function (or,
  outside of functions, the top level) already has it, in this scope or in
  a scope around it; otherwise it makes a new name, which belongs to the
  scope it is written in and is gone at its end.
- A function is a border: its parameters and the names it makes are its
  own. They **may reuse a name** of the outside, which then hides the outer
  one in the function: a parameter may have the name of a top-level value.
  The names of a pattern of `match` and the names of a `for` are always new
  too.
- A pattern cannot bind the same name twice (E011).
- A local name may hide a built-in function silently; a top-level definition
  that hides a built-in function gives warning W003.
- The names brought in by `use "file.ry"` count as top-level names:
  defining one of them again is E011. With `use geometry`, only the name
  `geometry` is taken (see 4.9).

```rythme
x = 1
fn times_ten(x) = x * 10     # a parameter may reuse an outer name
fn g(n)
  y = n + 1
  z = do
    y = 100                  # `y` exists in `g`: it gets a new value
    w = 5                    # `w` is new: it belongs to this block
    y + w
  end
  [y z]
end
print(x times_ten(2) g(1))
```

```text
1 20 [100 105]
```

### 4.4 The order of the top level

Before a file runs, all its `type` definitions and all its top-level `fn`
definitions are registered. A function or a constructor can therefore be used
anywhere in the file, even above its definition, and top-level functions can
call each other in any order.

Then the definitions `name = ...` and the expressions run **from top to
bottom**. A value can only be used after its definition: directly at the top
level, the checker reports it before running (E003); through a function
called too early, the error happens while running (E003, "not defined yet").

```rythme
print(double(21) Circle(1))     # functions and types are known in the whole file
fn double(x) = x * 2
type Shape = Circle(radius)
```

```text
42 Circle(1)
```

```rythme
print(limit)
limit = 10
```

```text
error[E003]: `limit` is used before being defined
 --> 48b-order.ry:1:7
  |
1 | print(limit)
  |       ^^^^^ used here
  |
2 | limit = 10
  | ----- defined later, here
  |
  = help: move the definition above this line
  = more about this error: `rythme explain E003`
```

```rythme
fn show_limit() = print(limit)
show_limit()
limit = 10
```

```text
error[E003]: `limit` is not defined yet
 --> 48c-order.ry:1:25
  |
1 | fn show_limit() = print(limit)
  |                         ^^^^^ used here
  |
3 | limit = 10
  | ----- defined later, here
  |
  = help: the file runs from top to bottom: move this definition above the line that uses it (directly or through a function)
  = call trace (most recent first):
      in `show_limit` called at 48c-order.ry:2:1
  = more about this error: `rythme explain E003`
```

The value of the last top-level expression is shown by the REPL and by
`rythme -e`, not when a file is run. Every other top-level expression must
have an effect (E024).

### 4.5 Functions

```text
fn name(parameters) = expression

fn name(parameters)
  statements
end

fn name(parameters) if guard = expression
```

- The parentheses are required, even without parameters: `fn hello() = ...`.
- Parameters are **patterns**: `fn head([x ..]) = x`, `fn greet({name}) = ...`.
- The last parameters may have a **default value**: `fn greet(name greeting =
  "Hello") = ...` (see below).
- In the block form, the body starts on the line after the parameters (or
  after the guard) and ends with `end`; its last statement gives the result.
- **Definition by cases.** Several definitions of the same function, written
  one right after the other (blank lines and comments may separate them),
  form a single function. They must have the same number of parameters (E004).
  At each call they are tried **in order**; the first one whose parameters
  all match, and whose guard (if any) is `true`, is used. If none matches,
  the program stops with E006. Definitions with the same name that are not
  consecutive are E011.
- A **guard** is evaluated after the parameters matched, with their names
  visible. If a `?` in the guard meets `None` or `Err(...)`, the whole call
  returns that value at once.
- Before running, the checker reports definitions placed after one that
  accepts every argument (W004), and, for functions of one parameter, the
  cases that no definition handles (W002).
- A function written inside a block is **local**: it is visible after its
  definition in that block and can call itself, but it only sees the names
  defined before it. Local functions written **one right after the other**
  (only blank lines and comments between them) form a group, and each
  function of the group sees all the others, in any order, as top-level
  functions do: they can call each other. A value defined between two local
  functions ends the group; to use it in both functions, define it before
  them.
- Calls with the wrong number of arguments are found before running when the
  function is known by its name (E004), otherwise while running.

```rythme
fn fib(0) = 0
fn fib(1) = 1
fn fib(n) = fib(n - 1) + fib(n - 2)

fn sign(n) if n < 0 = "negative"
fn sign(0) = "zero"
fn sign(_) = "positive"

fn greet({name}) = "Hello, {name}!"
fn hello() = "hello"

print(fib(10) sign(-5) sign(0) sign(9) greet({name: "Ada" age: 36}) hello())
```

```text
55 negative zero positive Hello, Ada! hello
```

```rythme
fn parity(n)
  fn even(0) = true
  fn even(k) = odd(k - 1)        # odd is written right after: even sees it
  fn odd(0) = false
  fn odd(k) = even(k - 1)
  if even(n) then "even" else "odd"
end
print(parity(10) parity(7))
```

```text
even odd
```

```rythme
fn name(1) = "one"
fn name(2) = "two"
print(name(3))
```

```text
warning[W002]: `name` does not handle every possible argument
 --> 43b-noclause.ry:1:4
  |
1 | fn name(1) = "one"
  |    ^^^^
  |
  = note: not handled: `_`
  = help: add a definition for it, like `fn name(_) = ...`

error[E006]: no definition of `name` accepts these arguments: name(3)
 --> 43b-noclause.ry:3:7
  |
3 | print(name(3))
  |       ^^^^^^^ called here
  |
1 | fn name(1) = "one"
  | ---------- does not match
  |
2 | fn name(2) = "two"
  | ---------- does not match
  |
  = help: add a definition that handles this case, for example one that ends with a plain name or `_`
  = more about this error: `rythme explain E006`
```

**Default values.** `name = expression` after the parameters that every call
gives: a call may leave this argument out, and the expression gives its value.

```rythme
fn greet(name greeting = "Hello") = "{greeting} {name}!"
fn box(width height = width) = width * height
rate = 0.2
fn with_tax(price tax: Float = price * rate) = price + tax
print(greet("Ada") greet("Ada" "Hi") "Grace" |> greet("Welcome"))
print(box(3) box(3 4) with_tax(10))
rate = 0.5
print(with_tax(10))
print([1 2 3] |> map(fn(x n = 2) = x * n))
print(greet("Ada" "Hi" "again"))
```

```text
error[E004]: `greet` takes 1 or 2 arguments, but 3 were given
  --> sample.ry:10:7
   |
10 | print(greet("Ada" "Hi" "again"))
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^ 3 argument(s) here
   |
 1 | fn greet(name greeting = "Hello") = "{greeting} {name}!"
   |    ----- defined here
   |
   = help: usage: `greet(name greeting = "Hello")`
   = more about this error: `rythme explain E004`
```

- The expression is computed **at each call that needs it**, never once for
  all: it sees the parameters before it and the names of the file, with the
  values they have then.
- A parameter without a default value cannot follow one that has one, and only
  a name can have one, with its type if you want (`n: Int = 2`): E001.
- Arguments are given in order: there are no named arguments.
- A function with several definitions cannot have default values (E001): keep
  one definition, with a `match` in it.
- Anonymous functions and `async fn` may have them too.

### 4.6 Recursion and tail calls

Apart from `for` ([3.17](#317-going-through-a-list-for)) and `while`
([3.18](#318-repeating-while)), repetition is written with recursion or with
the list functions (`map`, `filter`, `fold`...).

A call is a **tail call** when it is the very last thing a function does.
Tail calls do not use stack space: a function may call itself (or another
function) in tail position millions of times. A call is in tail position
when it is:

- the body of a function, or the last statement of its block;
- a branch of an `if` in tail position;
- the result of a `match` case in tail position (not its guard);
- the last statement of a `do` block in tail position;
- the right side of an `and` or `or` in tail position, when that right side is
  a call.

A pipe step `x |> f(a)` is a call. A call that is
an argument, an operand (`n * fact(n - 1)`), a condition, or followed by `?`
is not in tail position.

Other calls nest, and nesting is limited by the stack: beyond a limit, the
program stops with E014. With the `rythme` command more than
600 000 calls may nest, whatever the function (a little fewer when the calls go
through functions such as `map` that call the function given to them), and
600 in the web playground. The list functions (`map`, `fold`...) do not nest.

```rythme
fn count_down(0 acc) = acc
fn count_down(n acc) = count_down(n - 1 acc + 1)   # a tail call
fn is_even_n(0) = true
fn is_even_n(n) = is_odd_n(n - 1)                     # tail calls between two functions
fn is_odd_n(0) = false
fn is_odd_n(n) = is_even_n(n - 1)
print(count_down(1000000 0) is_even_n(1000001))
fn total([]) = 0
fn total([x ..rest]) = x + total(rest)               # not a tail call: + comes after
print(total(1..5000000))
```

```text
1000000 false
error[E014]: too many nested calls (40110 calls in progress)
 --> 44-tail.ry:9:28
  |
9 | fn total([x ..rest]) = x + total(rest)               # not a tail call: + comes after
  |                            ^^^^^^^^^^^ this call goes too deep
  |
  = help: a recursive function that never stops? Check that it always reaches a base case.
      Otherwise, use a loop, which has no limit:
        total = 0
        for x in xs do total += x
      or make the recursive call the last thing the function does, with an accumulator:
        fn add([] acc) = acc
        fn add([x ..rest] acc) = add(rest acc + x)
  = call trace (most recent first):
      in `total` (×40) called at 44-tail.ry:9:28
      … and 40070 more calls
  = more about this error: `rythme explain E014`
```

(The number of calls in progress may change with the version of Rythme.)

### 4.7 Types

```text
type Name = Variant | Variant(field, field) | ...
```

- The type name and the variant names start with an uppercase letter; field
  names start with a lowercase letter and are distinct within a variant (E011).
- A `|` may come before the first variant, and the variants may be written on
  several lines that start with `|`.
- A variant **with fields** is a constructor: a function that takes exactly
  one argument per field (E004 otherwise). A variant **without fields** is a
  value (calling it is E009).
- Constructor names are global: two types cannot have a constructor with the
  same name, and a type cannot be defined twice (E011); `Option`, `Result`
  and their constructors cannot be defined again either. The type name itself
  is not a value; it appears in `type_of` and in messages.
- A type may contain itself (trees, lists...). `type` is only allowed at the
  top level.
- Fields are read with `.field` or with patterns. Equality and order: see
  [2.11](#211-equality) and [2.12](#212-order).
- `##` comments written above a `type` document it: `help` shows them for
  each of its constructors, after the name of the type.
- The type of a field may be written after its name, for the checker:
  `Circle(radius: Float)`, and a type may take types, written as type
  variables after its name: `type Tree(a) = Leaf | Node(left: Tree(a),
  value: a, right: Tree(a))` (see [4.10](#410-written-types)).

```rythme
## A shape to draw.
type Shape =
  | Circle(radius)
  | Rect(width height)
  | Empty

fn area(Circle(r)) = pi * r * r
fn area(Rect(w h)) = w * h
fn area(Empty) = 0

shapes = [Circle(1.0) Rect(2 3) Empty]
print(shapes |> map(area))
print(Rect(2 3).width type_of(Empty) Circle map([1 2] Circle))
help(Circle)
```

```text
warning[W009]: this shows a function, not a value
  --> sample.ry:13:38
   |
13 | print(Rect(2 3).width type_of(Empty) Circle map([1 2] Circle))
   |                                      ^^^^^^ a constructor, shown as `<constructor ...>`
   |
   = help: to show what it gives, call it: `Circle(...)`

[3.141592653589793 6 0]
2 Shape <constructor Circle> [Circle(1) Circle(2)]
Circle(radius)
  A constructor of the type `Shape`.
  A shape to draw.
```

(The checker warns that `Circle` alone is shown as a function: here, it is on
purpose.)

### 4.8 Tests

```text
test "name" = expression

test "name"
  statements
end
```

The name is a plain text. Tests are only allowed at the top level. They are
ignored when the program is run normally, and run by `rythme test file.ry`:

1. the file and the files it uses are loaded and checked;
2. the definitions `name = ...` run, but **top-level expressions are skipped**
   (in every file), so that a test run does not print or ask for input. A
   loop, an `if` or a `match` that gives a new value to a name of the top
   level does run, without showing what it prints: the tests see the names
   as the program makes them. (One that comes to use `input`, `sleep`,
   `exit`, files, another program, the web, a window or the keys, itself or in a
   function it calls, stops there: the names keep the values they had before it.)
3. the tests run in order: those of the used files first, then those of the
   file.

A test **passes** if it ends without error and its value is not `false`,
`Err(...)` or `None`. `?` may be used in a test body: a `?` that meets `None`
or `Err(...)` ends the test with that value, which makes it fail. The exit
code is 0 when all tests pass (or when there are none) and 1 otherwise.

```rythme
fn double(x) = x * 2

test "double of 2 is 4" = assert_eq(double(2) 4)

test "several checks"
  assert_eq(double(0) 0)
  assert(double(-1) < 0 "should stay negative")
end

test "a parsed number"
  n = parse_int("21")?            # `?` is allowed in a test
  assert_eq(double(n) 42)
end

test "a wrong expectation" = assert_eq(double(3) 7)

print("not shown by rythme test")
```

`rythme test 46-tests.ry`:

```text
Running 4 test(s)
  ✓ double of 2 is 4
  ✓ several checks
  ✓ a parsed number
  ✗ a wrong expectation
error[E015]: assertion failed: the values are different
  --> 46-tests.ry:15:30
   |
15 | test "a wrong expectation" = assert_eq(double(3) 7)
   |                              ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: got:      6
       expected: 7
   = more about this error: `rythme explain E015`

4 test(s): 3 passed, 1 failed (2 ms)
```

Exit code: 1. The time at the end of the summary is the time of the whole
run; a test that takes half a second or more shows its own time too.

**Several files, a filter.** `rythme test` takes files and folders: for a
folder (`rythme test .`), it runs the tests of every `.ry` file inside it and
in its subfolders that has tests, in alphabetical order (hidden folders,
`target` and `node_modules` are skipped). Each file runs on its own, after a
line that names it; the tests of a file that another one uses run once. A
file with errors is reported, and counted in the summary. At the end, when
several files ran or at least two tests failed, the failed tests are listed
with their place. The options may come anywhere after `test`:

| Option | What it does |
|--------|--------------|
| `--filter TEXT` (`-f`) | runs only the tests whose name contains `TEXT`, ignoring case; may be given several times. When no test is selected, the exit code is 1 |
| `--seed N` | the seed of property tests (below); `--seed random` picks one and prints it |
| `--watch` (`-w`) | runs the tests, then again each time a file changes: a file tested, a file it uses, or a `.ry` file of a folder given. The files are looked at twice a second; Ctrl+C stops |
| `-- ARGS...` | the words after `--` are given to `args()` |

**Property tests.** `check_all(property generator)` calls the function
`property` with 100 values made by `generator` (`check_all(property,
generator, cases)` with another number, from 1 to 100 000). The property
holds for a value when it gives `true`, `()`, `Some(...)` or `Ok(...)`; it
fails when it gives `false`, `None` or `Err(...)`, or stops with an error
(another value is E005). The first values are small, the next ones use more
and more of the range, and the edges (0, the minimum and the maximum) come
often. When a value makes the property fail, `check_all` **simplifies** it
(shrinking): a number goes toward 0 (or the end of its range closest to 0),
a text or a list gets shorter, then its elements simpler, as long as the
property still fails. It then stops with E015 (or with the error of the
property, its message starting with the value), showing the simplest value
found, the value it came from and the **seed**. A property that recurses too
deep stops at once with E014, without simplifying. The values depend only on
the seed and on the place of the call in its file, so every run, on every
machine, tries the same values; `rythme test --seed N` tries others. The
property may also be given last, which reads better when it is long (see
[3.14](#314-functions-given-to-calls)): `check_all(ints(0 9) fn(x) = x * 0 == 0)`.

The generators are records, made by `ints(min max)` (whole numbers, from
-1000 to 1000 without arguments), `floats(min max)` (decimal numbers),
`texts(max_length)` (20 at most without argument: letters, digits, spaces,
punctuation, accents), `bools()`, `lists_of(generator max_length)` (10 at
most without length), `one_of(list)` (one of the values; a failing value is
replaced by one written before it) and `records_of({field: generator,
...})`, to give several values. `sample(generator n)` gives `n` values (10
without `n`) to see what a generator makes.

When `assert_eq` fails on lists or records, the message also says where the
values first differ (`[2].name`), what is missing or in excess; on two short
texts, a mark shows the first character that differs.

```rythme
fn my_max(list) = fold(list 0 fn(best x) = if x > best then x else best)

test "reversing twice gives the list back" = check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

test "the largest is in the list" = check_all(fn(l) = is_empty(l) or contains(l my_max(l)) lists_of(ints()))

test "a record" = assert_eq({name: "Ada" langs: ["en" "fr"]} {name: "Ada" langs: ["en" "de"]})
```

`rythme test 47-properties.ry`:

```text
Running 3 test(s)
  ✓ reversing twice gives the list back
  ✗ the largest is in the list
error[E015]: the property is false for [-1]
 --> 47-properties.ry:5:37
  |
5 | test "the largest is in the list" = check_all(fn(l) = is_empty(l) or contains(l my_max(l)) lists_of(ints()))
  |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ false for [-1]
  |
  = note: found on try 2 of 100, then simplified from [-6] in 3 step(s)
  = note: seed 42: every run tries the same values; `rythme test --seed N` tries others
  = help: the function must hold for every value of the generator: fix the function, or give the generator a smaller range, like `ints(1 100)`
  = more about this error: `rythme explain E015`

  ✗ a record
error[E015]: assertion failed: the values are different
 --> 47-properties.ry:7:19
  |
7 | test "a record" = assert_eq({name: "Ada" langs: ["en" "fr"]} {name: "Ada" langs: ["en" "de"]})
  |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: got:      {name: "Ada" langs: ["en" "fr"]}
      expected: {name: "Ada" langs: ["en" "de"]}
  = note: first difference at langs[1]: got "fr", expected "de"
  = more about this error: `rythme explain E015`

Failed tests:
  ✗ the largest is in the list (47-properties.ry:5:1)
  ✗ a record (47-properties.ry:7:1)
3 test(s): 1 passed, 2 failed (7 ms)
```

### 4.9 Modules: `use`

```text
use geometry               # the file geometry.ry, used through its name
use shapes/circle          # the file shapes/circle.ry, used as `circle`
use geometry as geo        # the same file, under another name
use "geometry.ry"          # older form: its names are used directly
```

- **The recommended form is `use name`**, without quotes and without `.ry`:
  its definitions are then reached through the name, so that every name
  says where it comes from. `rythme fmt` writes `use "geometry.ry" as geo`
  as `use geometry as geo`.
- `use` is only allowed at the top level. The path is relative to the
  **folder of the file that contains the `use`** (for `rythme -e` and the
  REPL: the current folder). Its parts are names separated by `/` on every
  system, and `..` goes up one folder: `use ../lib/tools`. A file whose
  name is not a Rythme name (`My Tools.ry`) is written as a text, with a
  name: `use "My Tools.ry" as tools`.
- The name is the name of the file (`circle` for `shapes/circle`), or the
  one written after `as`. Then `geometry.square_area(4)` calls a function,
  `geometry.origin` reads a value, `geometry.Square(5)` builds a value of a
  type of the file, `geometry.Square(s)` matches it in a `match`, and
  `x |> geometry.square_area` works as usual. The checker knows them all:
  a name that the file does not have is E003 (with the closest one), and
  the number of arguments is checked (E004).
- A file gives its top-level definitions (values, functions, constructors),
  and those of the files it uses with quotes. **A name starting with `_`
  is private to its file** (`fn _checked(x)`): other files cannot use it
  (E003). The name of the file is not a value (`geometry` alone is E003),
  and it cannot name anything else in the file (E011); two files cannot
  get the same name (E011).
- Each file has its own names: `geometry.area` and `circle.area` are two
  different functions, and a file may define `area` itself. A name used
  without its file, but defined by another file of the folder, gets a help
  that names that file and the `use` to add (the language server adds it).
- `use "path.ry"`, with quotes and without `as`, is the older form: the
  definitions of the file (except the private ones) become visible
  directly, with those of the files it uses that way; a name defined again,
  or defined by two such files, is E011, and the message names both files.
  `.ry` is added when the path has no extension.
- Each file is loaded, checked and run **once** per program, before the file
  that uses it, wherever the `use` is written in that file. Its top-level
  expressions run (a `print` in a used file prints once).
- A missing file is E017, with a suggestion when a close name exists (or the
  list of the Rythme files of the folder), and so is a folder; files that
  use each other in a circle are E017, and the message names both. Messages
  show the path of a used file as it is reached from the current folder.

```rythme
# geometry.ry
print("geometry.ry runs once")
fn rectangle_area(w h) = w * h
fn square_area(side) = rectangle_area(side _checked(side))
fn _checked(x) = if x >= 0 then x else fail("negative side")
origin = {x: 0 y: 0}
type Shape = Rectangle(w h) | Square(side)
```

```rythme
# shapes/circle.ry
fn area(r) = pi * r ** 2
```

```rythme
# main.ry
use geometry
use shapes/circle
print(geometry.rectangle_area(2 3) geometry.square_area(4) geometry.origin)
print(round(circle.area(1) 2))
fn area(shape) = match shape
  geometry.Rectangle(w h) -> w * h
  geometry.Square(s) -> s * s
end
print(area(geometry.Square(5)))
```

`rythme main.ry`:

```text
geometry.ry runs once
6 16 {x: 0 y: 0}
3.14
25
```

A file next to `geometry.ry` that forgets the `use`, `rythme forgot.ry`:

```text
error[E003]: unknown name `rectangle_area`
 --> forgot.ry:1:7
  |
1 | print(rectangle_area(2, 3))
  |       ^^^^^^^^^^^^^^ not defined here
  |
  = help: `rectangle_area` is defined in `geometry.ry`: add `use geometry` at the top of the file, then write `geometry.rectangle_area`
  = more about this error: `rythme explain E003`
```

A private name, `rythme private.ry`:

```text
error[E003]: `_checked` is private to the file `geometry.ry`
 --> private.ry:2:7
  |
2 | print(geometry._checked(2))
  |       ^^^^^^^^^^^^^^^^^ private
  |
  = note: a name starting with `_` can only be used in its own file
  = help: to use it from other files, rename it without `_` in `geometry.ry`
  = more about this error: `rythme explain E003`
```

With `ping.ry` containing `use pong` and `pong.ry` containing `use ping`,
`rythme ping.ry` gives:

```text
error[E017]: `pong.ry` and `ping.ry` use each other
 --> pong.ry:1:1
  |
1 | use ping
  | ^^^^^^^^
  |
  = help: files cannot use each other: move what both need into a third file, used by both
  = more about this error: `rythme explain E017`
```

### 4.10 Written types

```text
fn name(parameter: Type, ...) -> Type = ...
name: Type = value
type Name = Variant(field: Type, ...) | ...
type Name(a, b) = Variant(field: a, ...) | ...
fn(parameter: Type, ...) = ...
```

Rythme finds the types by itself (see [5.5](#55-the-check-before-running)),
and never needs them written. They may still be written where they help to
read the code: `rythme check` (and every run, which checks first) then
verifies them. Running a program never looks at them, so removing one
changes nothing.

- **Where**: after a parameter of a function or of an anonymous function
  (`xs |> map(fn(x: Int) = x * 2)`); after a name given a value (`total: Float = 0.0`) or
  a bracketed pattern (`[a b]: List(Int) = xs`), which then gets its value
  right away; after a field of a variant (`Circle(radius: Float)`); and after
  the parameters of a function for its result (`fn area(r: Float) -> Float =
  ...`, before an `if` guard). A type is never written in a `match` case.
- **The types**: `Int`, `Float`, `Text`, `Bool`, `Unit`, `Symbol`;
  `List(Int)` (or `[Int]`), `Set(Text)`, `Dict(Text Int)`, `Option(Int)`,
  `Result(Int Text)`; `{name: Text, age: Int}`, a record with at least
  these fields; `fn(Int Int) -> Bool`, a function; the types defined with
  `type` (`Shape`, and `geometry.Shape` for a type of `use geometry`), with
  the types they take when they have parameters (`Tree(Int)`, below); and
  **type variables**, one lowercase letter (`a`, `t`), for any type, the
  same one everywhere in a definition. `List`, `Set`, `Dict`, `Option`,
  `Result`, `Record` and `Function` alone hold anything, and so does a type
  with parameters written alone (`Tree`).
- **What the checker does**: a value that surely has another type is E027,
  where it is given: the value of a name, an argument (the message names
  the parameter and shows its type), the result of a function or what its
  `?` may give back, a value given to an anonymous function whose parameter
  has a type.
  A whole number is not a `Float` (write `2.0`). A type that does not exist,
  or that takes a wrong number of types (`List(Int Text)`), is E027 too,
  with the Rythme name of `int`, `String`, `Array`... As everywhere in the
  checker, a value whose type is not known for sure is never reported.
- **What it gives**: inside its function, a parameter has its written type,
  so that a mistake there is found even before any call; a call gives the
  written type of the result, with the type variables found in the
  arguments (`first_of([1 2])` is an Int); the fields of a constructor have
  their written types in patterns. This works across files given to `use`.
- A `:` touching the type after the first parameter (`fn f(x:Int)`,
  `fn(x:Int) = ...`) starts a type, as after a `,`; elsewhere `name:word` stays
  a [symbol](#214-symbol) (`puts:ok`), so a name and its type are written
  `total: Float`.
- `rythme fmt` writes them `w: Int`, `-> Int`, `{name: Text}`; the hover of
  the language server, signature help and `rythme doc` show them, and the
  inlay hints do not repeat them. `rythme help types` sums them up.

```rythme
## A shape, with the types of its fields.
type Shape = Circle(radius: Float) | Rect(width: Float height: Float)

fn area(shape: Shape) -> Float = match shape
  Circle(r) -> pi * r * r
  Rect(w h) -> w * h
end

fn first_of(xs: List(a)) -> a = xs[0]

shapes: List(Shape) = [Circle(1.0) Rect(2.0 3.0)]
total: Float = shapes |> map(area) |> sum
print(round(total 2) first_of(["a" "b"]))
print([1 2 3] |> map(fn(n: Int) = n * 10))
```

```text
9.14 a
[10 20 30]
```

Three mistakes, found before running:

```rythme
fn rect_area(w: Int h: Int) -> Int = w * h
fn label(n: Int) -> Text = n
ratio: Float = 2
print(rect_area(2 "3") label(1) ratio)
```

`rythme check`:

```text
error[E027]: `label` is written to give `Text`, but gives a value of type Int
 --> sample.ry:2:28
  |
2 | fn label(n: Int) -> Text = n
  |                            ^ not `Text`
  |
2 | fn label(n: Int) -> Text = n
  |                     ---- the type written for the result of `label`
  |
  = help: change the value, or the type written for it; types written in the code are checked before running, and are never needed (see `rythme help types`)
  = more about this error: `rythme explain E027`

error[E027]: `ratio` is written `Float`, but its value is Int 2
 --> sample.ry:3:16
  |
3 | ratio: Float = 2
  |                ^ not `Float`
  |
3 | ratio: Float = 2
  |        ----- the type written for `ratio`
  |
  = help: a whole number is an Int, not a Float: write it with a decimal point (`2.0`), or convert it with `float(...)`
  = more about this error: `rythme explain E027`

error[E027]: `rect_area` expects `Int` for `h`, but receives Text "3"
 --> sample.ry:4:19
  |
4 | print(rect_area(2 "3") label(1) ratio)
  |                   ^^^ not `Int`
  |
1 | fn rect_area(w: Int h: Int) -> Int = w * h
  |                        --- the type written for `h`
  |
  = help: change the value, or the type written for it; types written in the code are checked before running, and are never needed (see `rythme help types`)
  = more about this error: `rythme explain E027`

✗ sample.ry: 3 error(s)
```

A type variable stands for one type in a call, and types start with an
uppercase letter:

```rythme
fn pair(a: t b: t) -> List(t) = [a b]
fn first_of(xs: List(a)) -> a = xs[0]
fn half(n: int) = n / 2
print(pair(1 "one") first_of([1 2]) - "!" half(4))
```

`rythme check`:

```text
error[E027]: unknown type `int`
 --> sample.ry:3:12
  |
3 | fn half(n: int) = n / 2
  |            ^^^
  |
  = note: the names of types start with an uppercase letter; a type variable, which stands for any type, is one lowercase letter, like `a`
  = help: in Rythme, write `Int`
  = more about this error: `rythme explain E027`

error[E027]: `t` cannot be both Int and Text in this call to `pair`
 --> sample.ry:4:14
  |
4 | print(pair(1 "one") first_of([1 2]) - "!" half(4))
  |              ^^^^^ `t` is Text here
  |
4 | print(pair(1 "one") first_of([1 2]) - "!" half(4))
  |            - `t` is Int here
  |
  = note: a type variable like `t` stands for the same type everywhere in the types written for `pair`
  = more about this error: `rythme explain E027`

error[E005]: cannot use `-` with Int and Text
 --> sample.ry:4:37
  |
4 | print(pair(1 "one") first_of([1 2]) - "!" half(4))
  |                                     ^ Int - Text "!"
  |
  = help: convert the text to a number first, with `int(t)` or `float(t)`
  = more about this error: `rythme explain E005`

✗ sample.ry: 3 error(s)
```

**Types with parameters.** A type defined with `type` may take types, as
`List` does: its **parameters**, type variables written between parentheses
after its name, stand in the types of its fields. A written type then gives
it its types: `Tree(Int)` is a `Tree` whose values are Ints, `Pair(Text,
Int)` a pair of a Text and an Int.

- A parameter is one lowercase letter, written once (E027 otherwise); in a
  type with parameters, a type variable written in a field is one of them
  (E027: `type Box(a) = Box(value: b)`). In a type without parameters, a
  type variable in a field still means any type.
- A type with parameters takes all its types or none (`Tree` alone holds
  anything); another number (`Tree(Int Text)`, or `Shape(Int)` for a type
  without parameters) is E027.
- The checker uses them as it uses those of `List`: a value of another type
  (`Node(Leaf "two" Leaf)` given for a `Tree(Int)`) is E027, and the
  message shows its type, `Tree(Text)`; a constructor keeps a type variable
  to one type (`Node(Leaf 1 Node(Leaf "x" Leaf))` is E027); a call gives
  the types found in its arguments (`first_of(Pair(1 "x"))` is an Int); in a
  case `Node(l v r)` of a `Tree(Int)`, `v` is an Int. This works across
  files given to `use` too (`geometry.Tree(Int)`).
- The fields keep their names: `Node(left: Tree(a), value: a, right:
  Tree(a))`. A lowercase word alone in a variant is the name of a field, in
  every program, and the values are read by these names (`node.value`).
- **Why one letter.** In a function, a type variable is not declared
  (`fn first_of(xs: List(a)) -> a`), so a lowercase word written as a type is
  read as what it most often is, a type named as in another language (`int`,
  `string`, `list`), and `rythme check` gives its Rythme name. A longer name
  for a type variable could not be told apart from such a mistake.
- Running never looks at the parameters: `type Tree(a)` runs exactly like
  `type Tree`. In the REPL, a type of an earlier line takes any types (only
  the interpreter knows it there); `help(Node)` shows the types of the fields
  and the parameters of the type.

```rythme
## A binary tree: its values have the type `a`.
type Tree(a) = Leaf | Node(left: Tree(a) value: a right: Tree(a))

fn insert(t: Tree(Int) x: Int) -> Tree(Int) = match t
  Leaf -> Node(Leaf x Leaf)
  Node(l v r) if x < v -> Node(insert(l x) v r)
  Node(l v r) -> Node(l v insert(r x))
end

fn to_list(t: Tree(a)) -> List(a) = match t
  Leaf -> []
  Node(l v r) -> to_list(l) + [v] + to_list(r)
end

tree = [5 2 8 1] |> fold(Leaf fn(t x) = insert(t x))
print(to_list(tree) tree.value)
help(Node)
```

```text
[1 2 5 8] 5
Node(left: Tree(a) value: a right: Tree(a))
  A constructor of the type `Tree(a)`.
  A binary tree: its values have the type `a`.
```

The mistakes, found before running:

```rythme
type Tree(a) = Leaf | Node(left: Tree(a) value: a right: Tree(a))
type Pair(a b) = Pair(first: a second: b)

fn total(t: Tree(Int)) -> Int = match t
  Leaf -> 0
  Node(l v r) -> total(l) + v + total(r)
end

fn first_of(p: Pair(a b)) -> a = p.first
fn size(t: Tree(Int Text)) -> Int = 0

print(total(Node(Leaf "two" Leaf)))
print(first_of(Pair(1 "one")) - "!")
```

`rythme check`:

```text
error[E027]: `Tree` takes one type: `Tree(Int)`
  --> sample.ry:10:12
   |
10 | fn size(t: Tree(Int Text)) -> Int = 0
   |            ^^^^^^^^^^^^^^
   |
   = more about this error: `rythme explain E027`

error[E027]: `total` expects `Tree(Int)` for `t`, but receives a value of type Tree(Text)
  --> sample.ry:12:13
   |
12 | print(total(Node(Leaf "two" Leaf)))
   |             ^^^^^^^^^^^^^^^^^^^^^ not `Tree(Int)`
   |
 4 | fn total(t: Tree(Int)) -> Int = match t
   |             --------- the type written for `t`
   |
   = help: change the value, or the type written for it; types written in the code are checked before running, and are never needed (see `rythme help types`)
   = more about this error: `rythme explain E027`

error[E005]: cannot use `-` with Int and Text
  --> sample.ry:13:31
   |
13 | print(first_of(Pair(1 "one")) - "!")
   |                               ^ Int - Text "!"
   |
   = help: convert the text to a number first, with `int(t)` or `float(t)`
   = more about this error: `rythme explain E005`

✗ sample.ry: 3 error(s)
```

### 4.11 Tasks: `async fn` and `await`

A function defined with `async fn`, at the top level of a file, starts when
it is called and gives at once a value of type `Task`; `await` waits until
the task is done and gives its result. Several tasks run at the same time,
on the other cores of the computer: start them all, then await them.
`await_all(tasks)` waits for a list of tasks and gives their results in the
order of the list.

```rythme
fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

async fn slow_fib(n) = fib(n)

tasks = [20 21 22] |> map(slow_fib)
print(await_all(tasks))
print(await slow_fib(10) + 1)
```

```text
[6765 10946 17711]
56
```

- `await task` and `await(task)` are the same call. A task can be awaited
  again: it gives the same result.
- A task cannot change anything outside of it, and values never change: tasks
  need no locks and give the same results as if they ran one after the other.
  A task sees the names of the top level as they are when it is called.
- Each task runs in an interpreter of its own, with the program loaded
  again: its arguments and its result are copied, so they cannot be
  functions (the built-in ones can). The functions and the types of the
  program are there, and the values of the top level that the task reads are
  copied with its arguments; no line of the program runs a second time.
- An error in a task stops the program at the `await` that waits for it,
  with the message of the task.
- Where tasks cannot run elsewhere (the REPL, the playground in a browser,
  an argument that is a function, or a value of the top level that holds one
  and that a worker cannot make again surely the same), the task runs at once,
  when it is called,
  and `await` gives its result: the program prints the same thing.
- `rythme check` knows that the call of an `async fn` gives a `Task`:
  `slow_fib(10) + 1` is an error (E005) whose help says to write `await`.
- A program that ends stops the tasks still running, and the error of a task
  that nobody awaits is lost: `rythme check` warns about such a call, alone on
  its line at the top level (W008). To leave a task alone on purpose, write
  `_ = slow_fib(10)`.
- `async fn` is only allowed at the top level of a file (E001): a task runs
  apart from the values around it.

#### A time limit, the first answer, cancelling

`await_for(task seconds)` waits for a task, but no longer than this time:
`Ok(result)`, or `Err(message)` when it is not finished; it is then cancelled.
`await_first(tasks)` gives the result of the first finished task of a list, and
cancels the others. `cancel(task)` cancels a task whose result is of no use any
more.

```rythme
async fn answer(server seconds) = do
  sleep(seconds)
  "answer from {server}"
end

print(answer("Lyon" 0) |> await_for(5))
print(answer("Oslo" 60) |> await_for(0.1))
print(await_first([answer("Lyon" 60) answer("Oslo" 0.1)]))
```

```text
Ok("answer from Lyon")
Err("the task was not finished after 0.1 seconds")
answer from Oslo
```

- A cancelled task stops at its next function call or turn of a loop, with the
  tasks it started. What it waits for is stopped at once: `sleep`, a request, a
  program started by `run`. A function of the language that computes for a long
  time finishes its computation first.
- A cancelled task has no result: `await` is an error (E023), `await_for` gives
  an `Err`. Cancelling a finished task changes nothing.
- An error in a task stops the program, with `await_for` and `await_first` as
  with `await`. A task that may fail gives a `Result` (with `?`):
  `await_for(load(url) 2)` then gives `Ok(Ok(page))`, `Ok(Err(reason))` or
  `Err(too late)`, and `await_for(load(url) 2)??` the page alone.
- A task that waits leaves its place: a hundred requests go 64 at a time,
  whatever the number of cores. Computations share the cores, 8 at most.
- A task started by a task runs in place, when it is called, unless the code of
  the one that starts it uses `await_for`, `await_first`, `cancel` or
  a channel. A task only ends after those it started.
- Where a task runs at once (the REPL, the playground, an argument that is a
  function), no time limit can stop it: when `await_for` or `cancel` gets it, it
  is already finished.

#### Channels: values between two tasks

A task gives one result, at its end. A **channel** lets it give values while it
runs, to another task or to the program. `channel()` makes one, `send` puts a
value in it, `for x in channel` takes the values one after the other, and
`close` says that no more will come: the loop then ends.

```rythme
async fn squares(out n) = do
  for i in 1..n do send(out i * i)
  close(out)
end

numbers = channel()
squares(numbers 4)
for n in numbers do print(n)
```

```text
1
4
9
16
```

- `receive(channel)` takes one value: `Some(value)`, or `None` when the channel
  is closed and empty. It waits when there is none yet.
- Each value goes to one task only: several tasks that receive from the same
  channel share the work.
- `channel(10)` holds at most 10 values: `send` then waits for some room, and a
  fast task cannot fill the memory. Without a number, `send` never waits.
- A value sent is a copy, like the arguments of a task. A function, or a task
  that still runs, cannot be sent (E023); a channel can.
- Sending in a closed channel is an error (E023); closing it again changes
  nothing.
- When nothing can send any more, because the other tasks are finished or
  wait too, a wait would last forever: the program stops with an error (E023)
  that says so, and shows the error of the task that failed, if there is one.
  Most often, a `close` is missing.
- Where a task runs at once (the REPL, the playground, an argument that is a
  function), the one that sends must be called before the one that receives,
  and the channel must have no limit.

The types are written `Task(Int)` and `Channel(Int)`, or `Task` and `Channel`.

### 4.12 Promises: `requires`, `ensures`, `invariant`, `where`

What a function needs, and what it gives, can be written in the code. The
program checks these promises while it runs, and stops at the first one that
is false (E029). Nothing here is required: a program without promises works
the same, and costs nothing more.

```rythme
fn half(n: Int) -> Int
  requires n % 2 == 0         # what the call must give
  ensures result * 2 == n     # what the function gives
  n // 2
end
print(half(4))
print(half(3))
```

```text
2
error[E029]: `half` requires `n % 2 == 0`
 --> half.ry:7:7
  |
7 | print(half(3))
  |       ^^^^^^^ called here, with n = 3
  |
2 |   requires n % 2 == 0         # what the call must give
  |            ---------- this promise is broken
  |
  = help: change what this call gives, or the promise
  = more about this error: `rythme explain E029`
```

- `requires` and `ensures` are written at the top of the body of a function,
  before its other lines, one promise per line, as many as needed. A function
  written with `=` has none: it takes the form with `end`.
- `requires` speaks of the parameters. When it is false, the message shows the
  **call**: that is where the mistake is.
- `ensures` speaks of `result`, what the function gives, and of the
  parameters, as the call gave them, even when the function gave their names
  other values. When it is false, the mistake is in the function.
- A function with several definitions has no promises (E001).
- In an `async fn`, `requires` is checked by the call, before the task starts:
  the program stops there. `ensures` is checked at the end of the task: the
  `await` says that it is false.

**In a loop**, `invariant` says what stays true. It goes at the top of a
`for` or a `while` on several lines, and is checked at the start of each turn,
and when the loop ends by itself (not after a `break` or a `return`). It cannot
speak of the names of the `for`, which have no value at the end.

```rythme
fn sum_of_squares(xs)
  sum = 0
  for x in xs do
    invariant sum >= 0
    sum += x * x
  end
  sum
end
print(sum_of_squares([3 -4]))
```

```text
25
```

**On a type** with only one constructor, `where` says what is true of all its
values. It speaks of the fields, and is checked each time a value is made, so
it stays true: a value never changes.

```rythme
type Age = Age(value: Int) where value >= 0
ada = Age(36)
print(ada.value)
print(Age(-1))
```

```text
36
error[E029]: `Age` requires `value >= 0`
 --> age.ry:4:7
  |
4 | print(Age(-1))
  |       ^^^^^^^ made here, with value = -1
  |
1 | type Age = Age(value: Int) where value >= 0
  |                                  ---------- the condition of the type
  |
  = help: check the value before making it: `if value >= 0 then Age(...) else ...`
  = more about this error: `rythme explain E029`
```

When the value comes from a person or from a file, look at it before, and
answer with `Ok` or `Err` ([5.1](#51-errors-are-values)): a wrong age is not a
mistake of the program.

**The condition** gives `true` or `false`, and only computes: it cannot print,
read a file, or give a name a value. It calls the functions of the language
that only compute (`len`, `all`, `contains`...), not those of the program. When
the condition itself stops on an error (`requires 10 // n > 1` with `n == 0`),
the program stops with that error.

**What it costs.** Promises are checked each time, and never switched off. A
function with `ensures` still has something to do after its last call, so this
call is no longer a tail call ([4.6](#46-recursion-and-tail-calls)): a
recursion of millions of calls then needs a loop.

**The words** `requires`, `ensures`, `invariant`, `where` and `result` are not
keywords: a program that has these names runs as before. A line is a promise
only at one of the places above, and when the file does not give another
meaning to the word: with `fn requires(x) = x` in the file,
`requires (n > 0)` is a call.

`help(half)`, `rythme doc` and the editors show the promises with the function.
`rythme verify` says which ones are true every time
([7.13](#713-what-is-proved-rythme-verify)).

---

## 5. Errors

### 5.1 Errors are values

Rythme has no `null` and no exceptions. A value that may be missing is an
`Option` (`Some(value)` or `None`); an operation that may fail returns a
`Result` (`Ok(value)` or `Err(error)`). The library follows this rule:
`first`, `last`, `get`, `find`, `index_of` and `env` return Options;
`parse_int`, `parse_float`, `parse_json`, `options`, `input_lines`, every
function of files and folders (`read_file`, `write_file`, `copy_file`,
`find_files`...), of the web (`http_get`...) and of other programs (`run`,
`ask`) return Results.

They are handled with `match`, with `?`, or with the functions `unwrap_or`,
`unwrap`, `is_some`, `is_none`, `is_ok`, `is_err`, `map` (which applies a
function to the value inside `Some` or `Ok`), `and_then`, `ok_or` and
`map_err` (see [6](#6-standard-library)).

### 5.2 The `?` operator

`expression?` looks at the value of the expression:

- `Some(x)` or `Ok(x)`: the result is `x`;
- `None` or `Err(e)`: the current function (named or anonymous) **returns this
  value immediately**; in a test, the test ends with it;
- any other value: error E016.

`?` is a postfix operator of the highest precedence: `parse_int(t)? + 1`
adds 1 to the number. It can only be used inside a function or a test (E016,
found before running). In a guard, it makes the whole call return.

```rythme
fn add_texts(a b)
  x = parse_int(a)?          # on Err(...), add_texts returns it at once
  y = parse_int(b)?
  Ok(x + y)
end
print(add_texts("1" "2") add_texts("1" "two"))

fn first_even_doubled(list)
  x = find(list is_even)?   # on None, the function returns None
  Some(x * 2)
end
print(first_even_doubled([1 4 5]) first_even_doubled([1 3]))
```

```text
Ok(3) Err("\"two\" is not a whole number")
Some(8) None
```

### 5.3 Stopping the program

- `fail(message)` stops the program with error E021 and the message.
- `assert(condition message)` and `assert_eq(actual expected)` stop with
  E015 when the check fails; they are mostly used in tests.
- `unwrap(x)` stops with E013 on `None` or `Err(...)`.
- `exit(code)` stops immediately with this exit code (0 to 255, E023
  otherwise; 0 when omitted). The codes Rythme itself exits with are in
  [7.1](#71-the-command-line).

### 5.4 Errors while running

When an error happens while the program runs, Rythme stops the program,
writes a message on the **error output** and exits with code **1**. What the
program printed before stays printed. A message has:

1. a header: `error[CODE]: what happened`;
2. the place: `--> file:line:column`, then the line of code with the exact
   spot marked, and sometimes other related places;
3. notes and help lines (`= note:`, `= help:`), often with a suggestion;
4. for errors inside functions, a **call trace**, the most recent call first:
   repeated calls are grouped (`×40`), and tail calls do not appear, since they
   replace the function that made them;
5. the command to learn more: `rythme explain CODE`.

```rythme
fn average(list) = sum(list) / len(list)
fn report(lists) = map(lists average)
print("start")
print(report([[1 2] []]))
print("never shown")
```

```text
start
error[E008]: division by zero
 --> 51-runtime.ry:1:30
  |
1 | fn average(list) = sum(list) / len(list)
  |                              ^
  |
  = help: check the divisor first: `if b == 0 then ... else a / b`,
      or return a Result: `if b == 0 then Err("division by zero") else Ok(a / b)`
  = call trace (most recent first):
      in `average` called at 51-runtime.ry:2:20
  = more about this error: `rythme explain E008`
```

Exit code: 1.

### 5.5 The check before running

Every program is **read and checked completely before it runs**: by
`rythme file.ry`, `rythme run`, `rythme test`, `rythme -e`, and for each
input of the REPL. `rythme check file.ry` does only this step, and runs
nothing; given several files (`rythme check a.ry b.ry`), it checks each one,
even after a file with errors, and exits with code 1 if any of them has an
error. A problem of a file that others use is shown once, and counted for
that file.

- A syntax error stops the reading at the first one.
- Then the checker reports **all** the problems it finds at once, errors
  first. If there is at least one error, nothing runs (exit code 1).
  Warnings are shown, and the program runs anyway.

The checker finds:

- unknown names and constructors, with the closest existing name or the
  Rythme name of a function from another language (E003);
- top-level values used before their definition (E003);
- wrong numbers of arguments to functions and constructors known by name,
  and constructor patterns with the wrong number of fields (E004);
- calls of things that are not functions: `None()`, `2(x + 1)` (E009);
- functions, types, constructors and fields defined twice, names bound
  twice in one pattern, and a function that changes a name defined outside
  of it (E011);
- `?` or `return` outside a function, `break` or `continue` outside a loop
  (E016);
- the ways of writing removed in Rythme 3.0 (E028);
- lines whose value is lost (E024), `_` used as a value and alternatives that
  bind names (E001);
- unused local names (W001), forgotten cases (W002), built-in functions
  hidden by a top-level definition (W003), cases that can never be reached
  and empty ranges (W004), unknown functions after a dot (W005), ranges
  that overlap (W010), commands written for a shell (W014).

The checker also knows the kinds of values when they are certain: the values
written in the code, and what operators, built-in functions and the
functions of the program surely give. It reports, before running, the
operations that would fail every time they run, with the code, the message
and the help of the error the program would stop with: a wrong kind of value
for an operator, a condition, a range, an index or a built-in function
(E005), a field that a record or a constructor does not have (E010), a
pattern that never matches the value (E006), `?` on a value that is neither
an Option nor a Result (E016), a value called as a function (E009), an
`assert_eq` that can never pass (E015), a function given to a built-in
function with the wrong number of parameters (E004). It also warns about
comparisons that are always false or always true (W006), tests that can never
fail (W007), results of functions without effect that are lost, like
`push(list x)` alone on its line, errors that are lost, like
`write_file(path text)` alone on its line (W008), and functions shown
instead of their value, like `print(f)` (W009). When it is not sure, it says nothing:
the rest (values whose kind varies, indexes out of range, division by
zero...) is found while running.

```rythme
fn area(width height) = width * heigth
fn main()
  total = area(2)
  print(totl)
end
fn x() = 1
x = 2
```

`rythme check 52-check.ry`:

```text
error[E003]: unknown name `heigth`
 --> 52-check.ry:1:33
  |
1 | fn area(width height) = width * heigth
  |                                 ^^^^^^ not defined
  |
  = help: did you mean `height`?
  = more about this error: `rythme explain E003`

error[E004]: `area` takes 2 arguments, but 1 was given
 --> 52-check.ry:3:11
  |
3 |   total = area(2)
  |           ^^^^^^^ 1 argument(s) here
  |
1 | fn area(width height) = width * heigth
  |    ---- defined here
  |
  = help: usage: `area(width height)`
  = more about this error: `rythme explain E004`

error[E003]: unknown name `totl`
 --> 52-check.ry:4:9
  |
4 |   print(totl)
  |         ^^^^ not defined
  |
  = help: did you mean `total`?
  = more about this error: `rythme explain E003`

error[E011]: `x` is already defined
 --> 52-check.ry:7:1
  |
7 | x = 2
  | ^ defined again here
  |
6 | fn x() = 1
  |    - first defined here
  |
  = help: choose another name for one of them
  = more about this error: `rythme explain E011`

warning[W001]: `total` is never used
 --> 52-check.ry:3:3
  |
3 |   total = area(2)
  |   ^^^^^
  |
  = help: remove it, or name it `_total` if this is on purpose

✗ 52-check.ry: 4 error(s)
```

Exit code: 1. And the five warnings:

```rythme
type Light = Red | Orange | Green
fn next(Red) = Green
fn next(Green) = Orange
fn label(n) = match n
  _ -> "any"
  0 -> "zero"
end
fn twice(x)
  unused = x * 2
  x + x
end
len = 3
print([1 2].strlen())
```

`rythme check 53-warnings.ry`:

```text
warning[W002]: `next` does not handle every possible argument
 --> 53-warnings.ry:2:4
  |
2 | fn next(Red) = Green
  |    ^^^^
  |
  = note: not handled: `Orange`
  = help: add a definition for it, like `fn next(Orange) = ...`

warning[W004]: this case can never be reached
 --> 53-warnings.ry:6:3
  |
6 |   0 -> "zero"
  |   ^
  |
5 |   _ -> "any"
  |   - this case already handles everything
  |
  = help: cases are tried in order: put `_` last

warning[W001]: `unused` is never used
 --> 53-warnings.ry:9:3
  |
9 |   unused = x * 2
  |   ^^^^^^
  |
  = help: remove it, or name it `_unused` if this is on purpose

warning[W003]: `len` hides the built-in function `len`
  --> 53-warnings.ry:12:1
   |
12 | len = 3
   | ^^^
   |
   = help: in this file, `len` will now mean your definition; choose another name to keep the built-in one

warning[W005]: there is no function named `strlen`
  --> 53-warnings.ry:13:13
   |
13 | print([1 2].strlen())
   |             ^^^^^^ unknown
   |
   = note: `value.strlen(...)` calls `strlen(value ...)`, or the field `strlen` of a record
   = help: in Rythme, this is called `len`

✓ 53-warnings.ry: no errors, 5 warning(s)
```

Exit code: 0.

The checker also infers what the **parameters of each function** must be,
from how its code uses them: `side * side` needs numbers, `upper(t)` a
text, `p.name` a record (or a value whose constructor has a field `name`),
`if c` a Bool, a `match` the kinds of its patterns, a call to another
function what that one needs. It follows every way through the function:
the branches of an `if` or of a `match`, and the definitions of a function
(one per case), add up their kinds; one operation after the other narrows
them down; a `?`, or a call that may end the program (`exit`), keeps what is
known at that point. A call with an argument of another kind fails every
time it runs: the checker reports it, with the code, the message and the
help of the error the function would stop with, where it stops in the
function, and what the function needs. Nothing is reported when the call
may work: a function that works on several kinds of values (`twice` below,
on numbers, texts and lists), definitions chosen by their patterns or their
guards, recursion, functions never called. What the functions of another
file need is not inferred.

```rythme
fn area(side) = side * side
fn shout(t) = upper(t) + "!"
fn twice(x) = x + x
print(area(3) shout("hi") twice("ab"))
print(area("big"))
print(shout(5))
```

`rythme check 54-params.ry`:

```text
error[E005]: cannot use `*` with Text and Text
 --> 54-params.ry:5:7
  |
5 | print(area("big"))
  |       ^^^^^^^^^^^ `area` stops with this error, every time
  |
1 | fn area(side) = side * side
  |                      - in `area`: Text "big" * Text "big"
  |
  = note: from how `area` uses `side`, it must be of type `Int` or `Float`
  = more about this error: `rythme explain E005`

error[E005]: `upper` expects a text as argument 1, but got Int 5
 --> 54-params.ry:6:7
  |
6 | print(shout(5))
  |       ^^^^^^^^ `shout` stops with this error, every time
  |
2 | fn shout(t) = upper(t) + "!"
  |                     - in `shout`: wrong kind of value
  |
  = note: from how `shout` uses `t`, it needs: `fn shout(t: Text) -> Text`
  = help: usage: `upper(text)`
  = more about this error: `rythme explain E005`

✗ 54-params.ry: 2 error(s)
```

In an editor, the hover of a function shows what the checker infers, as a
signature: `fn area(side: Int|Float) -> Int|Float`, the kinds each
parameter must be (separated by `|`) and what a call gives back, when they
are known (see [7.5](#75-editors-and-the-language-server)).

### 5.6 Error and warning codes

Every error and warning has a code. `rythme explain CODE` (or
`rythme help CODE`, or `:explain CODE` in the REPL) gives a long explanation
with examples; the code may be written in lowercase.

| Code | Name | When |
|------|------|------|
| E001 | Syntax error | the code does not follow the grammar: a missing bracket or `then`, braces used for a block (`if x { ... }`), a keyword from another language, chained comparisons, `_` used as a value, `{name, ..others}`, an expression too long or nested too deeply... |
| E002 | Text never closed | a `"` or a `{` inside a text is never closed |
| E003 | Unknown name | a name or constructor that is not defined at this place, a value used before its definition, or a private name (`_name`) of another file |
| E004 | Wrong number of arguments | a call or a constructor pattern with too many or too few values; definitions of one function with different numbers of parameters |
| E005 | Wrong kind of value | an operation or a function received a kind of value it does not accept (`"a" * 2`, a condition that is not a Bool, values that cannot be compared...) |
| E006 | No case matches | no `match` case, no definition of a function, or no definition pattern accepts the value |
| E007 | Index out of range | `list[i]` or `text[i]` outside the valid positions |
| E008 | Division by zero | `/`, `//` or `%` by zero, or `0 ** -n` |
| E009 | Not a function | a value that is not a function is called (`x(3)`, `None()`) |
| E010 | Unknown field | the record or the variant has no field with this name |
| E011 | Already defined, or changed from a function | a function, type, constructor or field defined twice in the same place, or a function that changes a name defined outside of it |
| E012 | Number too large | no longer given: whole numbers have no size limit (a number of more than 100000 digits is E023) |
| E013 | `unwrap` found no value | `unwrap` on `None` or `Err(...)` |
| E014 | Too many nested calls | calls nested deeper than the stack allows |
| E015 | Assertion failed | `assert`, `assert_eq`, or a test that ended with `false`, `Err(...)` or `None` |
| E016 | Wrong use of `?`, `return`, `break` or `continue` | `?` or `return` outside a function, `break` or `continue` outside a loop ([3.20](#320-leaving-a-loop-break-and-continue)), or `?` on a value that is not an Option or a Result |
| E017 | File problem | a file that cannot be read or is not found, a folder given instead of a file, files that use each other in a circle, or `input()` at the end of the input |
| E018 | Unexpected character | a character or a number with no meaning here (`'`, `&`, `2x`, `...`, `++`, an unknown escape sequence, a lookalike such as `×` or an invisible character copied from a document) |
| E019 | `if` without `else` | an `if` with no `else` whose value is used, or whose branch only computes a value ([3.9](#39-if)) |
| E020 | Missing `end` | a function (named or anonymous), `test`, `match`, `for`, `while` or `do` block that is never closed |
| E021 | Program stopped by `fail` | `fail(message)` was called |
| E022 | Impossible conversion | `int(t)` or `float(t)` on a text that is not a number |
| E023 | Invalid value | a value of the right kind but outside what is accepted (a negative count, `min` of an empty list, `sqrt(-1)`, a range, a list or a text too large, a whole number of more than 100000 digits, an exit code outside 0–255...) |
| E024 | A value is lost | a line computes a value that nothing uses |
| E025 | Project or package problem | a `rythme.toml` or `rythme.lock` that cannot be read, a dependency not installed, or `rythme install` that cannot get one (see [7.7](#77-projects-and-packages)) |
| E026 | Invalid regex | a regex that breaks a rule (a `(` never closed, `*` with nothing to repeat, an unknown `\q`...), or a replacement of `replace_all` with a group that does not exist |
| E027 | A written type does not fit | a value that surely has another type than the one written for it (`total: Float = 0`, an argument, a result), or a written type that does not exist ([4.10](#410-written-types)) |
| E028 | A way of writing removed in Rythme 3.0 | a second way of writing the same thing, taken from Ruby: `"#{x}"`, `unless`, a call without parentheses (`print "hi"`), a block (`xs.map do \|x\| ... end`, `{ \|x\| ... }`); `rythme fix` rewrites them as `"{x}"`, `if not`, `print("hi")` and `fn(x) = ...` ([3.14](#314-functions-given-to-calls)) |
| E029 | A broken promise | a `requires`, an `ensures`, an `invariant` or the `where` of a type is false while the program runs ([4.12](#412-promises-requires-ensures-invariant-where)) |
| W001 | Unused name | a local name is defined but never used, its new value is lost when the function ends, or a file only defines functions and never calls its `main` |
| W002 | Forgotten case | a `match` or a one-parameter function does not handle every possible value |
| W003 | Built-in function hidden | a top-level definition takes the name of a built-in function |
| W004 | Case never reached | a case or definition comes after one that accepts everything or the same values (or after ranges that together hold all its numbers), can never match the value, or is an empty range (`9..1`), also in `for`; or a function that uses `?` never gives the `Some` or the `Ok` that is expected from it |
| W005 | Unknown function after a dot | `value.name(...)` where no function and no record field has this name |
| W006 | Comparison always false | `==` or `!=` between values of kinds that are never equal (`count == "3"`) |
| W007 | Test that can never fail | a test that only computes or shows a value, and never compares it with what is expected |
| W008 | Result lost | a line that only calls a function without effect, like `push(list x)`: it gives a new value, and changes nothing; or whose error (`write_file(path text)`) or task is lost; or that names a function without calling it |
| W009 | Function shown | a function shown in a text or printed (`<fn name>`) instead of what it gives |
| W010 | Ranges that overlap | a range pattern shares numbers with a range of a case or definition before it: they always go to the first one |
| W011 | Index or subtraction instead of a call | `show [1]` or `show -1` is written where `show` is a function, but the file gives `show` a value elsewhere: it is an index or a subtraction, not a call; write `show([1])` ([3.15](#315-calls-always-have-parentheses)) |
| W012 | A space between values | outside a list or the arguments of a call, `x -1` subtracts, `xs [0]` is an index and `f (x)` a call, though they look like two values; in a list, `[f (x)]` gives a function and a value, and a space separates two values in a bracket that uses commas (`[x -1, 2]` is three values) ([3.16](#316-without-commas-a-space-separates-the-values)) |
| W013 | A line outside the `else` | an `if` on several lines without its `end`, followed by a line indented as if it were in the `else`: that line runs in every case; add `end`, or align the line with the `if` ([3.9](#39-if)) |
| W014 | A command written for a shell | the text given to `run` or `ask` holds a sign that only a shell understands (`\|`, `>`, `&&`, `$HOME`...): no shell reads it, so it is plain text; the help writes the command with a shell ([6](#6-standard-library), *Other programs*) |

---

## 6. Standard library

The 336 built-in functions are always available, without `use`. Like the
keywords, their names are in English. `rythme help builtins` lists all of
them, one line each: the essentials first, then the others by category; `rythme help NAME` (or `help(NAME)` in a
program, or `:doc NAME` in the REPL) shows the documentation of one, with
examples whose values are checked by the tests of Rythme. This section gives
the conventions and what each category holds; `rythme help NAME` is the
reference for the details of each function.

**Conventions.**

- The data comes first: `map(list f)`, `split(text separator)`,
  `put(record name value)`. This is what makes `|>` work:
  `list |> map(f)` is `map(list f)`.
- Functions never change their arguments; they return new values.
- A function that may find nothing returns an Option; a function that may
  fail for reasons outside the program (a text typed by a user, a file)
  returns a Result. Other functions stop the program on invalid input: E005
  for a wrong kind of value, E022 for an impossible conversion, E023 for a
  value outside what is accepted.
- Wherever a function is expected, any function works: a named function, an
  anonymous one, a built-in or a constructor (`map([1 2] Some)`). Functions
  that test elements (`filter`, `any`, `all`, `find`, `count`, `partition`)
  need a function that returns a Bool (E005).
- The texts of `Err(...)` values made by built-ins (for example by
  `parse_int`) are written in the language of the messages.
- Mistakes get a hint: the name of a function of another language gives its
  Rythme name (`charCodeAt` → `char_code`, `padStart` → `pad_left`, `takeWhile` →
  `take_while`, `stringify` → `to_json`...), and a value of a neighbouring
  kind points to the right function (a text given where a list is expected:
  `chars`; a record: `entries`, `keys` or `values`; a list given to `put`,
  `remove`: `set_at` or `remove_at`; an Option given to
  `flat_map`: `and_then`). When the kinds of the values are certain, these
  mistakes are found before running (see [5.5](#55-the-check-before-running)).

**Essentials.** About thirty functions are enough for most programs, and
`rythme help essentials` shows each one with an example, next to the few
notions they need: `print`, `input`, `read_file`; `text`, `int`, `float`,
`parse_int`, `round`; `len`, `upper`, `lower`, `trim`, `split`, `join`,
`contains`, `replace`; `map`, `filter`, `fold`, `sum`, `each`, `sort`,
`reverse`, `first`, `get`, `count`, `find`; `unwrap_or`; `assert_eq`. The
paragraphs below describe them with the rest of their category.

**Basics.** `print(values...)` and `debug(value)` (see [2.13](#213-how-values-are-shown)),
`text(value)` (display form as a text) and `text(number decimals)` (a number
with exactly this many decimals, at most 100: `text(5 2)` is `"5.00"`),
`input(prompt)` (reads a line from the keyboard; at the end of the input,
error E017), `input_lines()` (every line of the standard input until its end,
in a Result: for `rythme count.ry < names.txt`), `type_of(value)`, `help(value)`, `assert(condition message)`,
`assert_eq(actual expected)`, `fail(message)`, `args()` (the words given
after the file name on the command line), `options()` (the words of
`args()` read as options, in a Result: see below), `env(name)` (an environment
variable, as an Option), `exit(code)`, `time()` (seconds since 1970, a
Float), `random()` (a Float in [0, 1)), `random(a b)` (an Int from a to b,
included), `random(list)` (an element), `random_seed(n)` (the same draws on
every run: see *Chance and seeds* below).

**Numbers.** `abs`, `min` and `max` (several values, or one list), `sqrt`,
`pow(x n)` (same as `**`), `floor`, `ceil` and `round(x)` (give an Int),
`round(x digits)` (gives a Float), `int(x)` (cuts the decimals; reads a text;
`true` is 1), `float(x)`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan(x)` and
`atan(y x)` (the angle of the point (x, y), from −π to π), `log(x)` and
`log(x base)`, `exp`, `is_even`, `is_odd`, `gcd` and `lcm` (of two whole
numbers), and the constant `pi`.

**Text.** `len`, `upper`, `lower`, `capitalize` (the first character in
uppercase, or in titlecase where Unicode has one: `ǆ` gives `ǅ`, `ß` gives
`Ss`), `trim`, `pad_left(x width fill)` and `pad_right` (to line up
columns; `fill` is a space by default), `split(text)` (at white space) and
`split(text separator)` (an empty separator cuts into characters),
`join(list separator)`, `contains`, `starts_with`, `ends_with`,
`replace(text old new)`, `chars`, `lines`, `repeat(x n)`, `char_code(c)`
and `char(code)` (a character and its Unicode number), `is_digit`,
`is_letter` and `is_space` (is the text, not empty, made only of such
characters?), `parse_int(text)` and `parse_float(text)` (Results; spaces
around the number and `_` are accepted), `parse_json(text)` (a Result: JSON
objects become records, arrays lists, `null` `None`; an error gives the line
and the column) and `to_json(value indent)` (the JSON text of a value, on
one line, or one element per line shifted by `indent` spaces, at most 16),
`trim_start` and `trim_end` (spaces and line breaks of one side only),
`words(text)` (letters and digits, with `'`, `’` or `-` inside a word:
`"it's"`, `"well-known"`), `equals_ignore_case(a b)` (uppercase and
lowercase count as equal, `ß` as `SS`), and
`format_number(x decimals language)` (thousands separated, `decimals`
decimals if given, at most 100, rounded like `round`; `language` is `"en"`
by default: `1,234.5`; `"fr"`: `1 234,5`, with a plain space; `"de"`,
`"es"`, `"it"`, `"nl"`, `"pt"`: `1.234,5`; `"fr-CA"` counts as `"fr"`).

**Regexes.** A regex (regular expression) is a text that describes pieces
of text. `matches(text regex)` (does the *whole* text match?),
`find_first(text regex)` (an Option), `find_all(text regex)` (every
match, left to right, never overlapping; an empty match right after the
previous one is skipped), `captures(text regex)` (an Option of a list: the
whole match, then the text of each group, `""` for a group that took no
part), `captures_all`, `named_captures(text regex)` (an Option of a record,
one field per group `(?<name>...)`; E023 without named groups),
`split_by(text regex)` (an empty match never cuts) and
`replace_all(text regex new)` (`new` is a text where `$1`, `$<name>`, `$0`
and `$$` stand for a group, a named group, the whole match and a `$`, or a
function given each match, which must return a text). A regex is made of
characters, `.` (any character but `\n`), classes `[abc]`, `[a-z]`,
`[^...]` (a `]` right after `[` or `[^` and a `-` at an end are themselves),
`\d` (0 to 9), `\w` (a letter, accents included, a digit or `_`), `\s` (a
space, a tab or a line break), their opposites `\D`, `\W`, `\S`, `\b` and
`\B` (at the edge of a word, or not), `^` and `$` (the start and the end of
the text), `\n`, `\t`, `\r`, a backslash before a sign for the sign itself
(`\.`), alternatives `a|b`, groups `(...)`, `(?:...)` (without capture) and
`(?<name>...)` (or `(?P<name>...)`), the repetitions `*`, `+`, `?`, `{n}`,
`{n}` and `{n,m}` (n and m up to 1000), which take as much as they can,
or as little with a `?` after them (`*?`), and `(?i)` at the start, to
ignore the case. The usual rules choose between several matches: the
leftmost, then the first alternative, then the longest repetition. Searching
takes a time proportional to the length of the text times the size of the
regex, whatever they are: the engine follows every way at once instead of
trying one after the other (no "catastrophic backtracking"), and the
searches of `find_all`, `split_by` and `replace_all` skip the ways that an
earlier one showed to lead nowhere, so that finding every match usually
reads the text about once; for a
repetition of a part that can match an empty text, like `(a*)*`, it may
choose another end than other engines. In a Rythme text, a backslash is
written twice and braces `\{` and `\}`: `"\\d\{4\}"` is the regex
`\d{4}`; a sign in brackets needs no backslash: `"[.]"`, `"[(]"`. A
mistake in a regex stops the program with E026, which points to it in the
regex; when the regex is written in the call, it is found before running,
at its place in the code.

**Lists.** `map`, `filter`, `reject(list f)` (the elements for which f is
false), `fold(list start f)`, `scan(list start f)` (every intermediate
result of `fold`), `each`, `each_with_index(list f)` (calls `f(x i)`),
`sum` (and `sum(list f)`, the sum of `f(x)`), `product`, `first` and `last`
(an Option; `first(list n)` and `last(list n)` give the first or last n
elements), `get(x key)`, `push(list x)`, `set_at(list i x)`,
`insert_at(list i x)` and `remove_at(list i)` (negative positions count
from the end), `reverse`, `sort`, `sort_by(list key)` (stable), `unique`,
`shuffle`, `slice(x, start, end)`, `take`, `drop`, `take_while(x f)` and
`drop_while(x f)`, `step_by(x n)` (one element out of n), `chunks(x n)`
(pieces of n elements) and `windows(x n)` (every group of n neighbouring
elements), `zip`, `enumerate`, `any`, `all`, `find`, `count` (and
`count(list)`, the number of elements), `index_of`,
`min_by(list key)` and `max_by(list key)`, `flatten`, `flat_map`,
`partition`, `group_by(list key)` (a record whose field names are the keys
as texts), `is_empty`. Many of them also accept texts (`first`, `last`,
`get`, `reverse`, `slice`, `take`, `drop`, `take_while`,
`drop_while`, `step_by`, `chunks`, `windows`, `index_of`), records (`len`,
`contains`, `get`, `is_empty`) or Options and Results (`map`).

**Records.** `keys`, `values`, `entries` (a list of `[name value]`) and
`from_entries` (the opposite), `contains(record name)`,
`put(record name value)`, `remove(record name)`, `map_values(record f)`.

**Dictionaries and sets.** `dict()`, `dict(pairs)` and `dict(record)`,
`set()` and `set(list)` build them (see [2.15](#215-dict-and-set)). The
functions of lists and records work on them too: `len`, `is_empty`,
`get(dict key)` (an Option), `contains(x key)` (a key of
a dict, an element of a set), `put(dict key value)`, `push(set x)`,
`remove(x key)` (a key of a dict, an element of a set), `keys(dict)`,
`values(x)` (the values of a dict, or the elements of a set, as a list),
`entries(dict)` (a list of `[key value]`), `map_values(dict f)`,
`filter(dict f)` and `reject(dict f)` (f receives each key and its
value), `filter(set f)`, `reject(set f)`, `each(dict f)` (f receives each
key and its value), `each(set f)`, `map(set f)` (the set of the
results). Then `union(a b)` (two sets, or two
dicts: for a key in both, the value of `b` wins), `intersection(a b)` and
`difference(a b)` (for dicts, the pairs of `a` whose key is, or is not, in
`b`) and `is_subset(a b)` (two sets). `to_json` writes a dict whose keys are
all texts, or all symbols, as a JSON object, and a set as an array; `dict(parse_json(text)?)`
reads an object as a dict. The other list functions do not take them:
`values(x)` or `entries(x)` give a list first.

```rythme
a = set([1 2 3])
b = set([2 3 4])
print(union(a b) intersection(a b) difference(a b) is_subset(set([2]) a))
print(push(a 0) remove(a 2) contains(a 2) values(a) map(a fn(x) = x % 2))
prices = dict([["apple" 3] ["pear" 5] ["fig" 9]])
print(filter(prices fn(name price) = price < 6) map_values(prices fn(p) = p * 2))
print(union(prices dict([["fig" 1] ["kiwi" 4]])))
counts = fold(split("a b a c b a") dict() fn(d w) = put(d w unwrap_or(get(d w) 0) + 1))
print(counts entries(counts))
print(to_json(counts) to_json(set([1 2])) dict(unwrap(parse_json("\{\"x\": 1}"))))
```

```text
set(1 2 3 4) set(2 3) set(1) true
set(0 1 2 3) set(1 3) true [1 2 3] set(0 1)
dict("apple" => 3 "pear" => 5) dict("apple" => 6 "fig" => 18 "pear" => 10)
dict("apple" => 3 "fig" => 1 "kiwi" => 4 "pear" => 5)
dict("a" => 3 "b" => 2 "c" => 1) [["a" 3] ["b" 2] ["c" 1]]
{"a": 3, "b": 2, "c": 1} [1, 2] dict("x" => 1)
```

**Option and Result.** `unwrap`, `unwrap_or(x default)`, `is_some`,
`is_none`, `is_ok`, `is_err`, `and_then(x f)` (one more step that may fail:
`f` gives an Option or a Result), `ok_or(option error)` (an Option made a
Result, ready for `?`), `map_err(result f)`, and the constructors `Some`,
`None`, `Ok`, `Err`.

**Files.** `read_file(path)` (`Ok(text)` or `Err(message)`), `read(source)`
(the same for a file, and `http_get` for a web address `http://` or
`https://`: one word for every place a text comes from, as in REBOL),
`write_file(path value)` (writes the display form, replacing the content:
`Ok(())` or `Err(message)`), `append_file(path value)` (adds at the end,
creating the file if needed), `file_exists(path)` (a Bool, for a file or a
folder), `file_info(path)` (`Ok({is_folder size})`, the size in bytes, 0 for
a folder), `list_folder(path)` (the names inside a folder, in alphabetical
order), `create_folder(path)` (with the missing folders around it; `Ok(())`
also when it already exists), `delete_file(path)` (one file, never a folder:
no function deletes a folder).
Relative paths are relative to the current folder. Every error is an
`Err(message)` that names the path: `"file not found: notes.txt"`,
`"folder not found: photos"`, `"permission denied: ..."`, a file given
instead of a folder or the reverse, an empty path.

`copy_file(from to)` copies a file, or a folder with all that it holds, and
`move_file(from to)` moves it or gives it another name, also from one disk to
another. A file that already exists at the new place is replaced, as with
`write_file`; a folder only goes to a new place (`Err` if there is one
already). When a move fails, the file is still where it was. A copy keeps the
rights of the file, a file that is replaced keeps its own.
`find_files(folder pattern)` gives the paths of the files of a folder and of
all the folders inside it, in alphabetical order: in the pattern, `*` stands
for any characters and `?` for one (`"*.txt"`); a pattern with `/` is about
the whole path, where `**` stands for any folders (`"2024/**/*.jpg"`). Links to
folders are not followed. `read_bytes(path)` and `write_bytes(path bytes)` read
and write any file, an image for example, as a list of whole numbers from 0 to
255. `current_folder()` is where the program was started, and `temp_folder()`
creates a new empty folder, that only you can open, for temporary files.

```rythme
unwrap(write_file("notes.txt" "hello"))
unwrap(create_folder("backup/2024"))
print(copy_file("notes.txt" "backup/2024/notes.txt"))
print(move_file("notes.txt" "backup/first.txt"))
print(file_exists("notes.txt") find_files("backup" "*.txt"))
print(copy_file("missing.txt" "copy.txt"))
print(write_bytes("data.bin" [82 121 0 255]) read_bytes("data.bin"))
```

```text
Ok(())
Ok(())
false Ok(["backup/2024/notes.txt" "backup/first.txt"])
Err("file not found: missing.txt")
Ok(()) Ok([82 121 0 255])
```

`join_path(parts)` joins a list of texts with `/`, which Linux, macOS and
Windows all understand (with `\` when the parts use only `\`, as Windows
paths do); a separator at the end of a part is not repeated, and empty parts
are skipped. Only the first part may start at a root (`/`, `\`, or a drive
like `C:`): a part like `"/etc"` after another one is E023, so that a path
never leaves its folder by surprise. `split_path(path)` cuts a path at each
`/` or `\`, whatever the system; the root of an absolute path (`/`, `C:\`,
`\\` for a network path) is its first part, and `join_path` puts the parts
back together.

`options()` reads the words of `args()` (or `options(words)`, the list
given) into a record, in a Result. `--name=value` gives the field `name`
with the text `value`; `--name` and `-n` give `true`; a `-` in a name
becomes `_` (`--dry-run` is `dry_run`); the other words, in order, are in
the field `args`, and so are all the words after `--`. A negative number
like `-5` is a word. An option given twice, a name that does not start with
a letter, a word like `-abc` (several letters after one `-`) and `--args`
give `Err(message)`. An option that may be missing is read with
`get(opts "name")` (an Option) or tested with `contains(opts "name")`.

In the playground, every function of files and folders and `input_lines`
give `Err("`read_file` is not available in the browser: ...")`, and
`file_exists` is always `false`.

**Other programs.** `run(command options)` starts another program, waits for
its end and gives `Ok(what it wrote)`, without the last line break, or
`Err(message)`: when it cannot start (`program not found: ...`), or when it
ends with another code than 0 (the message has the code and the end of what
it wrote on its error output).

- The command is a **text**, cut at its spaces (`run("git log -3")`; quotes
  keep a word with spaces whole), or a **list**, the program then each
  argument as it is (`run(["python3" "plot.py" "my data.csv"])`). Use a list
  when an argument comes from somewhere else.
- **No shell reads the command**: `|`, `>`, `*`, `&&` and `$HOME` are plain
  text, and `rythme check` says so (W014). When a shell is needed, name it:
  `run(["sh" "-c" "ls | wc -l"])`.
- A **file** whose name ends with `.py`, `.go`, `.rs`, `.sh`, `.js`, `.rb` or
  `.ry` is run with its language, which must be installed: `run("plot.py")`.
  A Rust file is compiled once, then kept in the cache folder of the user; it
  is compiled again when one of its files, or a variable that it reads, changes.
- The options are a record: `input` (the text that the program reads, empty
  otherwise), `folder` (where it runs), `env` (variables to add), `seconds`
  (after this time, the program and those it started are stopped, and the
  result is an `Err`) and `live: true` (it writes straight on the screen, and
  the result is `Ok("")`). An option that does not exist is E023.

`ask(command value options)` talks with a program in any language: it sends
the value in JSON on its standard input, and gives `Ok(value)` from the JSON
that it prints, or an `Err` that shows what it printed instead. The options are
`folder`, `env` and `seconds`. With this file `mean.py`,
`ask("mean.py" [2 4 6])` gives `Ok(4.0)`:

```python
import json, sys
xs = json.load(sys.stdin)
print(json.dumps(sum(xs) / len(xs)))
```

`rythme help other_languages` shows the same program in Go, Rust, Shell and
JavaScript, and how these languages start a Rythme program. Here the other
program is in Rythme, so that the example runs everywhere:

```rythme
unwrap(write_file("double.ry" "xs = unwrap(parse_json(input()))\nprint(to_json(map(xs fn(x) = x * 2)))"))
print(ask("double.ry" [1 2 3]))
print(run("double.ry" {input: "[10]" seconds: 30}))
print(run("no_such_program --help"))
```

```text
Ok([2 4 6])
Ok("[20]")
Err("program not found: `no_such_program` (is it installed on this computer?)")
```

In the playground and in the sandbox, `run` and `ask` give an `Err`.

**Dates and times.** A date is a record `{year month day}`, with `hour`,
`minute` and `second` for a moment of the day (a missing one is 0), and
`offset`, the number of minutes the time is ahead of UTC, when it is known.
Years go from 1 to 9999, in the Gregorian calendar (leap years every 4
years, except every 100 years, except every 400 years). `now()` (the local
date and time with its `offset`: from the time zone of the system on Linux
and macOS, of the browser in the playground, 0 (UTC) elsewhere), `today()`
(`{year month day}`), `parse_date(text)` (a Result; ISO 8601:
`"2024-02-29"`, then optionally `T` or a space and a time `13:05` or
`13:05:00`, a fraction of a second, ignored, and `Z` or an offset `+01:00`,
`+0100` or `+01`), `format_date(date)` (back to ISO 8601, with the time and
the offset when the date has them), `is_date(value)`, `add_days(date n)`
and `add_seconds(date n)` (the time of day and the offset stay;
`add_seconds` always gives a time), `days_between(a b)` (whole days from a
to b, rounded toward zero) and `seconds_between(a b)` (offsets count),
`day_of_week(date)` (1 for Monday to 7 for Sunday, as in ISO 8601),
`days_in_month(year month)`, `is_leap_year(year)`. A record that is not a
date (an unknown or missing field, a number out of range, a 30 February)
stops these functions with E023, which says what is wrong. An offset is a
fixed number: there are no daylight saving rules, so one day after a moment
is the same time on the next day.

**CSV.** The tables of spreadsheets, as RFC 4180 describes them.
`csv_parse(text separator)` gives `Ok(rows)`, each row a list of texts;
`csv_records(text separator)` reads the first line as the names of the
columns and gives `Ok(records)`, one record for each other line, with one
field for each column, in their order; `csv_format(rows separator)` writes
rows (lists of fields, or records: then a first line names their fields) as
a text, each row ended by `\n`. The separator is `","` unless given: `";"`
for spreadsheets in French, `"\t"` for tabs; a separator that is not one
character, or is a quote or a line break, is E023. Reading follows the RFC:
a field between quotes may hold separators, line breaks and quotes written
twice (`"say ""hi"""`); lines end with `\n` or `\r\n` (kept as they are
inside quotes); the last line may have no line break; empty lines are
skipped (a line with only `""` is a row of one empty field); spaces are
kept; the mark some programs write at the start of a file (BOM) is skipped.
`csv_parse` keeps rows of different lengths. Every field is a text:
`parse_int` and `parse_float` give numbers. A text that is not valid CSV
gives `Err(message)`, with the line and the column of the mistake: a quote
that is never closed, a quote in the middle of a field that does not start
with one, something else than a separator or the end of the line after a
closing quote; `csv_records` also gives `Err` for two columns of the same
name and for a line that does not have as many fields as the header.
Writing puts a field between quotes only when it needs them (the separator,
a quote or a line break inside, or a row of one empty field); a field is a
text, a number or a Bool (written as `print` writes them; another value is
E005); records must all have the fields of the first one (E023). So
`csv_parse(csv_format(rows))` gives `Ok(rows)` back for rows of texts, and
`csv_records(csv_format(records))` gives the records back.

*Records rather than dictionaries:* the records of `csv_records` keep the
order of the columns (a dictionary orders its keys), print like a line of
the table, are read with `r.name` and work with `keys`, `values`, `get` and
`csv_format`, like the objects of `parse_json`. A column whose name is not a
Rythme name is read with `get(r "first name")` (an Option);
`dict(record)` makes a dictionary of a record when one is needed.

```rythme
grades = "name;grade;comment\nAda;18,5;\"very good; keep going\"\nAlan;17;\"says \"\"hi\"\"\"\n"
rows = unwrap(csv_records(grades ";"))
print(rows[0])
print(rows |> map(fn(r) = unwrap(parse_float(replace(r.grade "," ".")))))
print(csv_parse("a,\"b\nc\",d\r\ne,f,g"))
table = [["item" "price"] ["bread" 1.5] ["jam, homemade" 4]]
print(write_file("prices.csv" csv_format(table)))
print(read_file("prices.csv") |> and_then(csv_parse))
print(read_file("prices.csv"))
print(trim_end(csv_format([{x: 1 y: "a;b"} {x: 2 y: "c"}] ";")))
print(csv_parse("a,b\nc,d\"e"))
print(csv_records("a,b\n1"))
```

```text
{name: "Ada" grade: "18,5" comment: "very good; keep going"}
[18.5 17.0]
Ok([["a" "b\nc" "d"] ["e" "f" "g"]])
Ok(())
Ok([["item" "price"] ["bread" "1.5"] ["jam, homemade" "4"]])
Ok("item,price\nbread,1.5\n\"jam, homemade\",4\n")
x;y
1;"a;b"
2;c
Err("line 2, column 4: a quote in the middle of a field: put the whole field between quotes, and write each quote inside it twice (\"5\"\" screen\")")
Err("line 2: 1 field(s), but the header has 2 column(s)")
```

In the playground, `csv_parse`, `csv_records` and `csv_format` work as
everywhere; only the files are missing (`read_file` gives an `Err`).

**Chance and seeds.** `random` and `shuffle` draw other values on every
run. `random_seed(n)` (a whole number) makes the draws that follow depend
only on `n`: after `random_seed(n)`, the same calls give the same values, in
the same order, on every run and every system, with the same version of
Rythme (another version may draw other values: the promise is for one
version). `rythme run --seed N file.ry` does the same for the whole run, as
if the program started with `random_seed(N)`; it is given before the file,
since what follows the file is for the program. Without either, nothing
changes: each run starts from the clock. In a test, call `random_seed` at
its start, so that its draws do not depend on the tests before it. The
generators of property tests (`check_all`, `sample`) have their own seed,
`rythme test --seed N` (see [4.8](#48-tests)), and `random_seed` does not
change it.

```rythme
random_seed(2024)
dice = map(1..10 fn(_) = random(1 6))
print(dice)
random_seed(2024)
print(map(1..10 fn(_) = random(1 6)) == dice shuffle(["Ada" "Alan" "Grace"]) random(["heads" "tails"]))
```

```text
[6 4 6 1 2 1 1 4 6 1]
true ["Ada" "Grace" "Alan"] tails
```

**Property tests.** `check_all(property generator cases)`, `sample(generator n)`,
and the generators `ints(min max)`, `floats(min max)`, `texts(max_length)`,
`bools()`, `lists_of(generator max_length)`, `one_of(list)` and
`records_of(fields)` (see [4.8](#48-tests)). A generator is a record like
`{generator: "ints" min: 1 max: 6}`; one that is not well made stops
`check_all` and `sample` with E023.

**Machine learning.** Vectors are lists of numbers, matrices lists of rows
of the same length: the functions of this category take them as they are and
give new lists, always of Floats (whole numbers of any size count as
numbers). `dot`, `norm`, `vector_add`, `vector_sub` and `vector_mul` (number
by number, on two vectors or two matrices of the same shape),
`vector_scale(x k)`, `zip_with(xs ys f)` (a list function: any `f` on the
pairs), `matmul(a b)` (a matrix by a matrix, or by a vector, which gives a
vector), `transpose`, `zeros(n)` and `zeros(rows columns)`, `ones`,
`identity_matrix(n)`, `shape` (the length at each level: `[2 3]` for 2 rows
of 3 numbers); `sigmoid`, `tanh`, `relu`, `softmax`; `stats(xs)` (a record
`{count mean median std_dev min max}`; `stats(xs).std_dev` is the standard
deviation), `variance` (of the whole population: divided by n), `percentile(xs p)` (p from 0 to 100,
between the two closest numbers in proportion, as spreadsheets do),
`argmax`, `argmin` (the first position of the largest or smallest number),
`normalize` (from 0.0 for the smallest to 1.0 for the largest). The names
`mean`, `median` and `average` are left to programs, which often define
them: `stats(xs).mean` and `percentile(xs 50)` give them.
`random_normal(mean sd)`, `random_choice_weighted(xs weights)` and
`train_test_split(xs share)` (a record `{train test}`, after a shuffle)
follow `random_seed` like `random`.

`derivative(f x)` and `gradient(f xs)` compute slopes by central
differences, (f(x + h) − f(x − h)) / 2h with h = 0.00001 × max(1, |x|). The
same formula with 2h estimates the error of the first one, and only the
digits that it and the rounding of the values of f leave sure are kept:
about 9 significant digits for a smooth function, so that
`derivative(fn(x) = x * x 3)` is `6.0` and `derivative(exp 1)` is
`2.718281829`. The slopes are numerical, not symbolic: f is called four
times per number, and an error of f (`sqrt` below 0) is its own.

```rythme
w = [[1 2] [3 4]]
print(matmul(w [1 1]) transpose(w) shape(w))
print(stats([2 4 4 4 5 5 7 9]))
print(softmax([1 2 3]) |> map(fn(p) = round(p 2)) argmax([0.1 0.7 0.2]))
print(derivative(fn(x) = x ** 3 2) gradient(fn([x y]) = x * y [3 4]))
```

```text
[3.0 7.0] [[1.0 3.0] [2.0 4.0]] [2 2]
{count: 8 mean: 5.0 median: 4.5 std_dev: 2.0 min: 2.0 max: 9.0}
[0.09 0.24 0.67] 1
12.0 [4.0 3.0]
```

Two values of different shapes stop the program with E023, and the message
names both shapes; an element that is not a number is E005, with its
position. No value makes these functions crash: empty and ragged lists are
errors with a message, `nan` is never chosen by `argmax` or `argmin`, and
lists nested more than 64 levels deep are refused.

```rythme
vector_add([1 2 3] [[1 2] [3 4]])
```

```text
error[E023]: `vector_add` needs two values of the same shape, but got a vector of 3 number(s) and a 2×2 matrix
 --> sample.ry:1:1
  |
1 | vector_add([1 2 3] [[1 2] [3 4]])
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = help: `shape(x)` gives the shape of a vector or a matrix: [3] or [2 3]
  = more about this error: `rythme explain E023`
```

**Charts as text.** `plot(ys)` draws the numbers of a list at the positions
0, 1, 2..., and `plot(xs ys)` the points (x, y), on a grid of 50 columns and
11 lines, with the largest, middle and smallest values on the vertical axis
and the extremes of x below; `histogram(xs bars)` counts how many numbers
fall in each of `bars` intervals of the same width (10 if not given) and
draws a horizontal bar for each, in eighths of a column. Both give a text, to
`print`: the same in a terminal, the playground and a test, the same numbers
always giving the same drawing. Numbers that are not finite are left out; a
list without any finite number is E023.

```rythme
heights = [1.52 1.60 1.63 1.68 1.70 1.71 1.75 1.80 1.66 1.72]
print(histogram(heights 4))
print(plot(map(0..20 fn(i) = 10 / (i + 1))))
```

```text
1.52 – 1.59 │██████████ 1
1.59 – 1.66 │██████████████████████████████ 3
1.66 – 1.73 │████████████████████████████████████████ 4
1.73 –  1.8 │████████████████████ 2
  10 ┤•
     │
     │
     │
     │
5.24 ┤  •
     │
     │     •
     │       •  •
     │            •  • •  • •
0.48 ┤                         • • •  • •  • •  • •  • •
     └──────────────────────────────────────────────────
      0                                               20
```

**The web.** `http_get(url headers)`, `http_post(url body headers)` and
`http_request(method url options)`, for the other methods (`"PUT"`, `"PATCH"`,
`"DELETE"`...) with the options `{headers body}`,
give `Ok(text of the answer)`, or `Err(message)` when there is no network,
the address is wrong, the server answers with an error status (the message
starts with it: `the server answered 404: ...`), it does not answer within
30 seconds (10 to connect), or the secure connection fails. `headers` is a
record (or a dict) of texts, like `{"content-type": "application/json"}`;
`body` is a text, often made with `to_json`. Only `http://` and `https://`
addresses are accepted, redirections included. The requests are made by the
program curl, which Windows 10 and later, macOS and most Linux systems have
(otherwise, an `Err` says how to install it): the address, the headers and
the body are given to it on its standard input, never on its command line,
so that an API key stays out of the list of processes (a very long body goes
through a temporary file that only you can read). Keep keys out of the
code too: read them with `env`. In the playground and in the sandbox, they give
an `Err`.

```rythme
print(http_get("ftp://example.com/data.csv"))
print(http_request("DELETE" "example.com/notes/3"))
```

```text
Err("a web address starts with http:// or https://, not \"ftp://example.com/data.csv\"")
Err("a web address starts with http:// or https://, not \"example.com/notes/3\"")
```

**A web server.** `serve(port handler)` listens on `127.0.0.1:port` (an
address like `"0.0.0.0:8080"` listens for other computers too) and answers
each request with what `handler` gives for it, one request at a time, until
Ctrl-C. The request is a record `{method path query headers body}`: `path`
is decoded (`%20` is a space), `query` and `headers` are dicts of texts (the
names of headers in lower case), `body` is the text sent (`""` without one).
The answer is a text (status 200) or a record `{status headers body}` whose
fields may be left out (200, no headers, `""`); a `content-type` that is not
given is guessed from the body: HTML if it starts with `<`, JSON with `{` or
`[`, plain text otherwise. Each request is written on the error output
(`GET /hello 200`). A request that is not valid HTTP/1.x gets an answer 400
(408 too slow, 411 without `content-length`, 413 a body over 10 MB, 431 a
head over 64 KB, 505 another version) and the server goes on; a mistake in
the handler, or an answer of the wrong shape, answers 500, then stops the
program with its error. `serve` gives `Err(message)` when it cannot listen
(the port is already used). It is not available in the playground, nor with
`--sandbox`. The handler is an ordinary function, which a test calls
without any server:

```rythme
fn answer(request) =
  match request.path
    "/" -> "Hello!"
    _ -> {status: 404 body: "Nothing at {request.path}"}
  end
print(answer({method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}))
print(answer({method: "GET" path: "/x" query: dict([]) headers: dict([]) body: ""}))
```

```text
Hello!
{status: 404 body: "Nothing at /x"}
```

**The terminal.** For menus and games. `style(text styles)` gives the text
with a color or a style (`:red`, or a list like `[:bold :green]`; colors
`:black :red :green :yellow :blue :magenta :cyan :white :gray`, backgrounds
`:on_red`... and styles `:bold :dim :italic :underline :reverse`).
`clear_screen()`, `move_cursor(row column)` (counted from 0 from the top
left corner), `hide_cursor()` and `show_cursor()` write their escape codes;
`draw_screen(lines)` writes a whole frame at once, from the top left corner, each
line and the rest of the screen cleared, without flicker. `terminal_size()`
gives `Ok({columns rows})`. `read_key()` waits for a key and gives it at
once, without Enter and without echo: `Ok(key)`, where a key is a text for
a character (`"a"`, `"é"`) and a symbol for the others (`:up :down :left
:right :enter :escape :backspace :tab :delete :insert :home :end :page_up
:page_down`, `:f1` to `:f12`, `:ctrl_a` to `:ctrl_z`). `read_key_timeout(ms)`
waits at most `ms` milliseconds: `Ok(Some(key))` or `Ok(None)`, for a game
that goes on between the keys. From the first key read, the terminal stays
in raw mode; `input` and `input_lines` put it back to normal, and so do the
end of the program and Ctrl-C (which still stops the program), which also
show the cursor again. When the output is not a terminal (a file, another
program, the tests, the playground), `style` gives the text unchanged,
`clear_screen`, `move_cursor`, `hide_cursor` and `show_cursor` write
nothing, `draw_screen` prints its lines, and `terminal_size`, `read_key` and
`read_key_timeout` give `Err(message)`. `NO_COLOR` turns the colors off,
`CLICOLOR_FORCE=1` keeps them in a file or a pipe. The example `snake` is a
whole game.

```rythme
print(style("Game over" [:bold :red]))
draw_screen(["+--+" "|@ |" "+--+"])
print(terminal_size())
```

```text
Game over
+--+
|@ |
+--+
Err("the output of the program is not a terminal (but a file, another program or a test), so it has no size")
```

**More of the library.** Functions that students and professionals expect
from Ruby, Python and Elixir, added after 1.0 (the audit that chose them is
[`stdlib-audit.md`](stdlib-audit.md)):

- text: `center(x width fill)`, `format(value spec)` (the format specs of
  Python: `[[fill]align][sign][#][0][width][,|_][.precision][type]`, with the
  types `d`, `b`, `o`, `x`, `X`, `c`, `e`, `f`, `g`, `%` and `s`; a wrong spec
  is E023), `replace_first`, `occurrences(x item)` (in a list, or pieces of
  a text that do not overlap), `last_index_of`, `remove_prefix` and
  `remove_suffix`, `capitalize_words`, `snake_case`, `camel_case` and
  `kebab_case` (they read names written in any of these styles),
  `swap_case`, `is_upper` and `is_lower`, `bytes` (UTF-8), `split_once`
  (an Option of `[before after]`), `word_wrap(text width)`,
  `edit_distance` (Levenshtein), `inspect(value)` (the code form of a value,
  as a text) and `print_error(values...)` (like `print`, on the error output);
- numbers: `constrain(x low high)` (Ruby's `clamp`, for any values that
  compare), `divmod(a b)` (`[a // b a % b]`), `binomial(n k)` (exact),
  `digits(n base)` (the most significant first), `to_base(n base)` and
  `from_base(text base)` (bases 2 to 36, numbers of any size; a Result),
  `is_nan`, `is_finite`;
- lists: `find_index`, `update_at(list i f)`, `rotate_by(x n)`,
  `intersperse`, `interleave`, `tally` (a dict of counts; `tally(map(xs f))` counts by a key),
  `most_common(list n)`, `unique_by`, `sort_by_desc` (stable),
  `chunk_by` (runs of neighbours with the same key), `split_at`,
  `combinations`, `permutations`, `cartesian_product` (at most 10 million
  elements in all, else E023), `unzip`, `iterate(start n f)`,
  `unfold(start f)` (f gives `Some([value next])` or `None`) and
  `filter_map`; `zip` takes two lists or more;
- records and dicts: `dig(x path)` (an Option, through nested records,
  dicts and lists), `merge_with(a b f)`, `invert`, `select_keys` and
  `reject_keys`, `map_keys`, `update(x key default f)`; sets:
  `symmetric_difference`, `is_disjoint`;
- Option and Result: `unwrap_or_else(x f)` (f receives nothing for `None`,
  the error for `Err(e)`), `expect(x message)` (E013 with the message),
  `all_ok(list)` (a list of Results made one Result);
- dates: `add_months` (the day is kept within the month), `day_of_year`, and
  patterns for `format_date(date pattern)` and `parse_date(text pattern)`:
  `%Y`, `%m`, `%d`, `%H`, `%M`, `%S`, `%y`, `%B`/`%b` and `%A`/`%a` (names in
  English, whatever the language of the messages), `%I` and `%p`, `%j`, `%z`
  and `%%`;
- the web and statistics: `base64_encode`, `base64_decode`, `url_encode`,
  `url_decode` (decoding gives a Result), `linspace(start, end, n)`,
  `correlation` and `covariance`.

```rythme
print(format(3.14159 ".2f") format(1234567 ",") format(42 ">6") format(255 "#x") format(0.256 ".1%"))
print(center("menu" 10 "*") replace_first("a-b-c" "-" "+") occurrences("banana" "an") split_once("key=value" "="))
print(snake_case("HTTPServer") camel_case("user name") kebab_case("Hello World") capitalize_words("ada lovelace"))
print(to_base(255 2) from_base("ff" 16) digits(2024) divmod(17 5) binomial(52 5) constrain(15 0 10))
```

```text
3.14 1,234,567     42 0xff 25.6%
***menu*** a+b-c 2 Some(["key" "value"])
http_server userName hello-world Ada Lovelace
11111111 Ok(255) [2 0 2 4] [3 2] 2598960 10
```

```rythme
tokens = split("the cat and the dog and the bird")
print(tally(tokens) most_common(tokens 2))
print(reverse(sort([3 1 2])) sort_by_desc(tokens len) |> take(2) find_index(tokens fn(w) = len(w) > 3))
print(combinations([1 2 3] 2) cartesian_product([1 2] ["a" "b"]))
print(chunk_by([1 1 2 3 3] fn(x) = x) split_at([1 2 3 4] 1) rotate_by([1 2 3] 1) unzip([[1 "a"] [2 "b"]]))
print(iterate(1 6 fn(x) = x * 2) unfold(10 fn(n) = if n == 0 then None else Some([n n // 2])))
print(["1" "x" "3"] |> filter_map(fn(t) = if is_digit(t) then Some(int(t)) else None))
```

```text
dict("and" => 2 "bird" => 1 "cat" => 1 "dog" => 1 "the" => 3) [["the" 3] ["and" 2]]
[3 2 1] ["bird" "the"] Some(7)
[[1 2] [1 3] [2 3]] [[1 "a"] [1 "b"] [2 "a"] [2 "b"]]
[[1 1] [2] [3 3]] [[1] [2 3 4]] [2 3 1] [[1 2] ["a" "b"]]
[1 2 4 8 16 32] [10 5 2 1]
[1 3]
```

```rythme
data = {user: {name: "Ada" langs: ["fr" "en"]}}
print(dig(data ["user" "langs" 1]) dig(data ["user" "age"]))
counts = fold(["a" "b" "a"] {} fn(c w) = update(c w 1 fn(n) = n + 1))
print(counts merge_with(counts {a: 10 c: 1} fn(x y) = x + y) invert(counts))
print(select_keys({a: 1 b: 2} ["a"]) map_keys({a: 1} upper))
print(all_ok(map(["1" "2"] parse_int)) all_ok(map(["1" "x"] parse_int)) unwrap_or_else(None fn() = 0))
d = {year: 2024 month: 1 day: 31}
print(add_months(d 1) day_of_year(d) format_date(d "%A %d %B %Y") parse_date("29/02/2024" "%d/%m/%Y"))
print(base64_encode("Hi!") url_encode("a b&c") url_decode("caf%C3%A9"))
```

```text
Some("en") None
{a: 2 b: 1} {a: 12 b: 1 c: 1} dict(1 => "b" 2 => "a")
{a: 1} {A: 1}
Ok([1 2]) Err("\"x\" is not a whole number") 0
{year: 2024 month: 2 day: 29} 31 Wednesday 31 January 2024 Ok({year: 2024 month: 2 day: 29})
SGkh a%20b%26c Ok("café")
```

**What JavaScript has too.** Functions that JavaScript developers reach for
in `Math`, `Array`, `URL`, `URLSearchParams` and `crypto`, added after 1.0
([`javascript.md`](javascript.md) goes through its whole standard library,
and `rythme help javascript` sums it up):

- numbers: `cbrt` (negative numbers too), `hypot(x y)` (without
  overflow), `sinh`, `cosh`, `asinh`, `acosh` and `atanh` (outside their
  domain, E023 like `asin`);
- lists: `find_last` and `find_last_index` (Options, like `find` and
  `find_index`);
- time: `sleep(seconds)` waits, then the program goes on;
- the web: `parse_url(text)` gives `Ok({scheme, user, password, host, port,
  path, query, fragment})` (texts as written, empty when absent, and `port`
  an Option) or `Err(message)`; `parse_query(text)` reads a query into a dict
  of decoded texts and never fails; `format_query(x)` writes a record or a
  dict as a query, a list giving its name once for each element;
  `sha256(text)` is the digest in hexadecimal, and `uuid()` a random
  identifier (version 4) made from the numbers of `random`, so that
  `random_seed` makes it repeatable: it is not for secrets.

```rythme
print(cbrt(-27) hypot(3 4) round(atanh(0.5) 6) find_last([1 4 6 7] is_even) find_last_index([1 4 6 7] is_even))
match parse_url("https://example.com/search?q=caf%C3%A9&page=2#results")
  Ok(u) -> print(u.host u.port u.path parse_query(u.query) u.fragment)
  Err(e) -> print(e)
end
print(format_query({q: "café" page: 3}) slice(sha256("") 0 8) len(uuid()))
```

```text
-3.0 5.0 0.549306 Some(6) Some(2)
example.com None /search dict("page" => "2" "q" => "café") results
q=caf%C3%A9&page=3 e3b0c442 36
```

**Windows: drawings, games and applications.** A program with a window is
written like any other, with values and functions, in the style of Elm: a
first state, a function that gives the next state for each event, and a
function that gives what to show. Name it `step` (or anything but `update`,
the function of dictionaries). `rythme help window` sums it up, and
[`examples/window/`](../examples/window) holds a game and an application.

- `play(settings init step draw)` opens a window and shows `draw(state)`, a
  list of shapes (lists of shapes may be nested; the last ones are drawn on
  top), at each frame. `step(state event)` gets `{tick: seconds keys: [...]}`
  at each frame (with the keys held down), `{key: "a"}` or `{key: :left}`
  when a key is pressed, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`
  and `{move: {x y}}`. The settings are `{width height title fps background}`
  (640 × 480 and 60 frames per second if not given).
- `app(settings init step view)` opens a desktop application: `view(state)`
  gives its widgets, laid out and drawn by Rythme: `label(text)`,
  `button(text message)`, `text_field(value on_change on_enter)` (the message
  `on_change(new text)` at each key, often a constructor), `checkbox(text
  checked message)`, `list_box(items selected on_select)` (the message
  `on_select(position)`), `row(widgets)` and `column(widgets)` (a list of
  widgets is a column too). A click on a widget, or a key in the text field
  that has the keyboard (Tab goes to the next one), sends its message to
  `step`.
- Both end with `Ok(last state)` when the window is closed or when `step`
  gives `:quit`, and with `Err(message)` when no window can be opened (no
  screen, `--sandbox`, the playground, or a build without the Cargo feature
  `window`).
- Shapes are records, made by `rect(x y width height color)`, `circle(x y
  radius color)`, `line(x1 y1 x2 y2 color)`, `polygon(points color)` and
  `text_at(x y text color size)` (a font of 8 × 8 pixels built into Rythme,
  scaled; accents of the Latin languages included). `{..shape fill: false
  thickness: 3}` draws an outline. A color is a name (`:red`, `:light_blue`,
  `:transparent`...: a wrong one gives the list), a text
  `"#ff8800"` or `"#ff880080"`, or a record `{r g b}`, with `a` for the
  opacity.
- Without a window: with `events: [...]` in the settings (`:tick` for one
  frame), `play` and `app` replay these events and give `Ok(last state)`,
  which is how a test checks a game or an application.
  `render(width height picture)` draws shapes, or widgets, into an image
  `{width height pixels checksum}`; `pixel(image x y)` gives the color of a
  pixel, `save_png(image path)` writes a PNG file, and
  `RYTHME_SCREENSHOT=frame.png rythme game.ry` writes the first frame of
  `play` or `app` without opening a window.
- These functions came after 1.0, with common words: a program may give
  their names (`label`, `row`, `line`, `play`...) to something of its own
  without a warning, and its definition wins.

![Pong, the example examples/window/pong.ry](images/pong.png)
![A to-do list, the example examples/window/todo.ry](images/todo.png)

A test of an application and of a game, and a picture checked pixel by
pixel:

```rythme
type Msg = More | Less
fn step(n message) = match message
  More -> n + 1
  Less -> n - 1
end
fn view(n) = [label("Count: {n}") row([button("+" More) button("-" Less)])]
# The buttons of the row are at y = 50 to 82; `+` from x = 16 to 60, `-` from 70.
print(app({events: [{click: {x: 20 y: 60}} {click: {x: 20 y: 60}} {click: {x: 80 y: 60}}]} 0 step view))
fn fall(ball event) = match event
  {key: :escape} -> :quit
  {tick} -> {..ball y: ball.y + 100 * tick}
  _ -> ball
end
fn draw(ball) = [rect(0 0 200 200 :navy) circle(100 ball.y 10 :yellow)]
print(play({width: 200 height: 200 events: [{tick: 0.5} :tick {key: :escape} :tick]} {y: 0.0} fall draw))
image = render(200 200 draw({y: 50}))
print(pixel(image 100 50) pixel(image 5 5) len(image.pixels))
```

```text
Ok(1)
Ok({y: 51.666666666666664})
Some("#fdd835") Some("#000080") 40000
```

**Names removed in Rythme 2.0.** Until Rythme 1.2, some functions had a
second name, the one Ruby or REBOL gives them (`upcase` for `upper`, `probe`
for `debug`). Rythme 2.0 keeps one name for each function: a program that
still uses one of these names gets an error that names the function to use
(E003, or E010 after a value), and `rythme fix` writes it everywhere,
safely, since each one was exactly that function. A program may give these
names to its own things, like any other name. `rythme help ruby` and
`rythme help rebol` show the rest of what is the same and what is written
differently.

| Ruby name | Write | Ruby name | Write |
|---|---|---|---|
| `puts` | `print` | `clamp` | `constrain` |
| `to_s` | `text` | `swapcase` | `swap_case` |
| `to_i` | `int` | `ljust` | `pad_right` |
| `to_f` | `float` | `rjust` | `pad_left` |
| `even?` | `is_even` | `ord` | `char_code` |
| `odd?` | `is_odd` | `chr` | `char` |
| `length` | `len` | `delete_prefix` | `remove_prefix` |
| `size` | `len` | `delete_suffix` | `remove_suffix` |
| `upcase` | `upper` | `rindex` | `last_index_of` |
| `downcase` | `lower` | `positive?` | `x > 0` |
| `strip` | `trim` | `negative?` | `x < 0` |
| `include?` | `contains` | `zero?` | `x == 0` |
| `start_with?` | `starts_with` | `nan?` | `is_nan` |
| `end_with?` | `ends_with` | `finite?` | `is_finite` |
| `select` | `filter` | `detect` | `find` |
| `reduce` | `fold` | `collect` | `map` |
| `inject` | `fold` | `rotate` | `rotate_by` |
| `uniq` | `unique` | `combination` | `combinations` |
| `each_slice` | `chunks` | `permutation` | `permutations` |
| `each_cons` | `windows` | `transform_values` | `map_values` |
| `any?` | `any` | `transform_keys` | `map_keys` |
| `all?` | `all` | `each_pair` | `each` |
| `empty?` | `is_empty` | `to_h` | `dict` |
| `key?` | `contains` | `subset?` | `is_subset` |
| `lstrip` | `trim_start` | `disjoint?` | `is_disjoint` |
| `rstrip` | `trim_end` | `warn` | `print_error` |
| `casecmp?` | `equals_ignore_case` |  |  |

| REBOL name | Write | REBOL name | Write |
|---|---|---|---|
| `probe` | `debug` | `none?` | `is_none` |
| `found?` | `is_some` | `write` | `write_file` |
| `form` | `text` | `exists?` | `file_exists` |
| `mold` | `inspect` | `info?` | `file_info` |
| `rejoin` | `join` | `delete` | `delete_file` |
| `length?` | `len` | `make_dir` | `create_folder` |
| `uppercase` | `upper` | `enbase` | `base64_encode` |
| `lowercase` | `lower` | `debase` | `base64_decode` |
| `foreach` | `each` | `dehex` | `url_decode` |
| `map_each` | `map` | `wait` | `sleep` |
| `remove_each` | `reject` | `quit` | `exit` |

Functions that did what another way already does were removed too (`rythme fix`
writes the new code when the shape of the call makes it exact):

| Removed | Write |
|---|---|
| `each_with_index` | `for [i x] in enumerate(xs) do ... end` |
| `has` | `contains` |
| `rest` | `drop(xs 1)` |
| `is_positive` | `x > 0` |
| `is_negative` | `x < 0` |
| `is_zero` | `x == 0` |
| `sort_desc` | `reverse(sort(xs))` |
| `count_by` | `tally(map(xs f))` |
| `std_dev` | `stats(xs).std_dev` |

Ruby code also changes its shape: a method call becomes a call or a step of
`|>` ([3.6](#36-pipes-)), and a block an anonymous function given inside
the parentheses ([3.14](#314-functions-given-to-calls)):
`words.uniq.size` is `words |> unique |> len`, and
`words.select { |w| w.size > 3 }` is `filter(words fn(w) = len(w) > 3)`.

```rythme
fruits = ["pear" "fig" "banana" "fig"]
print(fruits |> unique |> len)
print(filter(fruits fn(w) = len(w) > 3) reject(fruits fn(w) = contains(w "a")))
print(first(fruits 2) last(fruits 1) count(fruits) sum(fruits fn(w) = len(w)))
print(fold([1 2 3] 0 fn(acc x) = acc + x) sort_by([3 1 2] fn(x) = -x))
```

```text
3
["pear" "banana"] ["fig" "fig"]
["pear" "fig"] ["fig"] 4 16
6 [3 2 1]
```

```rythme
numbers = [3 1 4 1 5 9 2 6]
print(map(numbers fn(x) = x * 2))
print(filter(numbers is_even) fold(numbers 0 fn(acc x) = acc + x) sum(numbers))
print(sort(numbers) unique(numbers) sort_by(["pear" "fig" "banana"] len))
print(first(numbers) last([]) get([3 1 4] -1) take(numbers 3) drop(numbers 6))
print(find(numbers fn(x) = x > 4) any(numbers fn(x) = x > 8) count(numbers is_odd))
print(zip([1 2] ["a" "b"]) enumerate(["x" "y"]) group_by(["ant" "bee" "ape"] fn(w) = w[0]))
print(split("a,b,c" ",") join(["a" "b"] "-") upper("été") replace("2024" "4" "5"))
print(len("été") chars("hé") trim("  hi  ") contains("hello" "ell") starts_with("rythme" "ry"))
print(parse_int("42") parse_int("4x") int("42") float("2.5") text(3.0))
print(abs(-3) min(3 1 2) max([4 8]) round(3.14159 2) floor(2.7) sqrt(16) 2 |> pow(10))
print(keys({a: 1 b: 2}) put({a: 1} "b" 2) remove({a: 1 b: 2} "a") contains({a: 1} "a"))
print(unwrap_or(get([] 0) "default") map(Some(2) fn(x) = x + 1) is_ok(Err("no")))
```

```text
[6 2 8 2 10 18 4 12]
[4 2 6] 31 31
[1 1 2 3 4 5 6 9] [3 1 4 5 9 2 6] ["fig" "pear" "banana"]
Some(3) None Some(4) [3 1 4] [2 6]
Some(5) true 5
[[1 "a"] [2 "b"]] [[0 "x"] [1 "y"]] {a: ["ant" "ape"] b: ["bee"]}
["a" "b" "c"] a-b ÉTÉ 2025
3 ["h" "é"] hi true true
Ok(42) Err("\"4x\" is not a whole number") 42 2.5 3.0
3 1 8 3.14 2 4.0 1024
["a" "b"] {a: 1 b: 2} {b: 2} true
default Some(3) false
```

```rythme
print(gcd(12 18) lcm(4 6) atan(-1 1) text(3.14159 2) text(5 2))
print(capitalize("élise") pad_left("7" 3 "0") pad_right("ab" 4 ".") char_code("A") char(66))
print(is_digit("42") is_letter("été") is_space(" \n") take_while("42 cm" is_digit))
print(scan([1 2 3] 0 fn(total x) = total + x) set_at([1 2 3] 0 9) insert_at([1 2] 1 7) remove_at([1 2 3] -1))
print(drop_while([1 3 4 5] is_odd) 0..10 |> step_by(5) chunks([1 2 3 4 5] 2) windows([1 2 3] 2))
people = [{name: "Ada" age: 36} {name: "Alan" age: 41}]
print(min_by(["ccc" "a" "bb"] len) max_by(people fn(p) = p.age).name)
print(from_entries([["a" 1] ["b" 2]]) map_values({a: 1 b: 2} fn(x) = x * 10))
print(parse_int("42") |> and_then(fn(n) = if n > 0 then Ok(n) else Err("not positive")))
print(ok_or(None "missing") map_err(Err("not found") fn(e) = "config: {e}"))
print(parse_json("[1, 2.5, null, \{\"ok\": true\}]") to_json({name: "Ada" tags: ["x"] age: None}))
```

```text
6 12 -0.7853981633974483 3.14 5.00
Élise 007 ab.. 65 B
true true true 42
[1 3 6] [9 2 3] [1 7 2] [1 2]
[4 5] [0 5 10] [[1 2] [3 4] [5]] [[1 2] [2 3]]
a Alan
{a: 1 b: 2} {a: 10 b: 20}
Ok(42)
Err("missing") Err("config: not found")
Ok([1 2.5 None {ok: true}]) {"name": "Ada", "tags": ["x"], "age": null}
```

A name from another language and a value of the wrong kind get a hint, here
before the program runs:

```rythme
word = "hello"
print(charCodeAt(word[0]))
print(map(word upper))
```

```text
error[E003]: unknown name `charCodeAt`
 --> 62-hints.ry:2:7
  |
2 | print(charCodeAt(word[0]))
  |       ^^^^^^^^^^ not defined
  |
  = help: in Rythme, this is called `char_code`
  = more about this error: `rythme explain E003`

error[E005]: `map` expects a list, a set, an Option or a Result as argument 1, but got a value of type Text
 --> 62-hints.ry:3:11
  |
3 | print(map(word upper))
  |           ^^^^ wrong kind of value
  |
  = help: usage: `map(list f)`
  = help: a text is not a list: `chars(text)` gives the list of its characters
  = more about this error: `rythme explain E005`
```

```rythme
fn save_and_read(path)
  write_file(path "line 1\nline 2")?
  content = read_file(path)?
  Ok(lines(content))
end
print(save_and_read("notes.txt"))
print(read_file("missing.txt"))
print(file_exists("notes.txt") args())
```

`rythme 61-files.ry Ada 36`:

```text
Ok(["line 1" "line 2"])
Err("file not found: missing.txt")
true ["Ada" "36"]
```

```rythme
fn backup(name)
  create_folder(join_path(["backup" "2024"]))?
  write_file(join_path(["backup" "2024" name]) "saved")?
  list_folder("backup/2024")
end
print(backup("notes.txt"))
print(file_info("backup/2024/notes.txt") file_info("backup"))
print(delete_file("backup/2024/notes.txt") delete_file("backup"))
print(split_path("C:\\Users\\ada\\notes.txt") split_path("/home/ada/") |> join_path)
print(options(["--dry-run" "--name=Ada" "notes.txt"]))
print(options(["-abc"]))
print(input_lines())
```

```text
Ok(["notes.txt"])
Ok({is_folder: false size: 5}) Ok({is_folder: true size: 0})
Ok(()) Err("backup is a folder: `delete_file` deletes only files, never folders")
["C:\\" "Users" "ada" "notes.txt"] /home/ada
Ok({args: ["notes.txt"] dry_run: true name: "Ada"})
Err("`-abc` is not an option that Rythme understands: write `--abc` for a long name, or `-a -b` for several one-letter options")
Ok([])
```

```rythme
launch = unwrap(parse_date("2024-02-28T22:30:00+01:00"))
print(launch)
print(add_days(launch 1) |> format_date add_seconds(launch 5400) |> format_date)
print(days_between({year: 2024 month: 1 day: 1} {year: 2025 month: 1 day: 1}) days_in_month(2023 2) is_leap_year(1900))
print(day_of_week({year: 2024 month: 2 day: 29}) seconds_between(launch {year: 2024 month: 2 day: 28 hour: 21 minute: 30 offset: 0}))
print(parse_date("2023-02-29"))
```

```text
{year: 2024 month: 2 day: 28 hour: 22 minute: 30 second: 0 offset: 60}
2024-02-29T22:30:00+01:00 2024-02-29T00:00:00+01:00
366 28 false
4 0
Err("\"2023-02-29\" is not a valid date: the day must go from 1 to 28 in February 2023, not 29 (2023 is not a leap year)")
```

A date that does not exist is explained:

```rythme
deadline = {year: 2023 month: 2 day: 29}
print(add_days(deadline 7))
```

```text
error[E023]: `add_days` needs a valid date: the day must go from 1 to 28 in February 2023, not 29 (2023 is not a leap year)
 --> 65-dates.ry:2:7
  |
2 | print(add_days(deadline 7))
  |       ^^^^^^^^^^^^^^^^^^^^ not a valid date
  |
  = help: a date is a record like `{year: 2024 month: 2 day: 29}`, with `hour`, `minute`, `second` and `offset` (minutes ahead of UTC) if needed
  = more about this error: `rythme explain E023`
```

Searching and cutting with regexes, and numbers written for people:

```rythme
journal = "2024-02-29 ERROR disk full\n2024-03-01 INFO ok\n2024-03-02 ERROR fan"
errors = lines(journal) |> filter(fn(line) = matches(line ".* ERROR .*"))
print(errors |> map(fn(line) = unwrap(find_first(line "[0-9-]+"))))
print(find_all("3 cats, 12 dogs and 1 fish" "\\d+") split_by("a, b;c" "[,;] *"))
print(captures("v2.14" "v(\\d+)\\.(\\d+)") named_captures("2024-02" "(?<year>\\d+)-(?<month>\\d+)"))
print(replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1") replace_all("hello world" "\\b\\w" upper))
print(matches("AB-12" "[A-Z]\{2\}-[0-9]+") matches("ab-12" "(?i)[A-Z]\{2\}-[0-9]+") find_all("x<b>y</b>" "<.+?>"))
print(format_number(1234567.891 2) format_number(1234567.891 2 "fr") format_number(-42000) pad_left(format_number(3.5 2) 8))
print(words("Hello, world! It's well-known.") trim_start("  hi  ") trim_end("  hi  ") equals_ignore_case("Été" "ÉTÉ"))
```

```text
["2024-02-29" "2024-03-02"]
["3" "12" "1"] ["a" "b" "c"]
Some(["v2.14" "2" "14"]) Some({year: "2024" month: "02"})
2024-02-29 Hello World
true true ["<b>" "</b>"]
1,234,567.89 1 234 567,89 -42,000     3.50
["Hello" "world" "It's" "well-known"] hi     hi true
```

A mistake in a regex written in the code is shown before running:

```rythme
code = "AB-12"
print(matches(code "[A-Z]+-([0-9]+"))
```

```text
error[E026]: invalid regex: this `(` is never closed
 --> 67-regex.ry:2:28
  |
2 | print(matches(code "[A-Z]+-([0-9]+"))
  |                            ^ opened here
  |
  = help: add a `)` where the group ends; for the sign `(` itself, write `[(]`
  = more about this error: `rythme explain E026`
```

When there is nothing more to read (the keyboard input was closed with
Ctrl-D, or the text sent to the program has ended; here, the input is
empty), `input` stops the program with E017, so that a program that asks
again and again cannot run forever:

```rythme
print("Your name?")
name = input()
print("Hello, {name}!")
```

```text
Your name?
error[E017]: `input` found the end of the input
 --> 63-input.ry:2:8
  |
2 | name = input()
  |        ^^^^^^^ no more lines to read
  |
  = note: the keyboard input was closed (Ctrl-D), or the text sent to the program has ended
  = help: to read every line until the end, use `input_lines()`: it gives `Ok(list of lines)`
  = more about this error: `rythme explain E017`
```

---

## 7. Tools

### 7.1 The command line

```text
rythme [--lang en|fr|es|de|pt|zh|it|ja] [--no-color] [COMMAND] [ARGUMENTS...]
```

| Command | Aliases | What it does |
|---------|---------|--------------|
| *(none)* | `repl` | the interactive mode (see [7.2](#72-the-interactive-mode-repl)) |
| `FILE [ARGS...]` | `run [--seed N] [--watch] FILE [ARGS...]`, `lancer` | checks then runs the program; `ARGS` are given to `args()`; with `--seed N` (a whole number, before the file), `random` and `shuffle` draw the same values on every run, as after `random_seed(N)`; with `--watch`, it runs again at each change (see below). Without a file, in a project: its program (see [7.7](#77-projects-and-packages)), and so for `test`, `check`, `fmt` and `doc` |
| `check FILE...` | `verifier`, `vérifier` | checks each program without running it (see [5.5](#55-the-check-before-running)) |
| `verify [--format json] FILE...` | `prouver` | says which promises are proved (see [7.13](#713-what-is-proved-rythme-verify)) |
| `profile [--seed N] [--sandbox] [--format json] FILE [ARGS...]` | `profiler` | runs the program, then says where its time went (see [7.14](#714-where-the-time-goes-rythme-profile)) |
| `bench [--runs N] [--native] [--against OLD.json] [--format json] [FILE...] [-- ARGS...]` | `mesurer` | measures how long programs take, and compares them (see [7.16](#716-how-long-programs-take-rythme-bench)) |
| `test PATH... [--filter TEXT] [--seed N] [--watch] [-- ARGS...]` | `tester` | runs the tests of files and folders (see [4.8](#48-tests)) |
| `fmt [--check] FILE...` | `format`, `formater` | gives the code its official layout; also a folder, or `-` for the standard input (see [7.4](#74-the-formatter-rythme-fmt)) |
| `doc [--html] [--out FILE] FILE...` | `documenter` | writes the documentation of files or folders, in Markdown or as a web page (see [7.6](#76-documentation-rythme-doc)) |
| `new NAME` | `nouveau` | creates the folder of a new project (see [7.7](#77-projects-and-packages)) |
| `install` | `installer` | downloads the dependencies of the project and writes `rythme.lock` (see [7.7](#77-projects-and-packages)) |
| `search [WORDS...]` | `chercher`, `rechercher` | finds packages on the registry (see [7.11](#711-packages-and-the-registry)) |
| `info NAME` | `infos` | what the registry says of a package (see [7.11](#711-packages-and-the-registry)) |
| `add NAME[@RANGE]...` | `ajouter` | adds packages of the registry to `rythme.toml`, then installs them (see [7.11](#711-packages-and-the-registry)) |
| `update [NAME...]` | `mettre-a-jour` | the newest version in the range of each dependency, in `rythme.lock` (see [7.11](#711-packages-and-the-registry)) |
| `publish [--dry-run] [--verify FILE...]` | `publier` | checks a package, then sends it to the registry; `--dry-run` only shows what it sends (see [7.11](#711-packages-and-the-registry)) |
| `yank NAME@VERSION [--undo]` | `retirer` | withdraws a version from the registry, or brings it back (see [7.11](#711-packages-and-the-registry)) |
| `audit` | `controler` | checks that the packages installed are those that their authors signed (see [7.11](#711-packages-and-the-registry)) |
| `login`, `logout` | | keeps the API token of the registry, read from the standard input, or forgets it (see [7.11](#711-packages-and-the-registry)) |
| `build [FILE] [-o OUTPUT] [--for SYSTEM]` | `construire` | makes one executable that runs the program on a computer without Rythme (see [7.12](#712-one-program-to-give-away-rythme-build)) |
| `targets` | `cibles` | the systems for which `build` makes programs, and what to write for each (see [7.12](#712-one-program-to-give-away-rythme-build)) |
| `exercise [list \| start NAME \| check FILE]` | `exercises`, `exercice`, `exercices` | the built-in exercises (see below) |
| `steps FILE [EXPRESSION] [--max N] [--width N]` | `etapes`, `étapes` | shows the evaluation step by step (see [7.8](#78-step-by-step-rythme-steps)) |
| `-e CODE [ARGS...]` | `eval CODE [ARGS...]` | runs the code given as an argument, and shows the value of its last expression unless it is `()`; `ARGS` are given to `args()` |
| `debug FILE [ARGS...]` | `deboguer`, `déboguer` | runs the program under the debugger: breakpoints, line by line, values (see [7.9](#79-the-debugger-rythme-debug)) |
| `fix [--dry-run] [--all] [--format json] FILE...` | `corriger` | applies the safe fixes of the problems found, until none is left (see [7.10](#710-rythme-and-ai-assistants)) |
| `mcp` | | the Model Context Protocol server, started by an AI assistant (see [7.10](#710-rythme-and-ai-assistants)) |
| `lsp` | | the language server, started by an editor (see [7.5](#75-editors-and-the-language-server)) |
| `dap` | | the debugger for editors, with the Debug Adapter Protocol (see [7.9](#79-the-debugger-rythme-debug)) |
| `help [NAME] [--all]` | `aide`, `--help`, `-h` | a short help for a newcomer (the commands and topics to start with), with `--all` every command and topic, or the help of a topic, a built-in function or an error code |
| `explain [CODE]` | `expliquer` | the explanation of an error or warning code; without a code, the list of codes |
| `learn [LESSON]` | `apprendre`, `tutorial`, `tutoriel` | the course, 14 short lessons: each one shows a few lines, then asks for a few more, runs them and corrects them at once (`rythme learn 5` starts at lesson 5); without a terminal, it prints the lessons with their answers |
| `version` | `--version`, `-V` | prints `rythme 5.10.0` |
| `version --verbose` | | also the system, the languages, the numbers of built-in functions and of codes, and the version of the JSON output |
| `completions SHELL` | | a completion script for `bash`, `zsh`, `fish` or `powershell` (see below) |
| `man` | | the manual page of the command, in roff: `rythme man > rythme.1` |
| `upgrade` | | which command installs the latest version, guessed from where Rythme is installed (nothing is downloaded) |

**Help, completions and the manual page.** Every command answers `--help`
(or `-h`) with its usage, its options and its exit codes, in the language of
the messages: `rythme test --help`. For `run`, `steps`, `debug` and `-e`,
`--help` counts only before the file: after it, the words are the
program's. `rythme run -` (or `rythme -`) runs the program read from the
standard input, which `input` then finds at its end (also with `--format
json`). `rythme check FOLDER`
checks every `.ry` file of a folder and of its subfolders (hidden ones
excepted), like `rythme fmt`. `rythme completions bash` (or `zsh`, `fish`,
`powershell`) writes a script that completes the commands, their options,
the topics of `rythme help`, the codes of `rythme explain`, the languages of
`--lang` and the `.ry` files; install it once:

```text
rythme completions bash > ~/.local/share/bash-completion/completions/rythme
rythme completions zsh > "${fpath[1]}/_rythme"
rythme completions fish > ~/.config/fish/completions/rythme.fish
rythme completions powershell >> $PROFILE
rythme man > ~/.local/share/man/man1/rythme.1
```

**Running again at each change.** `rythme run --watch game.ry` runs the
program, then runs it again each time a `.ry` file that it uses changes: save
the file in your editor, and look at the result. A line between two runs names
the file that changed. A program still running (a server, a window) is stopped
first. The files are looked at twice a second; Ctrl+C stops. It needs a file,
not `-`, and cannot be used with `--format json`. `rythme test --watch` does the
same for the tests ([4.8](#48-tests)).

**For programs and AI assistants.** `check`, `run`, `test`, `fix`,
`explain`, `help`, `search` and `info` accept `--format json`: one JSON document instead of
the messages for people; `run` and `test` accept `--sandbox`; `rythme help
llms` prints the whole language in one text (see
[7.10](#710-rythme-and-ai-assistants)).

**Finding the file.** A first argument that is not a command is taken as a
file when it ends with `.ry` or names an existing file; if `name` does not
exist but `name.ry` does, `name.ry` is used. A file that does not end with
`.ry` runs after a warning. A missing file is E017, and so is a folder (the
message names files inside it) or a file that is not text in UTF-8. Anything
else is an unknown command, with a suggestion.

**Options.** `--lang` and `--no-color` come before the command or after it
(`rythme help start --lang fr`), but before the file of a program that runs:
anything after its name goes to the program (for `rythme test`, what
comes after `--`). `--lang` accepts any value
that starts with the code of a language, `en`, `fr`, `es`, `de`, `pt`, `zh`, `it` or `ja`
(`--lang es`, `--lang=en`, `--lang pt_BR`); another value, or `--lang` without
a value, is reported, with exit code 2.

**Languages of the messages.** Every message, help topic, explanation of a
code and page of `rythme learn` exists in English, French, Spanish
(`--lang es`), German (`--lang de`), Brazilian Portuguese (`--lang pt`),
simplified Chinese (`--lang zh`), Italian (`--lang it`) and Japanese (`--lang ja`); the keywords, the names of the built-in functions and the
commands stay the same in every language. The files written by `rythme new`
and the exercises of `rythme exercise` follow the language too. The texts of other languages are kept in
catalogs (`macros/i18n/`); CONTRIBUTING.md explains how to add one. In
Chinese, Italian and Japanese, the code in the help stays as written in English (only its comments
are translated), and the `^` under a mistake stay aligned: Chinese and Japanese characters
take two columns of the terminal, in the code as in the messages.

**Exercises.** `rythme exercise` (or `rythme exercise list`) lists the 36
graded exercises built into the program (the files of
[`docs/exercises/`](exercises/README.md)). `start NAME` writes the exercise
named by its number (`7`) or its file name (`07-recursion`, `recursion`) into
the current folder, in the language of the messages (each language names
the files in its own words, like `07-rekursion` in German: any of these
names finds the exercise); it never replaces an
existing file (exit code 1). `check FILE` runs the tests of the file like
`rythme test`, then explains what to do next; `FILE` may also be the number
of an exercise started in the current folder. Its exit code is 0 when every
test passes and the tests of the exercise were not changed, 1 otherwise. An
unknown action or exercise is exit code 2.

**Help topics.** `rythme help TOPIC` accepts `start`, `essentials`, `syntax`, `functions`,
`lists`, `text`, `records`, `dicts`, `types`, `match`, `errors`, `functional`,
`tests`, `exercises`, `modules`, `system`, `other_languages`, `projects`,
`packages`, `dates`, `regex`, `csv`, `random`, `ml`, `server`, `terminal`,
`window`, `repl`, `fmt`, `doc`, `steps`, `debug`, `editors`, `python`,
`javascript`, `ruby`, `rebol` and `builtins`, everyday
words (`loop`, `file`, `json`, `number`, `scope`...), and French or
alternative names: `syntaxe`, `fonctions`, `listes`, `texte`,
`enregistrements`, `motifs`, `erreurs`, `fonctionnel`, `boucles`,
`exercices`, `fichiers`, `système`, `dossiers`, `chemins`, `projets`,
`paquets`, `interactif`, `formater`, `documentation`, `etapes`, `lsp`,
`vscode`, `éditeurs`, `blocs`, `symboles`, `bibliothèque`..., Spanish
names: `sintaxis`, `funciones`, `listas`, `registros`, `tipos`, `patrones`,
`errores`, `pruebas`, `ejercicios`, `proyectos`, `fechas`, `pasos`..., German
names: `funktionen`, `listen`, `typen`, `muster`, `fehler`, `übungen`,
`projekte`, `datum`, `schritte`..., Portuguese names: `sintaxe`, `funções`,
`listas`, `tipos`, `padrões`, `erros`, `testes`, `exercícios`, `projetos`,
`datas`, `passos`..., Chinese names: `语法`, `函数`, `列表`, `文本`,
`记录`, `字典`, `类型`, `模式`, `错误`, `测试`, `练习`, `项目`, `日期`..., Italian
names: `sintassi`, `funzioni`, `liste`, `testo`, `tipi`, `errori`, `esercizi`,
`progetti`, `pacchetti`, `passi`..., and Japanese names: `構文`, `関数`,
`リスト`, `テキスト`, `型`, `エラー`, `テスト`, `練習問題`, `プロジェクト`, `日付`...

**Exit codes.**

| Code | Meaning |
|------|---------|
| 0 | success; `check` without errors (warnings allowed); all tests passed or no tests; `fmt --check` with every file already formatted |
| 1 | an error in the program (syntax, check or while running), a failed test, a file not found, or files to format for `fmt --check` |
| 2 | a wrong use of the command: unknown command or option, missing file name, unknown language, help topic or error code |
| 0 to 255 | the code given to `exit(code)` by the program |
| 101 | an internal error of Rythme (a bug, to be reported) |

**Environment.**

- `RYTHME_LANG`: the language of the messages (`en...`, `fr...`, `es...`,
  `de...`, `pt...` or `zh...`). Without it, the first non-empty variable among
  `LC_ALL`, `LC_MESSAGES`, `LANG` and `LANGUAGE` decides: the language whose
  code starts it (`LANG=es_ES.UTF-8`, `LANG=de_DE.UTF-8`, `LANG=pt_BR.UTF-8`,
  `LANG=zh_CN.UTF-8`), English otherwise.
  `--lang` takes precedence over all of them.
- `NO_COLOR`: when it is set (to any value), messages have no colors;
  `--no-color` does the same. Colors are used only when the error output is a
  terminal (on Windows, only in terminals known to support them).
- `RYTHME_SANDBOX=1`: every command runs programs in the sandbox, as with
  `--sandbox` (see [7.10](#710-rythme-and-ai-assistants)).
- `HOME` (`USERPROFILE` on Windows): where the REPL keeps its history, and
  where `rythme install` keeps packages (`~/.rythme/packages`).
- `RYTHME_HOME`: another folder for the packages (`RYTHME_HOME/packages`),
  the API tokens of `rythme login` (`RYTHME_HOME/credentials.toml`), the
  copy of a package index (`RYTHME_HOME/index`) and the compiler of
  `rythme build --native` (`RYTHME_HOME/native`).
- `RYTHME_NATIVE`: the path of another compiler for `rythme build --native`
  (see [7.12](#712-one-program-to-give-away-rythme-build)).
- `RYTHME_REGISTRY`: the registry of packages, `https://...` (see
  [7.11](#711-packages-and-the-registry)); `registry = "..."` in `rythme.toml` wins over it.
- `RYTHME_TOKEN`: the API token of the registry, instead of the one of
  `rythme login`.
- `RYTHME_INDEX`: a package index instead of a registry, an address or a
  folder (see [7.11](#711-packages-and-the-registry)); `index = "..."` in `rythme.toml` wins over it,
  and `RYTHME_REGISTRY` over both.

**Outputs.** What the program prints (`print`, the prompt of `input`, the
results of `check`, `test` and `fmt`) goes to the standard output; error and
warning messages and `debug` go to the error output.

```text
$ rythme version
rythme 5.10.0
$ rythme -e '[1 2 3] |> map(fn(x) = x * x)'
[1 4 9]
$ rythme -e 'print("hello")'
hello
$ rythme -e 'print(args())' Ada 36
["Ada" "36"]
$ rythme chek 01.ry
unknown command or file `chek`
did you mean `rythme check`?
see `rythme help`
$ rythme help lenght
No help found for `lenght`.
in Rythme, this is called `len`
See the list of topics with `rythme help`.
$ rythme --lang ru hello.ry
unknown language `ru`: write `--lang` and one of en, fr, es, de, pt, zh, it, ja, like `rythme --lang fr hello.ry`
```

The last three exit with code 2 (the last one is written in the language of
the system).

### 7.2 The interactive mode (REPL)

`rythme` without arguments starts the interactive mode. The prompt is
`ry> `, and `..> ` while an input is not finished. Each input is checked and
run like a small file; the value of its last expression is shown in code form
(unless it is `()`). Definitions are kept from one input to the next.

Differences with a file:

- a function may be defined again, and a name may be given to something else
  (no E011 for these);
- a single `fn` with the same name and number of parameters as the function
  defined by the previous input adds a definition (a case) to it;
- the checker does not report forgotten cases of functions (W002);
- `use` paths and `:load` are relative to the current folder;
- a `use` typed again reads the file again if it has changed (or a file that
  it uses); if the new version has an error, the old one is kept.

An input that is not finished (an open bracket, a block without `end`, a text
not closed...) continues on the next line; two empty lines in a row run it
anyway, and at the end of the input (Ctrl-D) an input left unfinished is
checked, so that its error is shown. A line that starts with `|>` or with
`.name` continues the previous input, so a pipeline can be typed (or pasted)
step by step. Ctrl-C cancels
the current input, Ctrl-D leaves. Tab completes names, keywords and commands.
The history is kept in `~/.rythme_history`. Typing `help` (or `aide`) shows
the help of the REPL; `exit`, `quit` (or `quitter`) leaves.

| Command | Aliases | What it does |
|---------|---------|--------------|
| `:help` | `:h`, `:?`, `:aide` | the help of the REPL |
| `:quit` | `:q`, `:exit`, `:quitter` | leave |
| `:doc NAME` | | the documentation of a defined name, a built-in function or a topic |
| `:load FILE` | `:charger` | load (again) a file and run it (`.ry` is added if needed) |
| `:reset` | | forget everything |
| `:lang en\|fr\|es\|de\|pt\|zh` | `:langue` | change the language of the messages |
| `:learn` | `:apprendre` | the course |
| `:explain CODE` | `:expliquer` | explain an error code |
| `:names` | `:noms` | the names defined so far |
| `:steps EXPRESSION` | `:etapes`, `:étapes` | shows the evaluation of the expression step by step (see [7.8](#78-step-by-step-rythme-steps)) |

A session (the inputs are shown after the prompts):

```text
Rythme 5.10.0 — :help for help, :quit to leave
ry> 1 + 2
3
ry> name = "Ada"
ry> "Hello, {name}"
"Hello, Ada"
ry> name = "Grace"
ry> fn fib(0) = 0
ry> fn fib(1) = 1
(`fib` now has 2 definitions, tried in order; :reset to start again)
ry> fn fib(n) = fib(n - 1) + fib(n - 2)
(`fib` now has 3 definitions, tried in order; :reset to start again)
ry> fib(20)
6765
ry> fn greet(who)
..>   message = "Hello, {who}!"
..>   message
..> end
ry> greet(name)
"Hello, Grace!"
ry> [1 2 3]
[1 2 3]
ry> |> map(fn(x) = x * 10)
[10 20 30]
ry> :names
fib  greet  name
ry> :load geometry
geometry.ry runs once
geometry.ry loaded
ry> rectangle_area(2, 5)
10
ry> :reset
Everything was forgotten.
ry> fib(3)
error[E003]: unknown name `fib`
 --> <repl>:1:1
  |
1 | fib(3)
  | ^^^ not defined
  |
  = help: define it before using it: `fib = ...` or `fn fib(...) = ...`
  = more about this error: `rythme explain E003`
```

### 7.3 The web playground

The [website](https://maxlestage.github.io/Rythme/) has a playground that
runs the real interpreter, compiled to WebAssembly, in the browser: the same
language, the same messages and the same help, without installing anything.
It has buttons to run (also Ctrl+Enter), check and test (also
Ctrl+Shift+Enter) the code, a **Format** button (also Shift+Alt+F) that gives
the code the layout of `rythme fmt` (see [7.4](#74-the-formatter-rythme-fmt);
code with an error is left as it is, and the error is shown), a **Steps**
button that shows the evaluation step by step like `rythme steps` (see
[7.8](#78-step-by-step-rythme-steps)), a button to
stop a program that does not end, the choice between English and French, a
menu of examples, and a help panel (topics, search, and the explanation of an
error code by clicking on it).

Differences with the `rythme` command: files cannot be read or written, no
other program can be started and no web address read (`read_file`,
`write_file`, `run`, `http_get`... return `Err(...)`), `input()`
returns an empty text, `args()` is empty, `env(name)` is `None`, `exit(code)`
stops the program with error E021, and nested calls stop at 600 (tail calls
have no limit).

### 7.4 The formatter: `rythme fmt`

```text
rythme fmt [--check] FILE_OR_FOLDER...
rythme fmt [--check] -
```

`rythme fmt` gives code the official layout of Rythme, so that every program
looks the same. It changes only the layout (spaces, blank lines, line
breaks, `;`, the comma after the last element of a list written on several
lines), never what the program does: the result is read again, and must
give the same program with the same comments, otherwise the file is left as
it is.

- `rythme fmt hello.ry` rewrites the file (`hello` is enough when `hello.ry`
  exists, as with `rythme run`) and writes `formatted: hello.ry`. A folder
  stands for every `.ry` file in it and in its subfolders, hidden folders
  such as `.git` aside. Several files and folders may be given; a summary
  follows.
- `--check` changes nothing: it lists the files that need formatting and
  exits with code 1 if there are any, for continuous integration.
- `-` reads the code from the standard input and writes the result on the
  standard output.
- A file with a syntax error is left as it is, and the error is shown (exit
  code 1).
- `format` and `formater` are aliases of `fmt`, `--verifier` of `--check`.

The style, described by `rythme help fmt`: two spaces per level; spaces
around operators, `=`, `->` and `|>`, none inside brackets or around `..`; a
pipeline written on several lines has one step per line, and a type written
on several lines one variant per line; a list or a record written on several
lines ends with a comma; one statement per line, and `end` on its own line;
a blank line around a definition written on several lines, and never two
blank lines in a row; every comment is kept, and the comments at the end of
consecutive lines are aligned; an anonymous function written on one line
stays on one line (`xs |> map(fn(x) = x * 2)`), and on several lines its
statements are one level deeper than the line of `fn`. Where the language allows a choice, line
breaks are kept, and long lines are kept as written.

With `messy.ry`:

```rythme
type Shape = Circle(radius)|Rect(width,height)
fn area(s)=match s
    Circle(r)->pi*r*r
    Rect(w,h)->w*h
  end
prices=[12,5,30]
total=prices|>filter(fn(p)=p>10)
  |>sum
print( total ) ; print(area(Rect(2,3)))
```

`rythme fmt - < messy.ry` writes:

```text
type Shape = Circle(radius) | Rect(width height)

fn area(s) = match s
  Circle(r) -> pi * r * r
  Rect(w h) -> w * h
end

prices = [12 5 30]

total = prices
  |> filter(fn(p) = p > 10)
  |> sum

print(total)
print(area(Rect(2 3)))
```

In a folder that holds `messy.ry` and an already formatted `clean.ry`:

```text
$ rythme fmt --check .
needs formatting: ./messy.ry
✗ 1 file(s) to format, 1 already formatted; `rythme fmt` (without --check) formats them
$ rythme fmt .
formatted: ./messy.ry
1 file(s) formatted, 1 already formatted
$ rythme fmt --check .
✓ 2 file(s) already formatted
```

The first command exits with code 1, the others with code 0.

### 7.5 Editors and the language server

`rythme lsp` is a language server (the Language Server Protocol, on the
standard input and output): an editor starts it by itself and gets, for
`.ry` files, the problems as you type (every error and warning of
`rythme check`, those of the files given to `use` included), documentation
on hover (built-in functions with an example, keywords, your functions and
types with their `##` comments, the signature the checker infers for a
function, like `fn area(side: Int|Float) -> Int|Float`, the explanation of
an error code),
completion, the parameters of a call, go to definition, references, rename,
the outline of the file, quick fixes for typos, formatting like
`rythme fmt`, the types the checker is sure of next to the names (inlay
hints such as `names: List(Text)` or `half(x: Int|Float)`), colors that follow what each name is
(semantic tokens), *Run* and *Run test* above the code (code lenses), the
names of every file of the workspace, folding and growing the selection.
The messages are in the language of the editor, unless a
setting of the editor, `--lang` (`rythme --lang fr lsp`) or `RYTHME_LANG`
chooses it. Started by hand in a terminal, it says what it is for;
`rythme lsp --help` shows the same text as `rythme help editors`.

- **VS Code**: the extension in [`editors/vscode`](../editors/vscode) adds
  colors, indentation, snippets and the language server, with commands to
  run the file, run its tests or explain an error code, and the settings
  `rythme.path` (the program) and `rythme.language`.
- **Other editors** (Neovim, Helix, Zed, Emacs, Sublime Text, Kate...): any
  editor that speaks the Language Server Protocol can start `rythme lsp`;
  [`editors/README.md`](../editors/README.md) gives the configuration for
  each.

### 7.6 Documentation: `rythme doc`

```text
rythme doc [--html] [--out FILE] FILE_OR_FOLDER...
```

`rythme doc` writes the documentation of programs from their `##` comments
(see [1.2](#12-comments)), their types and the definitions of their
functions. Nothing is run.

- `rythme doc geometry.ry` writes Markdown on the standard output (`geometry`
  is enough when `geometry.ry` exists). A folder stands for every `.ry` file
  in it and in its subfolders, hidden folders aside; several files and
  folders may be given.
- A file is documented with the files it uses (`use geometry`, `use
  shapes/circle as circle`, `use "geometry.ry"`), each one once: the
  documentation of a program includes that of its modules.
- `--html` writes one web page instead, with the look of the website, light
  or dark like the system. It needs nothing else (no script, no other
  file): it can be opened from the disk or put on any web server.
- `--out FILE` (`-o`) writes to a file and says so; a name ending with
  `.html` gives the web page.
- `documenter` is an alias of `doc`; the titles (*Functions*, *Values*...)
  are in the language of the messages.
- A file that cannot be read, or that has a syntax error, is reported and
  left out; the others are documented, and the exit code is 1.

For each file come: its description, the `##` lines at its top when a blank
line separates them from what follows; the files it uses, as links (with
the name given by `as` when it is not the name of the file); its
types; its functions, with the first line of **every** definition
(patterns and `if` conditions included); its values (with their definition
when it fits on one line); and the names of its tests. Names starting with
`_` are left out, as details of their file.

In a comment, a name between backticks, like `` `area` `` or
`` `len(list)` ``, becomes a link to its documentation; a constructor leads
to its type; in a file that has `use geometry`, `` `geometry.area` `` leads
to `area` in `geometry.ry`; the built-in functions named this way are
explained at the end. A blank `##` line starts a new paragraph, and lines starting with `- `
make a list. In Markdown, code is in `~~~rythme` blocks, and the links use
the anchors GitHub gives to titles.

With `geometry.ry`:

```rythme
## Shapes and their areas.

## A shape to draw.
type Shape = Circle(radius) | Rect(width height)

## The area of a shape: for a `Circle`, `pi` times the square
## of its radius. To count shapes, use `len`.
fn area(Circle(r)) = pi * _square(r)
fn area(Rect(w h)) = w * h

## How many sides a square has.
sides = 4

fn _square(x) = x * x

test "area of a square" = area(Rect(2 2)) == 4
```

`rythme doc geometry.ry` writes:

```text
# geometry.ry

Shapes and their areas.

## Types

### Shape

~~~rythme
type Shape = Circle(radius) | Rect(width height)
~~~

A shape to draw.

## Functions

### area

~~~rythme
fn area(Circle(r))
fn area(Rect(w h))
~~~

The area of a shape: for a [`Circle`](#shape), `pi` times the square
of its radius. To count shapes, use [`len`](#len).

## Values

### sides

~~~rythme
sides = 4
~~~

How many sides a square has.

## Tests

- area of a square

## Built-in functions mentioned

### len

~~~rythme
len(x)
~~~

Length of a text (in characters), a list, a record, a dict or a set.

Example:

~~~rythme
len("été")                 # 3
len([1 2])                # 2
~~~
```

`rythme doc --html . --out doc.html` writes the same for every file of the
folder as one page, with a table of contents.

### 7.7 Projects and packages

A **project** is a folder with a `rythme.toml` file, its code in `src/` and
its tests in `tests/`. A project can use other projects, its
**dependencies**, from git or from a folder: they are **packages**.

**Creating a project.** `rythme new NAME` creates the folder `NAME` with a
small program that already works:

```text
$ rythme new hello
Created the project `hello`:
  hello/rythme.toml
  hello/src/main.ry
  hello/src/greeting.ry
  hello/tests/greeting_test.ry
  hello/README.md
  hello/.gitignore
  hello/AGENTS.md
Next: `cd hello`, then `rythme run` to run it and `rythme test` to test it (see `rythme help projects`)
$ cd hello
$ rythme run
Hello, World!
$ rythme test
Running 1 test(s)
  ✓ hello
1 test(s): 1 passed, 0 failed
```

The name of a project is a Rythme name in lower case (letters, digits and
`_`, not a keyword), because it is used in `use`: `rythme new my-app` is
E025, with the help `try rythme new my_app` (exit code 2). A folder that
already exists and is not empty is never touched (exit code 1). The files
are written in the language of the messages (`src/salutation.ry` in
French, `src/saludo.ry` in Spanish, `src/gruss.ry` in German,
`src/saudacao.ry` in Portuguese; in Chinese, Italian and Japanese the names stay
those of English and the texts are in the language of the messages).

**`rythme.toml`.** Every value is a text in quotes; `#` starts a comment.

```toml
name = "hello"            # required: the name of the package
version = "0.1.0"         # required: three numbers, major.minor.patch
entry = "src/main.ry"     # the program; this one when it is not given
rythme = "4.1"            # the oldest Rythme that can run it, if you want to say it

[dependencies]
mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
geometry = { git = "https://github.com/someone/geometry", commit = "4d868c2" }
tools = { path = "../tools" }
plot = { version = "^1.2.0" }
```

A dependency from git gives its address and a fixed version: a `tag` or a
`commit` (at least 4 hexadecimal digits). A dependency from a folder gives
its `path`, relative to the project. A dependency from a registry (or
a package index) gives a range of versions (see [7.11](#711-packages-and-the-registry)). The name
before `=` is the name used in `use`. `rythme` is the oldest version of
Rythme that can run the project (`"4.1"`, `"5.0"`): an older one says so, and
runs nothing (4.0 knows no such key, and says that). The keys `description`, `license`,
`repository`, `keywords`, `authors`, `registry` and `index` are for the
registry (see [7.11](#711-packages-and-the-registry)). This is a small part of TOML, read by
Rythme itself: texts with `"` (with `\"`, `\\`, `\n`, `\t`) or `'`, tables
and lists of texts on one line. Any other key,
section (`[package]` included) or kind of value is E025, shown at its place
in `rythme.toml`, with a suggestion when a close key exists:

```text
error[E025]: unknown key `tga`
 --> rythme.toml:6:30
  |
6 | tools = { path = "../tools", tga = "x" }
  |                              ^^^
  |
  = note: the keys here are `version`, `git`, `tag`, `commit`, `path`
  = help: did you mean `tag`?
  = more about this error: `rythme explain E025`
```

**`rythme install`.** In the folder of the project (or one of its folders),
`rythme install` downloads each dependency from git, then the dependencies
of each dependency, and writes `rythme.lock`:

```text
$ rythme install
Installing the dependencies of `hello`
  ✓ mathlib 1.0.0: tag v1.0.0, commit 4d868c2 (downloaded)
  ✓ tools 0.2.0: folder ../tools
2 package(s) ready
```

- Downloading uses the program `git` (`git clone`, then the commit of the
  tag or of the commit). Without it, `rythme install` stops with E025 and
  says where to get it; dependencies from a folder do not need it.
- Each package from git (and each version from the registry) is kept in its own folder under
  `RYTHME_HOME/packages` (`~/.rythme/packages` by default), named after its
  address and its version, and shared by every project of the computer. A
  package already there is not downloaded again.
- Every dependency must be a project itself, with its `rythme.toml`.
- `rythme.lock` holds, for each package from git, its address, its tag (or
  the commit asked), and the **exact commit** that was installed (for a
  package of the registry: its exact version and checksum, see
  [7.11](#711-packages-and-the-registry)). Keep it
  with the project: `rythme install` on another computer then installs the
  same commits, even if a tag was moved. When `rythme.toml` asks for another
  version, `rythme install` takes it and updates `rythme.lock`; to take the
  new commit of a moved tag, delete `rythme.lock`.
- A tag or a commit that does not exist, an address that git cannot reach,
  a folder that does not exist: E025, with what git said, the line of
  `rythme.toml`, and the closest tag when there is one.

**Using a package.** `use NAME/FILE` is the file `src/FILE.ry` of the
package `NAME`, and is used through the last part of the path, as any
`use` (see [4.9](#49-modules-use)):

```rythme
# src/main.ry
use mathlib/vectors       # the file src/vectors.ry of mathlib
use mathlib               # the program of mathlib: the `entry` of its rythme.toml
use hello/greeting        # a file of the project itself (`hello`), useful in tests/
print(vectors.add({x: 1 y: 2} {x: 3 y: 4}))
```

- The packages are found through the nearest `rythme.toml` above the file
  that contains the `use`: inside a package, its own dependencies are used.
- A file next to the one that contains the `use` comes first: `use
  mathlib/vectors` is first `mathlib/vectors.ry` in the folder of the file.
- The private names (`_name`) of a package stay private, and its files are
  checked like the others.
- A package that is not installed is E025, at the `use`, with the help to
  run `rythme install`; a file that the package does not have is E017, with
  the closest file. A `use` that names nothing in a project says which
  packages it can reach.
- The language server knows packages too: no false problem on `use
  mathlib/vectors`, completion of the package names after `use `, and of
  their files after `use mathlib/`.

**Commands without a file.** In the folder of a project or in one of its
folders, the commands take the files of the project when no file is given:

| Command | Works on |
|---------|----------|
| `rythme run` | the program, `entry` of `rythme.toml`; `rythme run -- ARGS...` gives it arguments |
| `rythme test` | every file of `src/` and `tests/` (and their folders) that has tests, one after the other, each one with its name, then one summary, as `rythme test FOLDER` does (`--filter`, `--seed`, `--watch` and `--` work the same); the program when none has |
| `rythme check` | the program, then every file of `src/` and `tests/` |
| `rythme fmt` | the folders `src/` and `tests/` (`rythme fmt --check` too) |
| `rythme doc` | the folder `src/` (`--html`, `--out` work as usual) |

Outside of a project, a missing file is still a usage error (exit code 2).
A file given by name never needs `rythme.toml`, even in a project.

### 7.8 Step by step: `rythme steps`

```text
rythme steps FILE [EXPRESSION] [--max N] [--width N]
```

`rythme steps` (in French `rythme etapes`) shows how a program computes its
values, one step at a time, for learning and teaching. It uses the
**substitution model**: a call is replaced by the body of its function, with
the values of the arguments written in place of the parameters, until only
the result remains.

- Without `EXPRESSION`, every top-level definition (`name = ...`) and
  expression of the file is shown, in order, after its functions and types
  are defined, as when the file runs. With `EXPRESSION` (`rythme steps fib.ry
  "fib(5)"`), the definitions of the file are made without being shown, its
  expressions are skipped (but for those that change a name of the top
  level, like a loop, which run without being shown, as for `rythme test`:
  see [4.8](#48-tests)), and only the expression is shown.
- The first line is the expression as written (pipes are shown as the calls
  they make); each next line, after `→`, is the expression after one more
  step, written like `rythme fmt` writes code.
- A step is **one call or one operation**, in the order of evaluation of the
  interpreter (see [3](#3-expressions)). The body of a called function is
  shown already simplified as far as it can be without calling another
  function: the operations on known values are done, the branch of `if` and
  the case of `match` are chosen. A name of the program is replaced by its
  value when it is needed. Built-in functions, and the functions of other
  files, give their result in one step.
- Code that works in steps, a top-level line or a function that **loops,
  gives a new value to a name or uses `return`**, is not one expression that
  becomes simpler: it is followed line by line. After `•` comes each turn of
  a loop, with the values of its names (for a `while`, its condition and what
  it gives), or the call of such a function; below it, further to the right,
  what its lines do, already simplified like the body of a function: the
  steps of their calls, the new value of a name (`→ total = 5`), `→ return 8`,
  `break` or `continue`.
  A turn with nothing below did nothing. Such code inside another expression
  (`f(do ... end)`), in a function given to a built-in one like `map`, or in
  calls more than 12 levels deep gives its result in one step.
- What the program prints appears between the steps, where it happens; an
  error stops the evaluation with the same message as when the program runs.
- `--max N` shows at most `N` steps of each expression (200 by default):
  after them, `...` says that the rest is computed without being shown (for
  a loop, how many turns), and the last line is the result. A turn counts as
  a step. `--width N` cuts the lines longer than `N`
  characters (100 by default, 20 at least) with `…`; a step is shown on 24
  lines at most. A calculation that never ends is stopped after 10 000 000
  steps, and one nested more than 10 000 levels deep (1 200 in the playground)
  is stopped too, with a message.

The same is available in the interactive mode with `:steps EXPRESSION`
(see [7.2](#72-the-interactive-mode-repl)) and in the playground with the
**Steps** button (see [7.3](#73-the-web-playground)). For example, with
this program:

```rythme
fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)
fn total([]) = 0
fn total([x ..rest]) = x + total(rest)
fn describe(n)
  kind = if n % 2 == 0 then "even" else "odd"
  "{n} is {kind}"
end
print(fib(3))
t = total([10 20 30])
print(describe(t // 4))
[1 2 3] |> map(fn(x) = x * t)
```

`rythme steps` shows:

```text
print(fib(3))
  → print(fib(2) + fib(1))
  → print(fib(1) + fib(0) + fib(1))
  → print(1 + fib(0) + fib(1))
  → print(1 + 0 + fib(1))
  → print(1 + fib(1))
  → print(1 + 1)
  → print(2)
2
  → ()

t = total([10 20 30])
  → 10 + total([20 30])
  → 10 + (20 + total([30]))
  → 10 + (20 + (30 + total([])))
  → 10 + (20 + (30 + 0))
  → 10 + (20 + 30)
  → 10 + 50
  → 60

print(describe(t // 4))
  → print(describe(60 // 4))
  → print(describe(15))
  → print("15 is odd")
15 is odd
  → ()

map([1 2 3] fn(x) = x * t)
  → [60 120 180]
```

A loop, with names that change:

```rythme
total = 0
for x in [3 8 5] do
  if x > 4 then total += x
end
n = 6
while n > 1 do n = n // 2
fn first_even(xs)
  for x in xs do
    if x % 2 == 0 then return x
  end
end
print(first_even([3 8 5]) + total)
```

`rythme steps` shows:

```text
total = 0

for x in [3 8 5] do
  if x > 4 then total += x
end
  • x = 3
  • x = 8
    → total = 8
  • x = 5
    → total = 13
  → ()

n = 6

while n > 1 do n = n // 2
  • 6 > 1 → true
    → n = 3
  • 3 > 1 → true
    → n = 1
  • 1 > 1 → false
  → ()

print(first_even([3 8 5]) + total)
  • first_even([3 8 5])
    • x = 3
    • x = 8
      → return 8
  → print(8 + total)
  → print(8 + 13)
  → print(21)
21
  → ()
```

### 7.9 The debugger: `rythme debug`

```text
rythme debug FILE [ARGS...]
rythme dap
```

`rythme debug` runs a program and **pauses** it where you ask, to look at
the values of its names while it runs. It reads commands at the prompt
`(debug)`; `help` lists them. Nothing runs before `run` (or `step`, which
pauses at the first line), so breakpoints can be set first.

| Command | Short | What it does |
|---------|-------|--------------|
| `break LINE`, `break FILE:LINE`, `break FUNCTION` | `b` | a breakpoint on a line of the program (or of a file it `use`s), or at the start of each call of a function; a line without code moves the breakpoint to the next line with code |
| `delete [N]`, `breakpoints` | `d` | removes breakpoint `N` (all of them without `N`); lists them |
| `run` | `r` | starts the program; after its end, starts it again (the files are read again) |
| `continue` | `c` | goes on until the next breakpoint |
| `next` | `n` | goes to the next place of this call or of its caller, without pausing in the functions it calls |
| `step` | `s` | goes to the next place, also inside the functions called |
| `finish` | `f` | goes on until this call gives its result, and shows it |
| `where` | `w` | the calls in progress, innermost first, with their arguments and where they are |
| `frame N` | | chooses the call `N` of `where` for `print`, `locals` and `list` |
| `print EXPRESSION` | `p` | the value of an expression, computed in the chosen call, with its names |
| `locals` | `l` | the names visible in the chosen call and their values (at the top level: the names of the program) |
| `list` | | the lines around the current one |
| `quit` | `q` | stops the program and the debugger (the end of the input too) |

An empty line repeats `next`, `step`, `finish` or `continue`.

- **Where it pauses.** The program may pause before each statement of a
  block, at the start of each body of a function (its first statement when
  it is a block), before the branch of `if` and the case of `match` that
  were chosen, and before each top-level expression or definition, in every
  file of the program. A pause shows the place, the call with its arguments
  (`fact(n = 2)`), and the **depth**: the number of calls of the program's
  functions in progress, with how many of them are the same function when it
  calls itself. Places on the same line of the same call pause only once.
  A parameter that every definition writes as a pattern is shown by the
  pattern of the definition that runs: `total([x ..rest] = [10 20], acc =
  0)`.
- **Tail calls.** A call in tail position takes the place of the frame of its
  caller (see [4.6](#46-recursion-and-tail-calls)): the pause says so, and
  `where` shows the call it replaced and the place where the first one was
  called. `next` then goes into it, since the caller is gone. Built-in
  functions that call yours (`map`, `filter`, `fold`...) appear in `where`
  too.
- **Values only.** `print` evaluates any expression, with the local names of
  the chosen call and the names of its file, but only with values: the
  built-in functions that print, read the input, write or delete files, stop
  the program or draw random numbers are refused there, and a calculation is
  stopped after a million calls. Looking never changes the program.
- **Errors.** When an error stops the program, the debugger pauses where it
  happened, before the message, so that `where`, `locals` and `print` show
  the values that led to it; `continue` then shows the message.
- **The cost.** The places where the program may pause are only added to
  the code of a program started by `rythme debug` or `rythme dap`: without
  the debugger, programs run at the same speed (the benchmarks of `bench/`
  differ by about 1 % at most).

With this program, `fact.ry`:

```rythme
fn fact(0) = 1
fn fact(n) = n * fact(n - 1)

fn total([] acc) = acc
fn total([x ..rest] acc) = total(rest acc + x)

print(fact(3))
print(total([10 20] 0))
```

a session:

```text
$ rythme debug fact.ry
Debugging fact.ry. Pause somewhere with `break 12` or `break function`, then `run`; `help` lists the commands.
(debug) break 2
breakpoint 1 at fact.ry:2
(debug) run
● breakpoint 1
→ fact.ry:2  fact(n = 3) · depth 1
  2 | fn fact(n) = n * fact(n - 1)
(debug) continue
● breakpoint 1
→ fact.ry:2  fact(n = 2) · depth 2 (2 calls of `fact` in progress)
  2 | fn fact(n) = n * fact(n - 1)
(debug) where
→ #0 fact(n = 2)  fact.ry:2
  #1 fact(n = 3)  fact.ry:2
  #2 top level  fact.ry:7
`fact` calls itself: 2 calls in progress
(debug) print n * 10
20
(debug) delete 1
breakpoint 1 removed
(debug) finish
`fact` gave 2
→ fact.ry:2  fact(n = 3) · depth 1
  2 | fn fact(n) = n * fact(n - 1)
(debug) break total
breakpoint 2 at the start of `total`
(debug) continue
6
● breakpoint 2: `total` starts
→ fact.ry:5  total([x ..rest] = [10 20], acc = 0) · depth 1
  5 | fn total([x ..rest] acc) = total(rest acc + x)
(debug) next
● breakpoint 2: `total` starts
→ fact.ry:5  total([x ..rest] = [20], acc = 10) · depth 1
  (a call in tail position: it took the place of the frame of `total`)
  5 | fn total([x ..rest] acc) = total(rest acc + x)
(debug) locals
  x = 20
  rest = []
  acc = 10
(debug) delete
all breakpoints removed
(debug) continue
30
The program finished. `run` starts it again, `quit` leaves.
(debug) quit
debugger stopped
```

**In an editor.** `rythme dap` is the same debugger for editors: it speaks
the [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/)
on its standard input and output. The VS Code extension
([`editors/vscode`](../editors/vscode)) uses it for the debugger type
`rythme`: breakpoints in the margin (on lines and functions), *Run → Start
Debugging* (`F5`) on a `.ry` file without any `launch.json`, the call stack,
the values of the names (lists, records, variants and dictionaries open),
watch expressions and the debug console (with the same rule: values only),
step over, step into, step out, continue, pause. A launch configuration has
`program`, and may have `args`, `cwd` and `stopOnEntry`. Under `rythme dap`,
what the program prints goes to the debug console, and `input` finds the
end of the input (the standard input carries the protocol).

### 7.10 Rythme and AI assistants

AI assistants and coding agents were trained before Rythme existed. Rythme gives them what they
need to learn it fast, write it, and fix their own mistakes in a loop,
without a person in between: the whole language in one text, output for
programs, exact fixes, and a server they can call.

**The language in one text.** `rythme help llms` prints
[`docs/llms-full.txt`](llms-full.txt): the rules that differ from Python,
JavaScript and Ruby, the syntax by example (each example with its output),
every built-in function on one line, the keywords, a table of habits from
other languages with the Rythme way, every error code, and the commands of
the loop. `rythme help llms.txt` prints [`docs/llms.txt`](llms.txt), its
index in the [llms.txt](https://llmstxt.org) format. Both are generated from
the sources (the table of built-in functions, the keywords, the
explanations of the codes) and a test fails when the files of `docs/` are
not up to date; they are always in English. Give the first one to an
assistant before asking it to write Rythme.

**Output for programs: `--format json`.** `rythme check`, `run`, `test`,
`fix`, `verify`, `explain` and `help` accept `--format json` (anywhere after
the command, before the file for `run`). They then print one JSON document on the standard output,
instead of the messages for people, which stay the default:

```sh
$ rythme check --format json sum.ry
```

```json
{"version": 1, "command": "check", "rythme": "5.10.0", "language": "en",
 "ok": false, "exit_code": 1,
 "files": [{"file": "sum.ry", "ok": false, "errors": 1, "warnings": 0}],
 "summary": {"files": 1, "errors": 1, "warnings": 0, "fixable": 0},
 "diagnostics": [{
   "code": "E003", "severity": "error", "message": "unknown name `totl`",
   "file": "sum.ry",
   "range": {"start": {"line": 2, "column": 7, "offset": 29},
             "end": {"line": 2, "column": 11, "offset": 33}},
   "label": "not defined", "labels": [], "notes": [],
   "help": ["did you mean `total`?"],
   "fixes": [{"title": "Replace with `total`", "safe": false,
              "edits": [{"file": "sum.ry", "range": {"...": "..."}, "new_text": "total"}]}],
   "trace": [], "explain": "rythme explain E003"}]}
```

- Each **diagnostic** has its stable `code` (`null` for the few messages
  without one), its `severity` (`"error"` or `"warning"`), the `message`, the
  `label` written under the code and the other places (`labels`), `notes`,
  `help` (what to write, often with code), the call `trace` of a runtime
  error (innermost first) and `fixes`. A **range** has a `start` and an
  `end` (not included), each with a `line` and a `column` counted from 1 (in
  characters, as in the messages) and an `offset` in bytes from 0.
- A **fix** is a list of `edits` (`range` and `new_text`) to apply together.
  A `safe` fix gives exactly the program that was meant (`&&` → `and`,
  `a ? b : c` → `if a then b else c`, a missing `use`); otherwise it is a
  likely guess, such as a misspelt name.
- `run` adds `stdout`, `stderr` (what `debug` wrote) and `seconds`, and its
  `exit_code` is the program's (the code of `exit(code)` too). `test` gives
  each test with `passed` and its `failure`, a `summary` with `passed`,
  `failed`, `filtered_out` and `broken_files`, and the `seed`. `explain`
  gives the `title` and the `explanation` of a code (of every code without
  one); `help` gives every built-in function (`signature`, `doc`,
  `example`, Ruby `aliases`, `min_args`, `max_args`), keyword, topic and
  code, or one of them (`rythme help map --format json`).
- The messages are in the language of the messages (`--lang`); the keys,
  the codes and values such as `"error"` never change. `"version": 1`:
  within it, fields are only ever added, never removed or changed in
  meaning, so a reader must ignore the fields it does not know.
  With several files, `check` gives a problem of a file that others use only
  once, in `diagnostics` and in `summary`; each entry of `files` counts all
  that was found there.
  [`docs/rythme-output.schema.json`](rythme-output.schema.json) is the JSON
  Schema of every document, and the tests check every document against it.
- Exit codes are those of the command (see 7.1): 0 when the code has no
  errors (warnings allowed) or every test passed, 1 otherwise, 2 for a wrong
  use of the command (then a message for people on the error output, and no
  JSON), or the code of `exit(code)` for `run`.

**`rythme fix`.** `rythme fix FILE...` (in a project: every file of the
project) applies the safe fixes, checks the file again and goes on until
nothing is left to fix, since one syntax error can hide the next one. It
prints each fix applied, then what is left. `--dry-run` prints the changes
as a unified diff and writes nothing (exit code 1 when something would
change, for scripts), `--all` also applies the guesses, and `--format json`
reports the fixes `applied`, the `diff` and the diagnostics left. Running it
again changes nothing. The same fixes are the quick fixes of the language
server.

```text
$ cat habits.ry
let x = 3
print(x > 2 && x < 9)
print(x > 2 ? "big" : "small")
$ rythme fix habits.ry
  ✓ Remove `let`
  ✓ Replace with `and`
  ✓ Replace with `if x > 2 then "big" else "small"`
habits.ry: 3 fix(es) applied
$ cat habits.ry
x = 3
print(x > 2 and x < 9)
print(if x > 2 then "big" else "small")
```

**The sandbox.** `rythme run --sandbox` and `rythme test --sandbox` (or the
variable `RYTHME_SANDBOX=1`, for every command) run a program that must not
touch the computer, for example one that you have not read:

- files and folders (`read_file`, `write_file`, `find_files`, `temp_folder`...),
  the web (`http_get`, `http_request`, `read` of an address, `serve`...), other
  programs (`run`, `ask`), windows and keys give an `Err` that says so;
- `file_exists` gives `false`, and `env` gives `None`;
- `use` reads only files that end with `.ry`;
- an `async fn` stays in the sandbox too.

The program still reads its standard input and its arguments. The sandbox does
not limit its time or its memory: Ctrl+C stops it.

**In a project.** `rythme new` also writes an `AGENTS.md` telling an AI assistant how to work in the
project: read `rythme help llms`, then loop on `rythme check --format
json`, `rythme fix`, `rythme test --format json` and `rythme run --format
json`, which all work at the root of the project without a file name.

**The server for AI assistants: `rythme mcp`.** `rythme mcp` is a server of
the [Model Context Protocol](https://modelcontextprotocol.io): an assistant
starts it and talks to it with JSON-RPC, one message per line on its
standard input and output (the *stdio* transport; versions 2025-06-18,
2025-03-26 and 2024-11-05 of the protocol). Its tools:

| Tool | What it does |
|------|--------------|
| `run` | checks and runs `code` (or a `file`, whose name ends with `.ry`) in the sandbox, with a `stdin`, `args`, a `seed` and a `timeout_seconds`; gives the document of `rythme run --format json` |
| `check` | the document of `rythme check --format json` |
| `test` | the document of `rythme test --format json`, with a `filter` |
| `fix` | the fixed code, then the document of `rythme fix --format json` (`all` for the guesses too) |
| `format` | the code with its official layout |
| `explain` | the explanation of a code |
| `help` | a built-in function, keyword, code or topic (all of them without a `name`) |
| `steps` | the evaluation of an `expression` step by step |
| `reference` | the whole language (`docs/llms-full.txt`) |

`docs/llms-full.txt` and `docs/llms.txt` are also resources
(`rythme://docs/llms-full.txt`). The tools that run code start `rythme`
again for each call, in the sandbox, and stop it after 10 seconds (the
`timeout_seconds` of the call, 60 at most) or, on Linux, above 512 MB of
memory: a program that never ends never blocks the assistant. The messages
are in the language of the server: `rythme --lang fr mcp`.

To add it to **Cursor**, a `.cursor/mcp.json` (or `.mcp.json` at the root of
a project, for the assistants that read it):

```json
{
  "mcpServers": {
    "rythme": { "command": "rythme", "args": ["mcp"] }
  }
}
```

**VS Code** (GitHub Copilot) reads `.vscode/mcp.json`:

```json
{
  "servers": {
    "rythme": { "type": "stdio", "command": "rythme", "args": ["mcp"] }
  }
}
```

If `rythme` is not on the `PATH` of the assistant, give its full path as
`command`.

**Contributing with an agent.** [`AGENTS.md`](../AGENTS.md), at the root
of the repository, tells the agents of contributors how to build and test
Rythme and what its conventions are.

<a id="711-the-package-index"></a>

### 7.11 Packages and the registry

A **registry** finds and shares packages by name, beside the dependencies
from a git repository or a folder (see [7.7](#77-projects-and-packages)).
It is a server, whose code is in [`registry/`](../registry) of this
repository: its pages show each package, and are where accounts and their API
tokens are made.

**There is no public registry for now.** A dependency from git or from a
folder needs none. To use a registry, your own for example, give its address:
`registry = "https://..."` at the top of `rythme.toml`, or the variable
`RYTHME_REGISTRY`. In this section, `https://packages.example.org` stands for
that address. Without one, the commands that need a registry say so (E025),
with what works:

```text
$ rythme add mathlib
error[E025]: there is no public registry of packages for now
  = note: neither `rythme.toml` nor the variable RYTHME_REGISTRY chooses a registry
  = help: without a registry, a package comes from git or from a folder, in `rythme.toml`:
      [dependencies]
      mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
      tools = { path = "../tools" }
  = help: to use a registry, write `registry = "https://packages.example.org"` at the top of `rythme.toml`, with its address, or set the variable RYTHME_REGISTRY (see `rythme help packages`)
  = more about this error: `rythme explain E025`
```

With a registry:

```text
$ rythme search vectors
mathlib 1.2.0   Vectors, matrices and a few numbers
1 package(s) found for `vectors` in https://packages.example.org
More about one: `rythme info mathlib`; add it to a project: `rythme add mathlib`
$ rythme add mathlib
Installing the dependencies of `hello`
  ✓ mathlib 1.2.0: ^1.2.0 from the registry (downloaded)
1 package(s) ready
Added `mathlib = { version = "^1.2.0" }` to rythme.toml (1.2.0)
  mathlib: Vectors, matrices and a few numbers
  use it with `use mathlib/FILE` (see `rythme info mathlib`)
```

| Command | What it does |
|---------|--------------|
| `search [WORDS...] [--format json]` | the packages whose name, description or keywords contain every word, the most recently published first (without words, the 100 most recent) |
| `info NAME [--format json]` | the description, repository, license, keywords, authors, owners and versions of a package (the withdrawn ones marked), and its page |
| `add NAME[@RANGE]...` | adds `NAME = { version = "^1.2.0" }` (the newest version) or the range given (`mathlib@1.1` is `^1.1`, `mathlib@=1.1.0` exactly) at the end of `[dependencies]`, then installs; the rest of `rythme.toml` stays as it was, and if installing fails it is left as it was. A dependency of the same name is replaced |
| `update [NAME...]` | takes again the dependencies (all of them, or those named) without `rythme.lock`: the newest version of the range of each package of the registry, and the commit of each tag of git now; then lists what changed. `rythme.toml` does not change |
| `login` | reads an API token on the standard input and keeps it for the registry |
| `logout` | forgets the API token of the registry |
| `publish [--dry-run]` | checks the package of the current folder, makes its archive, shows its files, then sends it; `--dry-run` sends nothing |
| `yank NAME@VERSION [--undo]` | withdraws a version (`--undo` brings it back); owners only |
| `audit` | checks that the packages installed here are those that their authors signed |

`rythme install` and `rythme update` work as in
[7.7](#77-projects-and-packages); a dependency from the registry is shown as
`^1.2.0 from the registry`. `search` and `info` also take `--update`, which
only matters with a package index (below). `search`, `info`, `add`,
`update`, `publish` and `yank` have French names too: `chercher`, `infos`,
`ajouter`, `mettre-a-jour`, `publier`, `retirer`.

**Versions.** A dependency from the registry gives a range of versions of
[semantic versioning](https://semver.org), with the meanings of Cargo and
npm:

```toml
[dependencies]
mathlib = { version = "^1.2.0" }   # 1.2.0 or newer, below 2.0.0 (also written "1.2.0")
geometry = { version = "~0.3.1" }  # 0.3.1 or newer, below 0.4.0
tools = { version = "=1.0.0" }     # exactly 1.0.0
plot = { version = ">=1.2.0, <1.5.0" }
```

`^0.3.1` stops below 0.4.0 and `^0.0.3` takes only 0.0.3: before 1.0, the
second number counts as the first. `*` takes any version, `1.*` any 1.x.y.
A pre-release (`1.0.0-beta.2`) is taken only by a range that names a
pre-release of the same three numbers. `rythme install` installs the version
of `rythme.lock` while it is in the range, and otherwise the newest version
of the range that is not withdrawn; `rythme update` always takes the newest.
A range that cannot be read, or that no version fits, is E025, with the
versions there are.

**Installing.** For each version, Rythme downloads its archive (a `.tar.gz`)
with the program `curl`, and checks that its SHA-256 is the checksum that
the registry gives (and the one of `rythme.lock`, when it has the version).
It lists the entries of the archive with the program `tar` before opening
it: only plain files and folders, whose paths stay in the folder (no `/` at
the start, no `..`); then it opens it into a new folder, checks again what
was written, and gives that folder its name under `RYTHME_HOME/packages`
(`~/.rythme/packages`), after the registry, the version and its checksum.
A version already there is not downloaded again, and nothing of a package
runs when it is installed. An archive with another checksum, or with an
entry that is refused, installs nothing (E025).

**`rythme.lock`.** A package of the registry is locked by its version, the
registry and the checksum of its archive:

```toml
[[package]]
name = "mathlib"
version = "1.2.0"
registry = "https://packages.example.org"
checksum = "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
```

With `rythme.lock` and the packages already downloaded, `rythme install`
needs neither the registry nor the network. A version of `rythme.lock` is
installed even when it was withdrawn since; if the registry gives another
checksum for it than `rythme.lock`, nothing is installed. The packages used
by a package of the registry take their versions from the `rythme.lock` of
the project that uses it. The entries that earlier versions of Rythme wrote
for a package index (with `index`, `git` and `commit`) are still read.

**Which registry.** In this order: `registry = "..."` at the top of
`rythme.toml`, then the variable `RYTHME_REGISTRY`; there is no default one.
Its address uses `https://` (`http://` only on this computer: `127.0.0.1` or
`localhost`). When neither gives one, `rythme install` still takes the
versions of `rythme.lock` from the registry that it names.
A project that gives `index = "..."`, or the variable `RYTHME_INDEX` when
`RYTHME_REGISTRY` is not set, uses a package index instead (below).

**`rythme.toml` for the registry.** These keys, at the top, describe a
package; `rythme publish` needs the first two:

| Key | Value |
|-----|-------|
| `description` | what the package is for, in one sentence (at most 200 characters) |
| `license` | its license, like `"MIT"` or `"Apache-2.0"` |
| `repository` | the address of its git repository, shown on its page |
| `keywords` | at most five words in lower case, like `["math", "vectors"]` |
| `authors` | like `["Ada Lovelace <ada@example.com>"]` |
| `registry` | the registry of the project |
| `index` | a package index for the project, instead of a registry |

**API tokens.** Make an account on the registry, then an API token on its
account page. `rythme login` reads the token on its standard input (pasted
in the terminal, which does not show it, or `rythme login < token.txt`),
never on its command line, which the shell keeps in its history. It is kept
in `RYTHME_HOME/credentials.toml` (`~/.rythme/credentials.toml`), one line
per registry, a file that only its owner can read:

```toml
# The API tokens of `rythme login`, one per registry. Keep this file private.
"https://packages.example.org" = "..."
```

`rythme logout` removes the token of the registry. The variable
`RYTHME_TOKEN` gives a token instead (for continuous integration).

**Publishing a version.** In the folder of the package, `rythme publish`
checks, and lists every problem with the way to fix it:

- `rythme.toml`: a version of semantic versioning, `description` and
  `license`, keywords, and no dependency from a folder (dependencies from
  the registry and from git are fine);
- `rythme check` and `rythme test` pass;
- an API token is there (not with `--dry-run`).

Then it makes the archive with `tar -czf`: `rythme.toml`, every `.ry` file
(outside of hidden folders), and `README`, `LICENSE` (or `LICENCE`,
`COPYING`) and `CHANGELOG` at the root, whatever their extension; nothing
else (no `rythme.lock`, no links). It shows each file with its size, the
size of the archive and its checksum, then sends it (`PUT
/api/v1/packages/NAME/VERSION`). With `--dry-run`, it stops after showing
them. Exit code 0 when the package is published (or ready, with
`--dry-run`), 1 otherwise.

```text
$ rythme publish --dry-run
Checking `shapes` 0.1.0 before publishing it on https://packages.example.org
Running `rythme check`
✓ src/main.ry: no problems found
✓ src/greeting.ry: no problems found
✓ tests/greeting_test.ry: no problems found
Running `rythme test`
Running 1 test(s)
  ✓ hello
1 test(s): 1 passed, 0 failed (1 ms)

The archive shapes-0.1.0.tar.gz: 5 file(s), 640 bytes
  README.md (337 bytes)
  rythme.toml (108 bytes)
  src/greeting.ry (60 bytes)
  src/main.ry (103 bytes)
  tests/greeting_test.ry (140 bytes)
  checksum: sha256:3bbc4536b53490693a92ec61478b4159cb2f144cbff1c205e0bdd0a43258fe0b
Nothing was sent (--dry-run): `rythme publish` sends it to https://packages.example.org
```

**Your signature.** `rythme publish` signs the package with a key that stays
with you: `RYTHME_HOME/signing.key` (`~/.rythme/signing.key`), made the first
time, a file that only its owner can read, or the variable
`RYTHME_SIGNING_KEY`, with the text of that file, for continuous integration.
The signature is one more file of the archive, `rythme.sig`, and covers all
the others (`--dry-run` signs nothing).

```text
  signed with your key: ed25519:4b1f0c...
```

`rythme install` checks it, shows `signed` on the line of the package, and
`rythme.lock` keeps the key (`key = "ed25519:..."`): a next version with
another key, or without a signature, is refused (E025), whoever sends it, even
the registry. The first installation trusts the registry; the next ones only
trust the author. **Keep a copy of `signing.key` in a safe place**: without
it, the projects that use your packages refuse your next versions, until
each one deletes the entry of the package in its `rythme.lock`. People who
publish a package together share one key. A package without a signature
installs as before.

`rythme audit` looks at the packages already installed: is each one signed
with the key of `rythme.lock`, and did a file change since? For a package from
git, its files must be those of the commit. It downloads nothing and runs
nothing; its code is 1 when a package is not what `rythme.lock` says, so it
suits continuous integration.

```text
$ rythme audit
✓ mathlib 1.2.0: signed by its author, ed25519:4b1f0c...
✗ shapes 0.1.1: its files are not those that its author signed
    /home/ada/.rythme/packages/shapes-1f2e/0.1.1
```

A published version never changes: to fix one, publish a new version. Every
refusal of the registry is E025, with what the registry says and the way
out:

| Answer | Why |
|--------|-----|
| 401 | no API token, or a wrong or revoked one: `rythme login` again |
| 403 | the package belongs to other accounts: choose another `name` |
| 409 | the version is already published: raise `version` |
| 413 | the archive is larger than 10 MB (64 MB once unpacked) |
| 422 | the registry refuses `rythme.toml` (what it says is shown) |
| 429 | too many requests: wait a minute |
| 503 | the registry cannot reach its storage: try again in a moment |

`rythme yank NAME@VERSION` withdraws a version: it is never chosen again,
but a project whose `rythme.lock` has it still installs it.
`rythme yank NAME@VERSION --undo` brings it back. Only the owners of the
package can do either.

**Safety.** Everything that comes from the registry is checked before it is
used: names of packages are Rythme names (so `rythme info ../x` is refused
before any request); the registry is reached with https only, curl is
given the address, the headers and the token on its standard input, never
on its command line; each archive must have the checksum of the registry
and of `rythme.lock`, its entries are plain files and folders that stay in
their folder, and the `rythme.toml` of the version must have the name and
the version that the registry gives; texts of the registry are shown
without control characters; and nothing of a package runs when it is
installed or added (only `rythme publish` runs `rythme check` and `rythme
test`, on your own package). Without `curl` or `tar` (both come with
Windows 10, macOS and Linux), the message says so.

**For programs.** `search` and `info` accept `--format json`: one document
(`"command": "search"` or `"info"`, see
[`rythme-output.schema.json`](rythme-output.schema.json)) with `ok`,
`exit_code`, the `registry` (its address; `index` is then `null`), the
`packages` found (or the `package`, with its `owners` and `versions`, whose
`commit` is `null`), and the `diagnostics`.

**A package index instead.** Before the registry, packages were found in a
**package index**: a git repository (or a folder) with one file per
package, `packages/NAME.toml`, in the TOML of `rythme.toml`. A project can
still use one, as before: `index = "..."` at the top of `rythme.toml` (an
address, or a folder relative to the project), or the variable
`RYTHME_INDEX`. An address uses `https://`, `ssh://` (or `git@host:path`)
or `file://`; a folder with a folder `packages` is read as it is, which
suits an index shared in a school or a team.

```toml
name = "mathlib"
description = "Vectors, matrices and a few numbers"
repository = "https://github.com/someone/mathlib"
license = "MIT"
keywords = ["math", "vectors"]
authors = ["Someone <someone@example.com>"]

[[version]]
version = "1.2.0"
tag = "v1.2.0"
commit = "4d868c2b0f6c1e1a8d7b8f5d3c2a1b0e9f8d7c6b"
checksum = "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
```

`yanked = "why"` in a `[[version]]` withdraws it. A package of an index is
a dependency from git at the commit of the index, whose files must have its
checksum: `sha256:` followed by the SHA-256 of, for each file of the commit
in the order of the bytes of its path, its mode (`100644`), a space, its
path and a zero byte, then its size in bytes, a zero byte and its content
(for a submodule: its commit and a zero byte). It is locked with its
version, the index, its address, its tag, its commit and that checksum.
Rythme keeps a copy of a git index in `RYTHME_HOME/index` and reads it
without a network: `search` and `info` read the copy (`--update` gets the
newest one), `add` and `update` get the newest one first; without a network,
the copy there is used, with a warning.

With an index, `rythme publish` checks what it did before the registry
(`description`, `license` and `repository`; the package at the root of its
git repository with nothing left to commit; the tag of the version on the
current commit, and in the `repository`; the name and the version in the
index), then prints the entry to add to the index with a pull request:
Rythme sends nothing. `rythme publish --verify FILE...` checks entries of an
index, for the checks of its pull requests: every key known, the name of
the file, and for each version that the commit is in the repository, that
the tag is that commit, that the files have the checksum, and that its
`rythme.toml` has this name and this version and no dependency from a
folder.

### 7.12 One program to give away: `rythme build`

`rythme build` turns a program into one executable file that runs on a
computer without Rythme: give it, and it starts like any other program.

```rythme
name = if len(args()) > 0 then args()[0] else "world"
print("Hello, {name}!")
```

```text
$ rythme build greet.ry
Built greet for linux-x86_64: 1 Rythme file(s), 10.7 MB.
It runs without Rythme: ./greet
$ ./greet Ada
Hello, Ada!
```

- The program is checked first, as by `rythme check`: a program with errors
  is not built, and its errors are shown as usual. Its warnings are shown
  then, and no longer when it runs.
- The file holds the program and every file it uses: the files of `use`,
  and in a project (see [7.7](#77-projects-and-packages)) the files of its
  `src/` and of its installed packages. `rythme build` without a file, at
  the root of a project, builds its program, named after the project (the
  `.gitignore` of `rythme new` leaves it out of git).
- The files that the program reads (`read_file("data/stock.csv")`...) are
  not inside: give them with it. As with `rythme run`, a relative path is
  looked for in the current folder, the one where the program is started,
  not in the folder of the program.
- Every word given to the program is its own: `./greet --help` gives
  `["--help"]` to `args()`, and `options()` reads them as it would after
  `rythme greet.ry`. Its output, its errors and its exit code are those of
  `rythme run`.
- `-o OUTPUT` chooses the file to write; by default, the name of the file
  without `.ry`, in the current folder (with `.exe` for Windows). A folder, a
  pipe or a device is refused, never replaced.
- `--for SYSTEM` builds for another system: `linux-x86_64`, `linux-arm64`,
  `macos-arm64`, `macos-x86_64`, `windows-x86_64`, `windows-arm64`, or
  `wasm` (see below). Rythme downloads the
  ready-made `rythme` of that system, of its own version, from the folder
  that the installers use, checks its SHA-256 checksum and extracts it with
  `tar` (`unzip` for Windows when `tar` cannot); `RYTHME_DOWNLOAD_URL`
  replaces that folder. A `rythme` made before `rythme build` existed is
  refused: it would read the arguments of the program as its commands.
  Without `--for`, the program is for this computer. `rythme targets` shows
  these systems, and what to write for each.
- `--native` makes **machine code**, for this computer only (not with
  `--for`). The program prints exactly the same and stops with
  the same errors; it is 3 to 9 times as fast when it calculates, and not
  faster when it works on texts. Nothing else has to be installed: the first
  time, Rythme downloads its compiler (15 MB) from the same folder as
  `--for`, checks its checksum and keeps it in `~/.rythme/native/` (or
  `RYTHME_HOME`); `RYTHME_NATIVE` gives the path of another one. A very
  large function that calls itself may be refused, with its line, and then
  nothing is written: without `--native`, `rythme build` makes a program of
  it too.
- `--for wasm` makes a single `.wasm` file, for every system. What
  runs it gives it the folders it may use, and nothing else: with
  [wasmtime](https://wasmtime.dev), `wasmtime --dir . greet.wasm Ada` gives
  the current folder. The program calculates, prints, reads its input and its
  files as elsewhere. It has no network, no `run`, no window and no keys one
  by one (these functions give an `Err`, or an error, that says so), and no
  threads: a task (`async fn`) runs to its end when it is called, so one that
  never ends blocks the program, even with `await_for`. The functions that
  the language calls (`map`...) nest about 200 times, not thousands of times.
- For macOS, the program is signed again (ad hoc, `codesign --force -s -`)
  when `codesign` is there, that is when it is built on a Mac. Built on
  another system, it may need that command on the Mac before it starts:
  `codesign --force -s - greet`.
- How it works: the file is a copy of `rythme`, followed by the Rythme files
  and a fixed end that `rythme` looks for when it starts. The
  program reads its files there: it writes none on the disk.

---

### 7.13 What is proved: `rythme verify`

`rythme verify file.ry` looks at the promises of a program
([4.12](#412-promises-requires-ensures-invariant-where)) without running it,
and says what is known of each one, for **every** value, not only for those of a
test. For this file, `half.ry`:

```rythme
fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end
x = int(input())
print(half(4))
print(half(x))
```

`rythme verify half.ry`:

```text
rythme verify half.ry        rythme 5.10.0 · sha256:60335868678a

Contracts           PARTIAL      2 PROVED, 1 CHECKED
Division by zero    PROVED       2 PROVED
Index in range      NONE
Value to unwrap     NONE
Termination         NOT PROVED   what `input` does is not known here

half.ry:3  ensures result * 2 == n  PROVED   by the integer rules
    relying on: n: Int; requires n % 2 == 0
half.ry:7  requires n % 2 == 0      PROVED   by the integer rules
half.ry:8  requires n % 2 == 0      CHECKED  it depends on a value not known here

Relies on, not proved: the integer rules, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory

Overall: NOT FULLY VERIFIED
```

| Word | What it means |
|------|---------------|
| `PROVED` | true each time the program comes there, for every value, if what it relies on is true |
| `CHECKED` | not known: looked at while the program runs, which stops when it is false |
| `BROKEN` | a case where it is false was found; the case is shown |
| `NOT PROVED` | not known, and nothing looks at it: only for `Termination`, does the program always end? |

It also looks at the divisions (is the divisor never 0?) and at the indexes
(`xs[i]`, `d[k]`: is `i` always in the list, or the key in the dictionary?), and at `unwrap(x)` and `expect(x ...)`
(is there always a value?). Those that are not proved are shown.

- What it understands: whole numbers, `+`, `-`, `*`, `//`, `%`, comparisons,
  `and`, `or`, `not`, `if`, `match`, loops, calls, the lengths of lists and texts,
  `abs`, `min`, `max`. The rest is not wrong: it is `CHECKED`.
- And decimal numbers, by their order: after `if x > 0.0`, `1 / x` does not divide by 0;
  a product of two numbers that are not below 0 is not below 0. The rules are those of the machine, which
  rounds: `a + b > a` is not proved for a `b` above 0, as `1e20 + 1.0` is `1e20`, but `a + b >= a`
  is. When a calculation gives `nan`, the comparison of a promise stops the program
  with its own error (E005).
- It also follows the elements of lists, through `all`, `map`, `filter`, `push`,
  `+`, `take`, `drop`, `sort`, `reverse`, `unique`, `slice`, `sum` and `xs[i] = v`.
  Write what is true of each element with `all`.
- And the fields of records (`{..p x: 3}`, `p.x += 1`), and the keys of
  dictionaries: after `if contains(d k)`, or in `for k v in d`, `d[k]` is there.
- And texts, by their length, through `+`, `"{...}"`, `take`, `drop`, `t[i]`,
  `trim`, `repeat`, `pad_left`...: after `if t != ""`, `t[0]` is there.
- And Options and Results: after `if is_some(x)`, `if x != None` or `Some(v) ->`,
  there is a value. `first(xs)` has one when `len(xs) > 0`, `get(xs i)` when `i` is in
  the list, `get(d k)` when the key is there.
- And the types with several cases: in a `match`, each case knows that the ones
  before it did not take the value, and `s` has the same case and the same fields the
  second time. After every case of the type, nothing is left.
- And the functions given to others: in `map(xs half)`, `xs |> filter(even)`,
  `fold(xs 0 add)` or `twice(half 3)`, the `requires` of `half` is judged for the values
  that it gets. A function kept in a list, or given to code that is not followed, is
  `CHECKED`.
- Write the types of the parameters: `n: Int`. Without them, `n` may be
  anything, and little can be proved.
- `requires` is judged at each call, `ensures` once in the function, from its
  `requires` alone.
- In a loop, it finds by itself what each turn keeps, when it is simple: a number that is
  never below 0 or below its first value, one that does not go past `len(xs)`, two of them
  that change together, how long a list gets, and what `ensures all(result ...)` says of it.
  The report says `CHECKED` when that is not enough: write the rest with `invariant`.
- A proof may rely on something: a written type, or a promise that the program
  checks before coming there. The report names each one.
- Nothing of the program is run, except its functions that only compute, on a
  few hundred small values, to look for a `BROKEN` promise.

For lists, `all` says it:

```rythme
fn mean(xs: List(Int)) -> Int
  requires len(xs) > 0
  requires all(xs fn(x) = x >= 0)
  ensures result >= 0
  sum(xs) // len(xs)
end
fn positives(xs: List(Int)) -> List(Int)
  ensures all(result fn(x) = x > 0)
  kept = []
  for x in xs do
    if x > 0 then kept = push(kept x)
  end
  kept
end
print(mean([4 6]) positives([3 -1 2]))
```

Here everything is `PROVED`, also that the program ends. With decimal numbers:

```rythme
fn total(prices: List(Float) discount: Float) -> Float
  requires all(prices fn(p) = p >= 0.0)
  requires discount >= 0.0 and discount <= 1.0
  ensures result >= 0.0
  sum = 0.0
  for p in prices do sum += p
  sum * (1.0 - discount)
end
fn dice(sides: Int) -> Int
  requires sides > 0
  ensures result >= 1 and result <= sides
  floor(random() * sides) + 1
end
print(total([2.5 4.0] 0.5) dice(6) <= 6)
```

For a record and a
dictionary, the names of the fields and the types are enough:

```rythme
fn deposit(account: {balance: Int} amount: Int)
  requires amount > 0
  ensures result.balance > account.balance
  {..account balance: account.balance + amount}
end
fn tallied(words: List(Text)) -> Dict(Text Int)
  found = dict()
  for w in words do
    if contains(found w) then found[w] += 1 else found[w] = 1
  end
  found
end
print(deposit({balance: 5} 3) tallied(["a" "b" "a"]))
```

For a text and an Option:

```rythme
fn initials(first_name: Text name: Text) -> Text
  requires first_name != "" and name != ""
  ensures len(result) == 2
  first_name[0] + name[0]
end
fn largest(xs: List(Int)) -> Option(Int)
  ensures is_some(result) == (len(xs) > 0)
  best = first(xs)
  for x in xs do
    invariant is_some(best) == (len(xs) > 0)
    if best != None and x > unwrap(best) then best = Some(x)
  end
  best
end
print(initials("Ada" "Lovelace") largest([3 8 5]) unwrap(largest([2])))
```

For a type with several cases, and functions given to others:

```rythme
type Shape = Dot | Square(side: Int) | Group(shapes: List(Shape))
fn half(n: Int) -> Int
  requires n > 0
  ensures result >= 0
  n // 2
end
fn size(s: Shape) -> Int
  ensures result >= 0
  match s
    Dot -> 0
    Square(n) if n > 0 -> n
    Square(n) -> 0 - n
    Group(shapes) -> fold(shapes 0 fn(total x) = total + size(x))
  end
end
print(map([4 6] half) size(Group([Square(3) Dot])))
```

Everything is `PROVED` here too: `size` calls itself on the parts of `s` only, so it ends.

`Termination` is `PROVED` when each function that calls itself, or that calls
others which come back to it, and each `while`, gets nearer to its end every time:
a whole number that is not below 0 gets smaller, a list gets shorter, or the call
is on a part of the value, like a branch of a tree. A `for` always ends. Write the condition so that
it can be seen: `if n <= 1 then ...` rather than `if n == 0 then ...`, which never
ends for `-1`.

The last line is `FULLY VERIFIED` when everything is `PROVED`, `BROKEN` when a
promise is false, and `NOT FULLY VERIFIED` otherwise, which is not a fault: the
exit code is 1 only for `BROKEN`, or when the file has errors. The report does not
speak of the other errors that can stop a program, of its time or of its
memory. It believes the compiler, the virtual machine and its own rules, which
are tested, not proved.

`--format json` gives the same report to a program. The French name of the
command is `rythme prouver`.

### 7.14 Where the time goes: `rythme profile`

`rythme profile file.ry` runs a program, then says where its time went. For this
file, `primes.ry`:

```rythme
fn is_prime(n)
  for d in 2..n - 1 do
    if n % d == 0 then return false
  end
  true
end

fn primes(limit)
  found = []
  for n in 2..limit do
    if is_prime(n) then found = push(found n)
  end
  found
end

print(len(primes(5000)))
```

`rythme profile primes.ry`:

```text
669

Time of the program: 74.62 ms

  function  calls  its own time        with its calls
  is_prime  4 999      73.65 ms  99 %        73.65 ms   99 %  primes.ry:1
  primes        1       0.66 ms   1 %        74.50 ms  100 %  primes.ry:8

  line          calls      time
  primes.ry:16      3  74.62 ms  100 %  print(len(primes(5000)))
  primes.ry:11  5 668  74.27 ms  100 %  if is_prime(n) then found = push(found n)
  primes.ry:2       0  73.34 ms   98 %  for d in 2..n - 1 do
```

- **calls**: how many times the function was called. It is counted, not estimated.
- **its own time**: spent in the function itself; the functions come in this
  order, and the first one is the one to improve.
- **with its calls**: the same, with everything it calls.
- A **line** shows the time of everything that runs from it: the calls written
  there, or the turns of its loop.

Here, `is_prime` tries every divisor: `if d * d > n then return true` at the top of
its loop makes the program more than ten times faster.

The program does what it does with `rythme run`: same output, same exit code,
same error; its arguments follow the file. The report is on the error output, so
that `rythme profile file.ry > result.txt` keeps the result alone. `--seed N` and
`--sandbox` work as with `run`. The program is slower while it is followed; the
time of this work is not counted. What takes less than half a percent of the time
is left out of the text, not of `--format json`, whose times are in seconds.

What `async` functions do in their tasks is not followed: the time to wait for
them is the one of `await`.

### 7.15 Rythme inside an application

An application for Android, iPhone or Mac, or a program in C, can open a
Rythme program and call its functions; the values travel as JSON. Its own page
says how, with an example in Kotlin and in Swift: [embed.md](embed.md).

### 7.16 How long programs take: `rythme bench`

`rythme bench a.ry b.ry` runs each program several times and shows their
times. Each row after the first says how it compares with the first:

```
  program       time              between
  loop.ry   41.20 ms  40.71 ms – 42.02 ms
  fold.ry   19.87 ms  19.50 ms – 20.66 ms  2.1 times as fast

30 runs of each, start included. The time is the median; 8 runs in 10 are in between.
```

- The time is the one of `rythme run`, from its start to its end. The programs
  run once before the measure, then in turn, so that a computer that is busy
  slows them all. Their input is empty, and what they print is not shown; when
  they do not print the same thing, the report says so.
- `between` goes from the tenth to the ninetieth run in a hundred. When these
  intervals meet, the report says `no clear difference`.
- `--runs N` sets the number of runs (1 to 10000). Without it, there are 5 to
  30 of them: no new round starts after about 3 seconds for each program.
- `--native` also measures the machine code that `rythme build --native` makes
  of each program, on its own row.
- The words after `--` are the arguments of every program. Without a file, at
  the root of a project, `bench` measures the program of the project.
- `--format json` gives the report as JSON
  ([schema](rythme-output.schema.json)), with the time of each run.
  `--against OLD.json` compares with such a report, kept before: each row says
  how the program compares with itself.

The exit code is 0, or 1 when a program stops with an error (it is shown, and
nothing is measured) or is clearly slower than in the report given to
`--against`; 2 for wrong options.

## Appendix A. Grammar

This grammar, in EBNF, describes the syntax accepted by the interpreter.
`{ x }` means zero or more `x`, `[ x ]` means an optional `x`. `NL` is a new
line or `;` (several in a row count as one). Inside `( )`, `[ ]` and `{ }`,
`NL` is ignored, except within a nested block; outside, the continuation rules
of [1.9](#19-new-lines--and-continuation-lines) apply. Trailing commas are
allowed in every comma-separated list.

```text
program      = { NL } { item ( NL | EOF ) } ;
item         = type_def | test_def | use_def | statement ;
statement    = fn_def | binding | change | jump | expression ;

binding      = pattern_atom [ ":" type ] "=" expression ;
change       = NAME ( "+=" | "-=" | "*=" | "/=" ) expression
             | NAME part { part } ( "=" | "+=" | "-=" | "*=" | "/=" ) expression ;
part         = "." MEMBER | "[" expression "]" ;       (* 4.2 *)
jump         = "break" | "continue" ;                  (* in a loop only, 3.20 *)
fn_def       = "fn" NAME [ "?" ] "(" [ parameters ] ")" [ "->" type ]
               [ "if" expression ] body ;
parameters   = parameter { "," parameter } ;
parameter    = pattern [ ":" type ]
             | NAME [ ":" type ] "=" expression ;      (* the last ones, 4.5 *)
body         = "=" expression
             | NL { promise NL } block_end ;
promise      = ( "requires" | "ensures" | "invariant" ) expression ;   (* 4.12 *)
block_end    = { statement NL } [ statement ] "end" ;
type_def     = "type" CTOR [ "(" NAME { "," NAME } ")" ] "=" [ "|" ] variant { "|" variant }
               [ "where" expression ] ;                 (* after the only variant, 4.12 *)
variant      = CTOR [ "(" [ field { "," field } ] ")" ] ;
field        = NAME [ ":" type ] ;
test_def     = "test" PLAIN_TEXT body ;
use_def      = "use" PLAIN_TEXT ;

expression   = or_expr ;
or_expr      = and_expr { "or" and_expr } ;
and_expr     = not_expr { "and" not_expr } ;
not_expr     = "not" not_expr | comparison ;
comparison   = pipe [ ( "==" | "!=" | "<" | "<=" | ">" | ">=" ) pipe ] ;
pipe         = range { "|>" step } ;
step         = primary { "." MEMBER } [ "(" [ arguments ] ")" ] { postfix } ;
range        = sum [ ".." sum ] ;
sum          = product { ( "+" | "-" ) product } ;
product      = unary { ( "*" | "/" | "//" | "%" ) unary } ;
unary        = "-" unary | power ;
power        = primary { postfix } [ "**" unary ] ;
postfix      = "(" [ arguments ] ")" | "[" expression "]" | "?"
             | "." MEMBER ;                         (* 3.8 *)
arguments    = expression { "," expression } ;

primary      = INT | FLOAT | TEXT | SYMBOL | "true" | "false" | NAME | CTOR
             | "(" ")" | "(" expression ")"
             | "[" [ list_item { "," list_item } ] "]"
             | "{" [ record_item { "," record_item } ] "}"
             | "fn" "(" [ parameters ] ")" [ "->" type ] body
             | "if" expression "then" expression [ "else" expression ]
             | "if" expression "then" ( binding | change | jump )   (* as a statement *)
               [ "else" ( expression | binding | change | jump ) ]
             | "if" expression "then" lines
               { "else" "if" expression "then" lines } [ "else" lines ] "end"
             | "match" expression NL case { NL case } NL "end"
             | "for" for_param { for_param } "in" expression "do" loop_body
             | "while" expression "do" loop_body
             | "return" [ expression ]
             | "do" block_end ;
loop_body    = block_end
             | statement ;            (* on the line of "do", without "end" *)
lines        = NL { statement NL } ;
list_item    = [ ".." ] expression ;
record_item  = ".." expression | KEY ":" expression | NAME ;
case         = pattern [ "if" expression ] "->" ( expression | binding | change | jump ) ;
for_param    = pattern_atom [ ":" type ] ;

patterns     = pattern { "," pattern } ;
pattern      = pattern_atom { "|" pattern_atom } ;
pattern_atom = "_" | NAME
             | CTOR [ "(" [ patterns ] ")" ]
             | [ "-" ] INT | [ "-" ] FLOAT | PLAIN_TEXT | SYMBOL | "true" | "false"
             | "(" ")" | "(" pattern ")"
             | "[" [ list_patterns ] "]"
             | "{" [ field_pattern { "," field_pattern } ] "}" ;
list_patterns = ".." [ NAME ] [ "," ]
             | pattern [ "," [ list_patterns ] ] ;
field_pattern = KEY ":" pattern | NAME | ".." ;

type         = CTOR [ "(" type { "," type } ")" ] | NAME "." CTOR
             | NAME | "[" type "]"
             | "{" [ KEY ":" type { "," KEY ":" type } ] "}"
             | "fn" "(" [ type { "," type } ] ")" "->" type ;   (* 4.10 *)

MEMBER       = NAME [ "?" ] | CTOR | keyword | reserved word ;
SYMBOL       = ":" NAME [ "?" ] ;
KEY          = MEMBER | PLAIN_TEXT ;
```

Notes:

- `binding`: when a statement starts with `(`, `[`, `{` or a constructor
  followed by `(`, and the bracket that closes it is followed by `=`, the left
  side is read as a pattern. Otherwise the statement is read as an
  expression, and, if `=` follows, that expression is turned into a pattern:
  only a name, `_`, a constructor without fields and a literal are accepted
  there (E001 otherwise, with a hint for `f(x) = ...`), or a name followed by
  parts, which is a `change` (`xs[0] = ...`, `r.x = ...`).
- `jump`: nothing may follow `break` or `continue` on the same line. In a file
  that uses the word as a name, it is this name.
- `promise`: only at the top of the body of a `fn` (`requires`, `ensures`) or of
  a `for` or a `while` on several lines (`invariant`), and when the file has no
  name that gives the line another meaning.
- `field_pattern`: `..` followed by a name (`{name, ..others}`) is E001.
- `NAME [ "?" ]`: one name only when the `?` touches the name and the rules
  of [1.4](#14-names) say so; otherwise the `?` is the `postfix` operator.
  A `NAME` followed by `?` that is a name (`adult?`) is a `primary` too.
- The forms removed in Rythme 3.0 (`#{` in a text, `unless ... then`, a
  call without parentheses, a block `do |x| ... end` or `{ |x| ... }` after
  a call) are not part of the grammar: the
  interpreter recognizes them only to report E028 and the code to write
  instead ([5.6](#56-error-and-warning-codes)).
- `SYMBOL`: `:` directly followed by a name, except the `:` that follows a
  field name after `{` or `,` ([2.14](#214-symbol)), and the `:` that
  follows a name right after `(` (`fn f(x:Int)`, a type); a `?` that touches the name is
  part of the symbol (`:even?`), never the `postfix` operator.
- `binding` with a type: a statement that starts with a NAME followed by
  `:` is a name with its type, and `=` must follow the type; after a
  bracketed pattern, `:` may come before `=` too.
- `fn_def`, `"fn"` in `primary`: `->` after the parameters is read as the
  type of the result only when `=`, a new line or (for `fn_def`) `if`
  follows the type; otherwise it is E001 (`fn(x) -> x * 2`: functions use
  `=`).
- In `match`, the subject must end on the line of `match`, and the cases may
  be separated by blank lines; `end` may follow the last case on the same
  line. In blocks, `end` may follow the last statement on the same line.
- `then` and `else` may be preceded by new lines; new lines are skipped after
  `then`, `else`, `->`, `=` and every binary operator.
- In `step`, `x |> r.f(a)` calls `r.f`, the field `f` of the record `r` or
  the function `f` of the module `r`, with `x` followed by `a` (see
  [3.6](#36-pipes-)).
- `"." MEMBER` reads a field of a record or of a variant, or a definition of
  a module given by `use`; a call after it calls what it reads
  ([3.8](#38-fields-and-method-calls)).
- Brackets, blocks and other constructs may be nested at most 256 levels
  deep, and an expression may be at most 1000 levels deep, counting each
  operator, call, index and field (E001, see
  [Appendix B](#appendix-b-limits-of-the-implementation)).

## Appendix B. Limits of the implementation

| Limit | Value | Error |
|-------|-------|-------|
| digits of a whole number (Int), in the code, as a result or read by `int` | 100 000 | E023 |
| elements of a list (built by a range, `+`, `..xs`, `repeat`, `flatten`, `flat_map`, `chars`) | 50 000 000 | E023 |
| length of a text (built by `+`, `{...}`, `join`, `replace`, `repeat`, `pad_left`, `pad_right`) | 100 000 000 bytes in UTF-8 | E023 |
| nesting of brackets, blocks and other constructs in the code | 256 levels | E001 |
| depth of an expression: each operator, call, index or field is one level, so `1 + 1 + ...` holds at most 1000 numbers | 1000 levels | E001 |
| texts nested in `{...}` of texts | 32 levels | E001 |
| nested (non-tail) calls | more than 600 000 with `rythme` (a little fewer through functions like `map`), 600 in the playground | E014 |
| steps of `rythme steps`: shown for each expression; in all; depth of an expression being evaluated | 200 (`--max`); 10 000 000; 10 000 levels, 1 200 in the playground | — |
| digits of `round(x digits)` | clamped to −15...15 | — |
| decimals of `text(x decimals)` | 0 to 100 | E023 |
| indentation of `to_json(value indent)` | 0 to 16 spaces | E023 |
| exit codes | 0 to 255 | E023 |

Tail calls and the list functions (`map`, `fold`, `sort`...) do not count as
nested calls, and `parse_json` and `to_json` read and write data nested
hundreds of thousands of levels deep (indented with `to_json(value indent)`,
such data would be too large: E023).
