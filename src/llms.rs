//! The language for AI assistants: `docs/llms.txt` (an index, in the
//! llmstxt.org format) and `docs/llms-full.txt` (the whole language in one
//! text a model reads before writing Rythme), printed by `rythme help llms`.
//!
//! Both are built here from the sources of truth: the table of built-in
//! functions, the keywords and the explanations of the codes, around a part
//! written by hand (the rules, the syntax by example, the mistakes that
//! habits from other languages cause). `tests/llms.rs` fails when the files
//! of `docs/` differ from what this gives (write them again with
//! `rythme help llms > docs/llms-full.txt` and
//! `rythme help llms.txt > docs/llms.txt`), and runs every example.
//!
//! They are in English, whatever the language of the messages: the
//! language models read best, and the names of Rythme are English.

use crate::builtins::{self, Category, BUILTINS};
use crate::help;
use crate::lang::{self, Lang};

/// The address of the files of the repository, for the links.
const REPO: &str = "https://github.com/maxlestage/Rythme/blob/master";

/// Runs `f` with the messages in English.
fn in_english<T>(f: impl FnOnce() -> T) -> T {
    let before = lang::get();
    lang::set(Lang::En);
    let out = f();
    lang::set(before);
    out
}

/// The first sentence of a documentation: up to the first ". ".
fn first_sentence(doc: &str) -> &str {
    let end = doc.find(". ").map_or(doc.len(), |i| i + 1);
    doc[..end].trim_end()
}

/// `docs/llms.txt`: what Rythme is, and links to read (llmstxt.org format).
pub fn index() -> String {
    format!(
        r#"# Rythme

> Rythme is a small programming language with help everywhere: simpler than Python, safe like Rust (no null, no exceptions, values that no function can change), with Rust-style error messages that name the fix. Version {version}. Models do not know it yet: read `llms-full.txt` (the whole language in one file) before writing Rythme, then check the code with `rythme check --format json` and fix it until it is clean.

How to work with Rythme as an AI assistant:

- Read the full reference first: everything differs from Python, JavaScript and Ruby in small ways (`xs[0] = 9` changes what one name is worth, never another name with the same list; a function cannot change the names outside of it, `if` gives a value).
- After writing code, run `rythme check --format json FILE.ry`: each diagnostic has a stable code, a place, help in words and code, and often fixes as text edits.
- `rythme fix FILE.ry` applies the safe fixes; `rythme explain CODE` explains a code; `rythme help NAME --format json` documents a built-in function.
- Run `rythme test --format json` and `rythme run --format json FILE.ry`; repeat until there are no errors.
- `rythme mcp` is a Model Context Protocol server with these tools (run in a sandbox, check, test, format, fix, explain, help, steps).

## Docs

- [Rythme for language models, complete]({REPO}/docs/llms-full.txt): the syntax, every construct with an example, every built-in function, common mistakes from other languages and every error code, in one file
- [Reference manual]({REPO}/docs/reference.md): the precise definition of the language and its tools
- [Rythme and AI assistants]({REPO}/docs/reference.md#710-rythme-and-ai-assistants): JSON output, `rythme fix`, the MCP server and how to add it to Cursor or VS Code
- [JSON output schema]({REPO}/docs/rythme-output.schema.json): the documents printed by `--format json`

## Optional

- [README]({REPO}/README.md): what Rythme is, installation
- [Exercises]({REPO}/docs/exercises/README.md): 36 graded exercises with tests
- [Teaching with Rythme]({REPO}/docs/teaching.md): a course outline, exercises checked and graded automatically (`rythme test --format json`), and a policy for AI assistants in class
- [Examples]({REPO}/examples): small complete programs
- [AGENTS.md]({REPO}/AGENTS.md): how to work on Rythme itself (the interpreter, in Rust)
"#,
        version = crate::VERSION
    )
}

/// `docs/llms-full.txt`: the whole language for a model, in one text.
pub fn full() -> String {
    in_english(|| {
        let mut out = HEAD.replace("{version}", crate::VERSION);
        out.push_str(SYNTAX);
        out.push_str(&builtin_section());
        out.push_str(&keyword_section());
        out.push_str(MISTAKES);
        out.push_str(&code_section());
        out.push_str(TOOLS);
        out
    })
}

fn builtin_section() -> String {
    let mut out = String::from(
        "\n## Built-in functions\n\nAlways available, no import. `f(x y)` can also be written `x.f(y)` or `x |> f(y)`. One line each: signature, then what it does. `rythme help NAME` shows the details and an example.\n",
    );
    for cat in Category::ALL {
        out.push_str(&format!("\n### {}\n\n", cat.title()));
        for b in BUILTINS.iter().filter(|b| b.cat == cat) {
            out.push_str(&format!("- `{}`: {}\n", b.sig, first_sentence(b.en)));
        }
        if cat == Category::Numbers {
            out.push_str("- `pi`: the number π (a value, not a function)\n");
        }
        if cat == Category::Options {
            out.push_str("- `Some(x)`, `None`, `Ok(x)`, `Err(e)`: build an Option or a Result\n");
        }
        if cat == Category::Window {
            out.push_str(WINDOW);
        }
    }
    out.push_str(
        "\nEach function has one name. The Ruby and REBOL names of Rythme 1 were removed in Rythme 2.0 (`rythme fix` rewrites them): ",
    );
    let names: Vec<String> = builtins::REMOVED.iter().map(|r| format!("`{}` → `{}`", r.name, r.shown)).collect();
    out.push_str(&names.join(", "));
    out.push_str(".\n");
    out
}

fn keyword_section() -> String {
    let mut out = String::from("\n## Keywords\n\n");
    for word in help::keywords() {
        if let Some((doc, _, _)) = help::keyword_doc(word) {
            out.push_str(&format!("- `{word}`: {doc}\n"));
        }
    }
    let reserved: Vec<String> = crate::lexer::RESERVED.iter().map(|w| format!("`{w}`")).collect();
    out.push_str(&format!(
        "\nReserved because other languages use them (each gives a message saying what to write instead): {}.\n",
        reserved.join(", ")
    ));
    out
}

fn code_section() -> String {
    let mut out = String::from(
        "\n## Error and warning codes\n\nEvery diagnostic has a stable code; `rythme explain CODE` gives the long explanation with a wrong and a right example. Errors stop the program (or `rythme check`); warnings do not.\n\n",
    );
    for code in help::CODES {
        let title = help::code_title(code).unwrap_or_default();
        out.push_str(&format!("- {code}: {title}\n"));
    }
    out
}

const HEAD: &str = r#"# Rythme {version}: the complete language for AI assistants

> Rythme is a small language: no function changes the value it is given, a name can get a new value, or a new value for one part of it, the loops are `for` and `while`, there is no null and no exceptions, and `if` can give a value. Files end with `.ry`; `rythme file.ry` runs one. This file is the whole language in one text: read it all before writing Rythme. Every example here runs as shown (`rythme help llms` prints this file; it is generated from the sources of Rythme and tested).

Work in a loop: write the code, run `rythme check --format json file.ry`, apply the fixes it gives (or `rythme fix file.ry`), read the help of each diagnostic, run `rythme test --format json`, and repeat until there are no errors (`rythme verify --format json file.ry` says which promises are proved). Never guess a function name: they are all listed below.

## The rules that differ from Python, JavaScript and Ruby

1. Two loops: `for x in xs do ... end` runs its body once for each element, and `while condition do ... end` repeats it while the condition is true. Both run in the code they are written in: the body may give new values to the names around it (`total += x`). A loop whose body follows `do` on the same line is complete without `end` (`for x in xs do print(x)`). The name of a `for` may be a pattern (`for [i x] in enumerate(xs) do`, `for {name age} in people do`); a dict gives two names (`for key value in ages do`). `break` leaves the nearest loop and `continue` goes on with its next turn; each is written alone, on its line or after `then` (`if x > 9 then break`), gives no value, and does not work from a function given to `each` or `map` (error E016). To compute a value from a whole list, `map`, `filter`, `fold`, `sum` and ranges (`1..10`) are shorter than a loop.
2. Values never change, names do. After `x = 1`, the lines `x = 2`, `x = x + 1` or `x += 1` (also `-=`, `*=`, `/=`) give the name a new value; there is no `x++`. A part of a value is changed through its name: `p.age = 37`, `xs[0] = 9`, `d["k"] = 2`, `game.player.score += 1`, `grid[y][x] = 1`. It means exactly that the name gets a new value (`p = {..p age: 37}`, `xs = set_at(xs 0 9)`, `d = put(d "k" 2)`): after `ys = xs`, the line `xs[0] = 9` leaves `ys` as it was. An index must exist (error E007): add to a list with `xs += [x]`. Functions such as `push(xs 4)`, `put(record "k" v)` or `set_at(xs 0 9)` give a new value and leave the old one as it was: give it to the name (`xs = push(xs 4)`). A function, named or anonymous, cannot change a name defined outside of it (error E011): it gives the new value back, and the code that calls it keeps it (`score = hit(score)`). A function reads the top-level names when it runs (their current values); an anonymous function made inside a function keeps the values that the names of that function had when it was made.
3. `return value` leaves a function early, from an `if` or a loop; otherwise the last expression of a function is its result, without `return`. To stop early with an error, give back `Err(...)` and use `?`.
4. No null: a value that may be missing is `Some(x)` or `None` (an Option); an operation that may fail gives `Ok(x)` or `Err(message)` (a Result). Handle them with `match`, `unwrap_or`, or `?`.
5. No exceptions: errors are values (`Err(...)`); `fail("message")` stops the whole program.
6. `if` gives a value: `sign = if x > 0 then "positive" else "other"`. To do something or nothing, leave out `else`: `if x > 0 then print(x)` (when the value is used, a missing `else` is error E019). Such a branch, or a case of a `match`, may give a name a new value: `if x > best then best = x`. On several lines, each branch holds statements and one `end` closes the whole `if ... else if ... else ... end`. Chain with `else if` (not `elif`).
7. Functions: `fn name(x) = expression` on one line, or `fn name(x)` with the body on the next lines, finished by `end`. The last parameters may have a default value, computed at each call that needs it: `fn greet(name greeting = "Hello") = "{greeting} {name}"`, called `greet("Ada")` or `greet("Ada" "Hi")` (there are no named arguments; a function with several definitions has no default values). Anonymous: `fn(x) = x * 2`. Not `def`, `function`, `lambda` or `=>`.
8. Texts are written with `"` and put values in with braces: `"total: {x}"`. No f-strings, no `%` or `.format`, `+` joins a text and a number into a text (`"age: " + 36` is `"age: 36"`), nothing else: `"3" * 2` and `"a" + true` are errors.
9. Logic is written with words: `and`, `or`, `not`. Equality: `==` and `!=` (not `===`, `<>`). Booleans are `true` and `false` (lowercase).
10. No braces or colons for blocks: a function body, `match`, `for` and `do` end with `end`.
11. One way to write each thing (Rythme 3.0). A call always has parentheses: `print(x)`, never `print x`. A function without a name is always `fn(x) = ...`, given inside the parentheses of the call: `xs.map(fn(x) = x * 2)`. `value.f(args)` calls `f(value args)` when the value has no field `f`: `xs.map(f)` is `map(xs f)`, `"hi".upper()` is `upper("hi")`, `xs.len` is `len(xs)`; `xs |> map(f)` is the same too. No blocks `do |x| ... end` or `{ |x| ... }`, no `unless` (write `if not`), no `#{x}` in a text (write `{x}`): `rythme fix` rewrites them.
12. Choose by shape with `match value ... end` and cases `pattern -> result`.
13. Records are `{name: "Ada" age: 36}`; read with `p.name`; `p.age = 37` changes a field of the name `p`, and `{..p age: 37}` gives a changed copy. Your own types: `type Shape = Circle(radius) | Rect(w h)`. No classes, no `self`, no `new`.
14. Tests are part of the language: `test "name" = assert_eq(actual expected)`, run by `rythme test`.
15. Several files: `use geometry` (the file `geometry.ry`), then `geometry.area(2)`. Names starting with `_` stay private to their file. No `import`.
16. Comments start with `#`; `##` above a function or a type documents it.
17. Commas between elements are optional, as in REBOL, and `rythme fmt` leaves them out: `[1 2 3]`, `f(a b)`, `{name: "Ada" age: 36}`, `fn add(a b)`, `print(x y)`. A space separates the elements, with or without commas: a `-`, `[`, `(` or `..` after a space starts a new one. `[x -1]` is two values and `[x - 1]` or `[x-1]` one; `[xs [0]]` is two lists and `[xs[0]]` an index; `f(g (x))` gives `f` two arguments and `f(g(x))` one; `[0 ..rest]` inserts a list. Elsewhere (`y = x -1`) it is one value, with a warning (W012): write `x - 1`, `xs[0]`, `f(x)`. Values are shown the same way, as they are written in code, without commas: `print([1 2])` shows `[1 2]`, `print([1 -2])` shows `[1 -2]`.
"#;

const SYNTAX: &str = r#"
## The language by example

Each example is a whole program; the block after it is what it prints.

### Values, names and texts

```rythme
name = "Ada"
age = 36
print("Hello, {name}! Next year: {age + 1}")
big = 2 ** 100
print(big 7 / 2 7 // 2 7 % 2)
print(type_of(3.5) type_of("x") type_of([1]) type_of(:ok))
```

```text
Hello, Ada! Next year: 37
1267650600228229401496703205376 3.5 3 1
Float Text List Symbol
```

Whole numbers (`Int`) have no limit; `/` gives a `Float`, `//` a whole division. Texts are `Text`, with `{...}` inside to insert any expression (`\{` for a brace). A text may span several lines.

### Functions

```rythme
fn square(x) = x * x
fn describe(n)
  kind = if n % 2 == 0 then "even" else "odd"
  "{n} is {kind}"
end
print(square(4) describe(7))
fn fib(0) = 0
fn fib(1) = 1
fn fib(n) = fib(n - 1) + fib(n - 2)
fn sign(n) if n < 0 = "negative"
fn sign(0) = "zero"
fn sign(_) = "positive"
print(fib(10) sign(-3) sign(0))
double = fn(x) = x * 2
print(double(21))
fn adult?(person) = person.age >= 18
print(adult?({age: 20}))
```

```text
16 7 is odd
55 negative zero
42
true
```

Several definitions of a function are tried in order (patterns as parameters, `if` for a condition). A name may end with `?`.

### Lists, pipes and functions

```rythme
xs = [3 1 2]
print(xs[0] xs[-1] len(xs) xs + [9] [0 ..xs])
print(xs |> map(fn(x) = x * 10) |> sort)
print(xs |> filter(fn(x) = x > 1) |> sum)
print(fold(xs 0 fn(acc x) = acc + x))
print(1..5 ((1..10) |> step_by(3)))
squares = xs |> map(fn(x) = x * x)
print(squares)
for x in xs do
  print("item {x}")
end
print(xs |> filter(fn(x) = x >= 2))
```

```text
3 2 3 [3 1 2 9] [0 3 1 2]
[10 20 30]
5
6
[1 2 3 4 5] [1 4 7 10]
[9 1 4]
item 3
item 1
item 2
[3 2]
```

`x |> f(y)` is `f(x y)`. A function without a name, `fn(x) = ...`, is given like any other value.

### Going through a list: `for`

```rythme
for x in [3 1 2] do
  print("item {x}")
end
for [i name] in enumerate(["Ada" "Alan"]) do print("{i}: {name}") end
people = [{name: "Ada" age: 36} {name: "Alan" age: 41}]
for {name age} in people do
  print("{name} is {age}")
end
for name age in dict([["Ada" 36]]) do print(name age)
total = 0
for i in 1..3 do total += i * i
print(total)
n = 27
steps = 0
while n != 1 do
  n = if n % 2 == 0 then n // 2 else 3 * n + 1
  steps += 1
end
print(steps)
fn first_negative(xs)
  for [i x] in enumerate(xs) do
    if x < 0 then return i
  end
  -1
end
print(first_negative([3 -1 -2]))
```

```text
item 3
item 1
item 2
0: Ada
1: Alan
Ada is 36
Alan is 41
Ada 36
14
111
1
```

The body of `for x in xs do ... end` runs once for each element of a list, a dict (two names: the key and the value) or a set; `while condition do ... end` repeats its body while the condition is true (E005 if it is not `true` or `false`). Both give `()`, and their body may give new values to the names of the code around the loop. When the body follows `do` on the same line, no `end` is written. `return value` leaves the function the loop is in. To build a value, `map`, `filter` or `fold` are often shorter; to stop early, `find`, `take_while`, or `return` in a function. `for x in 5` is error E005, and `for` must be followed by `in` and `do` (E001); a body on the following lines is closed by `end` (E020).

### Conditions, `match` and patterns

```rythme
fn size(n) = if n < 10 then "small" else if n < 100 then "medium" else "large"
print(size(5) size(50) size(500))
fn describe(x) = match x
  0 -> "zero"
  1 | 2 | 3 -> "small"
  4..9 -> "a few"
  n if n < 0 -> "negative"
  _ -> "many"
end
print(describe(2) describe(7) describe(-1) describe(40))
fn first_two(list) = match list
  [] -> "empty"
  [x] -> "only {x}"
  [x y ..rest] -> "{x} and {y}, then {len(rest)} more"
end
print(first_two([]) first_two([1]) first_two([1 2 3 4]))
fn greet(name)
  if name == "" then
    "nobody"
  else
    "hi {name}"
  end
end
print(greet("Bo"))
n = 7
if n > 5 then print("n: " + n)
if n > 5 then
  half = n / 2
  print(half)
end
```

```text
small medium large
small a few negative many
empty only 1 1 and 2, then 2 more
hi Bo
n: 7
3.5
```

### Records and your own types

```rythme
ada = {name: "Ada" born: 1815}
older = {..ada born: 1816}
print(ada.name older keys(ada))
{name born} = ada
print("{name} was born in {born}")
type Shape = Circle(radius) | Rect(width height)
fn area(shape) = match shape
  Circle(r) -> 3 * r * r
  Rect(w h) -> w * h
end
print([Circle(1) Rect(2 3)] |> map(area))
print(Circle(2).radius)
```

```text
Ada {name: "Ada" born: 1816} ["name" "born"]
Ada was born in 1815
[3 6]
2
```

`rythme check` reports a `match` that forgets a shape.

### Errors are values: Option, Result and `?`

```rythme
fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)
match divide(10 4)
  Ok(x) -> print("result: {x}")
  Err(e) -> print("error: {e}")
end
fn average(a b)
  x = parse_float(a)?
  y = parse_float(b)?
  Ok((x + y) / 2)
end
print(average("1" "2") average("1" "x"))
print(unwrap_or(first([]) 0) get([1 2] 5) parse_int("42"))
```

```text
result: 2.5
Ok(1.5) Err("\"x\" is not a number")
0 None Ok(42)
```

`?` takes the value out of `Ok(x)` or `Some(x)`, or stops the function and gives back the `Err`/`None`.

### Several steps, recursion

```rythme
total = do
  a = 10
  b = 20
  a + b
end
print(total)
fn count_down(0) = "liftoff"
fn count_down(n) = count_down(n - 1)
print(count_down(100000))
fn sum_to(n acc) = if n == 0 then acc else sum_to(n - 1 acc + n)
print(sum_to(1000 0))
```

```text
30
liftoff
500500
```

A recursive call as the very last step can repeat without limit.

### Promises, checked while the program runs

```rythme
fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end
fn sum_of_squares(xs: List(Int)) -> Int
  ensures result >= 0
  sum = 0
  for x in xs do
    invariant sum >= 0
    sum += x * x
  end
  sum
end
type Age = Age(value: Int) where value >= 0
print(half(4) sum_of_squares([3 -4]) Age(36))
```

```text
2 25 Age(36)
```

They are optional. `requires` and `ensures` are the first lines of a function that ends with `end` (one definition; an `async fn` may have them), `invariant` the first lines of a loop on several lines, `where` follows the only constructor of a type. The condition only computes, with built-in functions, not with those of the program; `result` is what the function gives. A false one stops the program (error E029); they are never switched off. For a value that comes from a person or a file, check it first and give an `Err` instead. `rythme verify file.ry` says which promises are `PROVED` for every value, only `CHECKED` while running, or `BROKEN` (it follows whole numbers, lengths of lists and texts, records, dictionaries and Options: write the types of the parameters).

### Tests

```rythme
fn add(a b) = a + b
test "adds" = assert_eq(add(1 2) 3)
test "several checks"
  assert_eq(add(0 0) 0)
  assert(add(1 1) > 1 "positive")
end
print(add(2 2))
```

```text
4
```

`rythme test file.ry` (or `rythme test` in a project, or `rythme test folder/`) runs the tests; running the file does not.

`rythme profile file.ry` says which functions and which lines take the time of a program that is slow; `rythme bench a.ry b.ry` says which program is faster.

### Several files and projects

In `geometry.ry`: `fn area(r) = r * r` (names starting with `_` stay private). In `main.ry`: `use geometry` then `print(geometry.area(2))`. Also `use shapes/circle` (a folder) and `use "lib.ry" as l`. `rythme new name` creates a project (`rythme.toml`, `src/main.ry`, `tests/`); `rythme run`, `rythme test` and `rythme check` then work without a file name.

Packages: a dependency in `rythme.toml` comes from git (`NAME = { git = "https://...", tag = "v1.0.0" }`) or a folder (`NAME = { path = "../NAME" }`); `rythme install` installs it, then `use NAME/file` uses its file `src/file.ry`. There is no public registry of packages for now: `rythme search WORDS` and `rythme add NAME` need `registry = "https://..."` in `rythme.toml` or the variable `RYTHME_REGISTRY`. Never invent a package.

### Written types (optional)

`fn area(width: Int height: Int) -> Int = width * height`, `total: Float = 0.0`, `List(Int)` or `[Int]`, `Option(Text)`, `Result(Int Text)`, `{name: Text}`, `fn(Int) -> Int`. They are never needed; `rythme check` verifies them (E027). A type may take types: `type Tree(a) = Leaf | Node(left: Tree(a) value: a right: Tree(a))`, then `fn total(t: Tree(Int)) -> Int`; fields keep their names, and a type variable is one lowercase letter (`a`, never `item` or `T`).

### Input and output

`print(a b)` writes a line; `input("prompt")` reads one; `input_lines()` reads all of the standard input; `args()` and `options()` give the command line; `read_file(path)` and `write_file(path text)` give a `Result`; `exit(code)` stops. Other programs: `run("git log -3")` or `run(["python3" "plot.py" "my data.csv"] {seconds: 10})` gives `Ok(its output)` or `Err(why)`, never through a shell; `ask("mean.py" [1 2 3])` sends a value and receives one in JSON.
"#;

/// How a program with a window is written, after the functions of windows.
const WINDOW: &str = r##"
A window program is data and functions, in the style of Elm: a first state, `step(state event)` (any name but `update`, a built-in function) that gives the next state, and `draw(state)` (a list of shapes) or `view(state)` (widgets). `step` gives `:quit` to stop. Events of `play`: `{tick: seconds keys: [...]}`, `{key: "a"}` or `{key: :left}`, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`, `{move: {x y}}`. With `events: [...]` in the settings, `play` and `app` run without a window and give `Ok(last state)`: test them that way, and check pictures with `render` and `pixel`.

```rythme
type Msg = More | Less
fn step(n message) = match message
  More -> n + 1
  Less -> n - 1
end
fn view(n) = [label("Count: {n}") row([button("+" More) button("-" Less)])]
print(app({events: [{click: {x: 20 y: 60}} {click: {x: 20 y: 60}}]} 0 step view))
fn fall(y event) = match event
  {tick} -> y + 100 * tick
  _ -> y
end
fn draw(y) = [rect(0 0 200 200 :navy) circle(100 y 10 :yellow)]
print(play({width: 200 height: 200 fps: 10 events: [:tick :tick]} 0.0 fall draw))
print(pixel(render(200 200 draw(50)) 100 50))
```

```text
Ok(2)
Ok(20.0)
Some("#fdd835")
```
"##;

const MISTAKES: &str = r#"
## Habits from other languages, and the Rythme way

| Wrong (other languages) | Right in Rythme |
|---|---|
| `for x in xs: print(x)` / `xs.forEach(...)` | `for x in xs do print(x)` |
| `for i in range(10)` | `for i in 0..9 do ... end` (`1..10` includes both ends) |
| `for i, x in enumerate(xs)`, `for k, v in d.items()` | `for [i x] in enumerate(xs) do ... end`, `for k v in d do ... end` |
| `total = 0; for x in xs: total += x` | `total = 0`, then `for x in xs do total += x`; or `total = sum(xs)` |
| `while n > 0: ...` | `while n > 0 do ... end` |
| `if x > 9: break`, `continue` | `if x > 9 then break`, `continue` (in a `for` or a `while`, not in a function given to `each`) |
| `def f(x, n=2):` | `fn f(x n = 2) = ...` |
| `x++` | `x += 1` |
| `global score`, a function that changes an outer variable | give the new value back: `score = hit(score)` (E011) |
| `xs.append(4)` / `xs.push(4)` alone on a line | `xs = push(xs 4)` (the result is a new list; W008 warns when it is lost) |
| `xs[0] = 9` in a function, to change the list of the caller | give the new list back: `xs = f(xs)`; `xs[0] = 9` only changes the name `xs` |
| `return x` on the last line | just `x` (`return x` is for leaving earlier) |
| `def f(x):` / `function f(x) {` / `const f = (x) => ...` | `fn f(x) = ...` or `fn f(x)` ... `end` |
| `lambda x: x * 2` / `x => x * 2` | `fn(x) = x * 2` |
| `null`, `nil`, `None` as "nothing", `undefined` | `None` (with `Some(x)`): an Option |
| `try: ... except: ...`, `throw` | `Ok(x)` / `Err(e)` and `match`, `?`; `fail("...")` stops the program |
| `if x > 0:` / `if (x > 0) { ... }` | `if x > 0 then ... else ...` |
| `elif` / `elsif` | `else if` |
| `a ? b : c` | `if a then b else c` |
| `&&`, `\|\|`, `!x` | `and`, `or`, `not x` |
| `===`, `<>` | `==`, `!=` |
| `True`, `False` | `true`, `false` |
| `f"hi {name}"`, `"hi %s" % name`, `"hi " + name + "!"` with numbers | `"hi {name}"` |
| `len(xs)` / `xs.length` / `xs.size()` | `len(xs)` or `xs.len` (`length` and `size` were removed in Rythme 2.0) |
| `str(3)` / `String(3)` / `3.toString()` | `text(3)` |
| `int("3")` that may fail | `parse_int("3")` gives `Ok(3)` or `Err(...)`; `int(3.7)` cuts a number |
| `s.toUpperCase()`, `s.strip()` | `upper(s)`, `trim(s)` |
| `", ".join(xs)` | `join(xs ", ")` |
| `s.split(",")` | `split(s ",")` |
| `d["key"]` on a missing key, `d.get("k", 0)` | `get(d "key")` gives an Option: `unwrap_or(get(d "key") 0)` |
| `{"a": 1}` as a dictionary with any keys | a record `{a: 1}` for names, or `dict([["a" 1]])` |
| `class Point: ...` | `type Point = Point(x y)` or a record `{x: 1 y: 2}` |
| `import math`, `import csv`, `import json` | nothing: `sqrt`, `csv_parse`, `parse_json`... are built in |
| `subprocess.run(["ls"])`, `system("ls")` | `run(["ls"])` (a `Result`); with what only a shell knows: `run(["sh" "-c" "ls > list.txt"])` |
| `import shop` / `require "shop"` | `use shop` (a file `shop.ry`), then `shop.f(...)` |
| `print("a", end="")` | `print("a")` writes a line; build the text first |
| `switch x { case 1: ... }` | `match x` with `1 -> ...` cases, then `end` |
| `x: 10`, `%notes.txt`, `'ok` (REBOL) | `x = 10`, `"notes.txt"`, `:ok` |
| `either c [a] [b]`, `func [x] [x * 2]` (REBOL) | `if c then a else b`, `fn(x) = x * 2` |
| `{ ... }` for a block | `do ... end` |
| `puts "hi"`, `#{x}` in a text, `unless c` (Ruby) | `print("hi")`, `{x}`, `if not c` |
"#;

const TOOLS: &str = r#"
## Commands for the loop

- `rythme file.ry [args]` or `rythme run file.ry`: check, then run. Add `--format json` for one JSON document with `stdout`, `stderr`, `exit_code` and the `diagnostics`; `--sandbox` keeps the program away from files, folders, environment variables, the network and other programs; `--watch` runs it again when one of its files changes.
- `rythme check --format json file.ry ...`: every error and warning, without running. Each diagnostic: `code` (stable), `severity`, `message`, `file`, `range` (lines and columns from 1, end excluded), `labels`, `notes`, `help` (what to write), `fixes` (`title`, `safe`, `edits` with `range` and `new_text`). Exit code 0 when there are no errors.
- `rythme fix file.ry`: applies the safe fixes until none is left; `--dry-run` shows the diff; `--all` also applies the guesses (misspelt names).
- `rythme test --format json [file.ry | folder]`: each test with `passed` and its `failure`.
- `rythme explain E003` (`--format json`): the long explanation of a code.
- `rythme help map` (`--format json`): the documentation of a built-in function, a keyword or a topic; `rythme help builtins` lists them all.
- `rythme fmt file.ry`: the official layout. `rythme steps file.ry "expr"`: the evaluation step by step.
- `rythme mcp`: the same tools for AI assistants, as a Model Context Protocol server (stdio).

Exit codes: 0 success, 1 an error in the program or a failed test, 2 a wrong use of the command, or the code given to `exit(code)`.
"#;
