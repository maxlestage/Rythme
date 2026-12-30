# Rythme

**Simpler than Python, with one way to write each thing: a small
programming language with help everywhere.**
Programs are files ending in `.ry`. The interpreter is written in Rust.

Rythme is for scripts, files, data and tools, not only for websites. It works
with your programs in Python, Go, Rust or Shell: it starts them, gives them
values and reads their answers (`rythme help other_languages`).

*[Version française →](README.fr.md) · [En español →](README.es.md) · [Auf Deutsch →](README.de.md) · [Em português →](README.pt.md) · [中文 →](README.zh.md) · [In italiano →](README.it.md) · [日本語 →](README.ja.md)*

## Start in 1 minute

**1. Install** it (Linux and macOS):

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

On Windows, in PowerShell:

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**2. Write** `hello.ry`:

```rythme
name = input("Your name? ")                  # asks, and waits for the answer
age = int(input("Your age? "))               # `int` reads a number in the answer
print("Hello {name}! In 10 years: " + (age + 10))

if age >= 18 then print("adult")             # adult

total = 0
for x in [1 2 3] do total += x               # a loop on one line needs no `end`
print(total)                                 # 6
```

**3. Run** it: `rythme hello.ry`. If something is wrong, the error says where, why, and how to fix it.

**4. Learn**: `rythme learn` is a short course that corrects what you type, `rythme help` the short help, `rythme help essentials` the functions most programs need. Nothing to install: the [playground](https://maxlestage.github.io/Rythme/) runs Rythme in your browser.

**Next:** [the manual](docs/reference.md) · [the examples](examples/) · [Facile, for the web](https://github.com/maxlestage/Facile) (`rythme install facile`)

## Why Rythme?

```rythme
# Functions are values: give one to another, step after step.
fn square(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # keep the even numbers
  |> map(square)          # square each one
  |> sum                  # add them up
  |> print                # 20
```

- **Simpler than Python.** 18 keywords (Python has 35). No classes, no
  `null`, no exceptions: fewer concepts to learn, fewer bugs to chase. And
  what a beginner expects works: `total = total + 1` or `total += 1` changes
  a name, `xs[0] = 9` a part of its value, `for` and `while` repeat, `break`
  leaves a loop, `return` a function.
- **One way to write each thing.** A call always has parentheses
  (`print("hi")`), a function without a name is always `fn(x) = x * 2`, a
  value goes from step to step with a chain (`xs.filter(is_even).sum`) or
  with `|>`, one step per line, and a loop is
  `for x in xs do ... end`. What you read in someone else's code is what you
  learned.
- **Easy coming from Ruby.** Names ending with `?` for your own questions
  (`fn adult?(p) = ...`), symbols (`:ok`), `do ... end`. `rythme help ruby`
  gives the Rythme way of writing what you know from Ruby, and a Ruby habit
  (`xs.each do |x|`, `unless`, `"#{name}"`) gets an error that shows what to
  write; `rythme fix` rewrites it for you.
- **As few words as REBOL.** One word reads a file or a web page
  (`read("notes.txt")`, `read("https://example.com")`), `write_file` writes
  it back, and `rythme help rebol` shows what is the same and what is
  different. And no commas needed: `[1 2 3]`, `f(a b)`,
  `{name: "Ada" age: 36}`.
- **Works with your other programs.** `run("git log -3")` starts a program
  and gives what it wrote; `ask("mean.py" [1 2 3])` sends a value to a program
  in Python, Go, Rust, Shell or JavaScript, and reads its answer. Files, CSV,
  JSON, dates, regexes and the web need nothing to install.
- **Values you can trust.** `xs[0] = 9` gives a new value to the name `xs`,
  never to another name, and a function cannot change the names outside of
  it: what you gave to a function is still what you had. Functions are values, every `if` and
  `match` is an expression, and recursion in tail position never runs out
  of stack.
- **Safe like Rust.** No `null`: a missing value is an `Option` (`Some(x)` or
  `None`). No exceptions: an operation that may fail returns a `Result`
  (`Ok(x)` or `Err(e)`), and `?` passes errors on. Algebraic types, pattern
  matching, a checker that warns about forgotten cases, whole numbers that
  never overflow.
- **Help everywhere, at all times.**
  - Every error says *where* it is, *why*, and *how to fix it*, the way Rust
    does, and suggests the right name when you make a typo.
  - Coming from another language? `null`, `x++`, `&&`, `def`, `class`,
    `elif`... each gets an explanation of the Rythme way, and
    `rythme help python` (or `ruby`, `javascript`) shows both side by side.
  - The program is checked **before** it runs: all the unknown names, wrong
    numbers of arguments, operations on the wrong kinds of values
    (`"3" * 2`, `len(5)`, a misspelled field), calls that always fail
    (`area("big")` when `area` multiplies its parameter) and forgotten cases
    are reported at once.
  - `rythme explain E003` explains any error code in detail, with examples.
  - `rythme help`, `rythme help map`, `help(x)` in code, `:doc` in the REPL,
    `rythme learn` for a course, one small step at a time.
  - Inside your editor: the problems as you type, the documentation under
    the mouse, completion, go to definition, rename (`rythme lsp`, the
    language server, for VS Code, Neovim, Helix, Emacs...).
  - Every message, every piece of documentation exists in **English, French,
    Spanish, German, Portuguese, Chinese, Italian and Japanese** (`--lang fr`,
    `--lang es`, `--lang de`, `--lang pt`, `--lang zh`, `--lang it`, `--lang ja`,
    or automatically from your system language).

Here is what a mistake looks like:

```
error[E003]: unknown name `agee`
 --> report.ry:3:19
  |
3 |   print("age: " + agee)
  |                   ^^^^ not defined
  |
  = help: did you mean `age`?
  = more about this error: `rythme explain E003`
```

```
error[E001]: `null` is not used in Rythme
 --> search.ry:3:3
  |
3 |   null
  |   ^^^^ comes from another language
  |
  = help: Rythme has no null: use `None` for "no value" and `Some(x)` for a value
  = more about this error: `rythme explain E001`
```

## Try it in your browser

The website <https://maxlestage.github.io/Rythme/> has a playground that runs
the real interpreter, compiled to WebAssembly ([`playground/`](playground)):
edit code, run it, check it, run tests, format it, read the help, in English,
French, Spanish, German, Portuguese, Chinese, Italian or Japanese, without installing anything. The website also installs as an app
(a Progressive Web App) and works offline, playground included. Its menu offers color
themes (Auto, Light, Dark, High contrast, Sepia, Tempo), and no page scrolls
sideways, from a 320px phone to a wide screen.

The [`site/`](site) folder is the website of Rythme (home, tour of the
language, examples, playground, guide for teachers, install and tools,
reference, packages, Rythme at work and exercises, in eight languages),
written in Rust with Paquets.

## Install

Rythme has its own installers: nothing else to install, no Rust, no cargo.
They download the ready-to-use program, then check its SHA-256 checksum.

**Linux and macOS** (x86_64 and arm64): the script downloads the program of
the latest version, checks its SHA-256 checksum and puts it in `~/.local/bin`.

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

Options after `sh -s --`: `--dir /usr/local/bin` (another folder),
`--version v1.1.0` (another version); `--help` lists them.

**Windows** (PowerShell): the program goes in
`%LOCALAPPDATA%\Programs\Rythme\bin`, added to your `PATH`.

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

Set `RYTHME_INSTALL_DIR` or `RYTHME_VERSION` before, or run the downloaded
file: `.\install.ps1 -Dir C:\Tools -Version v1.1.0 -NoModifyPath`.

**By hand:** the programs of the latest version, with their checksums in
[`SHA256SUMS`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/SHA256SUMS):
[`rythme-linux-x86_64.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-linux-x86_64.tar.gz),
[`rythme-linux-arm64.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-linux-arm64.tar.gz),
[`rythme-macos-arm64.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-macos-arm64.tar.gz),
[`rythme-macos-x86_64.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-macos-x86_64.tar.gz),
[`rythme-windows-x86_64.zip`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-windows-x86_64.zip),
[`rythme-windows-arm64.zip`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-windows-arm64.zip).
Extract `rythme` (`rythme.exe` on Windows) and put it in a folder of your
`PATH`.

**In WebAssembly**, outside of a browser: [`rythme-wasm.tar.gz`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-wasm.tar.gz) holds `rythme.wasm`, which
[wasmtime](https://wasmtime.dev) runs: `wasmtime --dir . rythme.wasm hello.ry`. And `rythme build --for wasm hello.ry` makes one
file of your own program, for every system.

**In an application** for Android, iPhone or Mac: [`rythme-android.aar`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-android.aar) and
[`rythme-swift.zip`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-swift.zip) run Rythme programs from Kotlin, Java or Swift. [How](docs/embed.md).

**Facile**, the web framework of Rythme, is installed by Rythme itself, its
program ready to use as well:

```sh
rythme install facile
```

**From the source**, for those who have [Rust](https://rustup.rs) (any recent
stable version):

```sh
cargo install --git https://github.com/maxlestage/Rythme rythme   # the latest code
```

Or from a clone of this repository:

```sh
cargo build --release        # the program is target/release/rythme
cargo install --path .       # or install it in your PATH
```

## Use

| Command                     | What it does                                   |
|-----------------------------|------------------------------------------------|
| `rythme`                    | interactive mode: type code, see the result    |
| `rythme hello.ry`           | run a program (`rythme run hello.ry` also works; `rythme run --seed 42 hello.ry`: the same draws of `random` every time) |
| `rythme run --watch hello.ry` | run it again each time you save one of its files |
| `rythme check hello.ry`     | find problems without running the program      |
| `rythme verify hello.ry`    | say which promises (`requires`, `ensures`...) are proved, without running the program |
| `rythme profile hello.ry`   | say where a program spends its time: the functions and the lines that take the most |
| `rythme bench a.ry b.ry`    | say how long programs take, and which one is faster |
| `rythme fix hello.ry`       | apply the safe fixes of those problems (`--dry-run`: only show the diff) |
| `rythme test hello.ry`      | run the tests written in the file (also a folder: `rythme test .`, with `--filter NAME`, `--watch`) |
| `rythme fmt hello.ry`       | give the code its official layout (also a folder: `rythme fmt .`) |
| `rythme fmt --check .`      | list the files to format, without changing them (for CI) |
| `rythme doc hello.ry`       | its documentation from the `##` comments, in Markdown (`--html`: one web page) |
| `rythme new hello`          | a new project: `rythme.toml`, `src/`, `tests/`; then `rythme run`, `rythme test`... without a file |
| `rythme install`            | download the dependencies of `rythme.toml` (git, folders or a registry), and write `rythme.lock` |
| `rythme search vectors`     | find packages on a [registry](docs/reference.md#711-packages-and-the-registry) that you choose (there is no public one for now); `rythme add mathlib` adds one to the project, `rythme update` takes the newest versions, `rythme login` then `rythme publish` shares yours |
| `rythme build hello.ry`     | one executable that runs the program on a computer without Rythme (`--for windows-x86_64`: for another system; `--native`: machine code, faster when it calculates a lot; [manual](docs/reference.md#712-one-program-to-give-away-rythme-build)) |
| `rythme help [topic]`       | help on a topic or a function                  |
| `rythme help --all`         | every command and every topic (`rythme help` alone: the short help) |
| `rythme explain E003`       | explain an error code                          |
| `rythme learn`              | a course in 14 short lessons, corrected at once |
| `rythme exercise`           | [36 graded exercises](docs/exercises/README.md): `list`, `start 1`, `check FILE` |
| `rythme steps fib.ry "fib(4)"` | the calculation step by step: `fib(4)` → `fib(3) + fib(2)` → ... |
| `rythme debug fib.ry`       | the debugger: `break 12`, `run`, `next`, `step`, `where`, `print n * 2` ([manual](docs/reference.md#79-the-debugger-rythme-debug)) |
| `rythme -e 'print(1 + 2)'`  | run a piece of code                            |
| `rythme lsp`                | language server, started by your editor ([editors](editors)) |
| `rythme mcp`                | server for AI assistants ([below](#ai-assistants)) |
| `rythme test --help`        | the usage and the options of any command, in your language |
| `rythme completions bash`   | completion of the commands for bash, zsh, fish or PowerShell; `rythme man`: the manual page |

Add `--lang` and a language (`en`, `fr`, `es`, `de`, `pt`, `zh`, `it` or `ja`) before the
command to choose the language of the messages, or set `RYTHME_LANG`.

## The language in two minutes

```rythme
# Names and values
name = "Ada"
born = 1815
print("{name} was born in {born}")       # {...} inserts a value

# A name can get a new value; `for` and `while` repeat
total = 0
for n in [1 2 3] do total += n            # on one line: no `end`
while total < 100 do
  total *= 2
end
for n in [4 8 -1 5] do
  if n < 0 then break                     # leaves the loop (`continue`: next turn)
  print(n)
end

# Functions
fn double(x) = x * 2
fn greet(name greeting = "Hello")         # `greeting` may be left out
  message = "{greeting}, {name}!"
  print(message)                          # the last line is the result
end

# `return` leaves a function early
fn first_big(xs)
  for x in xs do
    if x > 100 then return Some(x)
  end
  None
end

# One definition per case, tried in order
fn fib(0) = 0
fn fib(1) = 1
fn fib(n) = fib(n - 1) + fib(n - 2)

# A condition gives a value, or does something (closed by `end` on several lines)
fn sign(n) = if n < 0 then "negative" else if n == 0 then "zero" else "positive"
if sign(3) == "positive" then print("yes")

# Lists, ranges, records, dicts and sets
numbers = 1..10                           # [1 2 ... 10]
ada = {name: "Ada" born: 1815}
older = {..ada born: 1816}               # a new record; ada is unchanged
ages = dict([["Ada" 36] ["Alan" 41]])  # a dictionary: keys of any kind
seen = set([1 2 2])                     # a set: set(1 2)
ada.born = 1816                          # a part of a value: also xs[0] = 9

# Your own types, and match
type Shape = Circle(radius) | Rect(width height)

fn area(shape) = match shape
  Circle(r) -> pi * r * r
  Rect(w h) -> w * h
end

# Errors are values
fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)

fn average(a b)
  x = parse_float(a)?                     # stops here and returns the Err
  y = parse_float(b)?
  Ok((x + y) / 2)
end

# Other programs, in any language: a Result
match run("git --version")
  Ok(text) -> print(text)
  Err(message) -> print("no git here: {message}")
end

# Tests live next to the code: rythme test file.ry
test "double works" = assert_eq(double(21) 42)

# Other files, used through their names
use geometry                              # geometry.ry, next to this file
print(geometry.area(2))
```

More: the [reference manual](docs/reference.md), [`examples/`](examples),
`rythme help syntax`, `rythme learn`.

## Examples

| File | Shows |
|------|-------|
| [`hello.ry`](examples/hello.ry) | the classic first program |
| [`fizzbuzz.ry`](examples/fizzbuzz.ry) | `match` on a list, ranges, `each` |
| [`loops.ry`](examples/loops.ry) | `for` loops: taking each element apart, a dict, loops inside loops |
| [`fibonacci.ry`](examples/fibonacci.ry) | definitions by case, tail calls, `##` docs |
| [`shapes.ry`](examples/shapes.ry) | your own types, guards, `sort_by` |
| [`quicksort.ry`](examples/quicksort.ry) | list patterns, `filter`, `+` on lists |
| [`words.ry`](examples/words.ry) | text processing, `group_by`, records |
| [`cipher.ry`](examples/cipher.ry) | the Caesar cipher: `char_code`, `char`, counting letters |
| [`results.ry`](examples/results.ry) | `Option`, `Result`, `?` |
| [`students.ry`](examples/students.ry) | records, record update, grouping, averages |
| [`library.ry`](examples/library.ry) | lists of records, `\|>` from step to step, `for`, names ending with `?`, symbols |
| [`bibliotheque.ry`](examples/bibliotheque.ry) | the same in French: chains with `.` and with `\|>`, `for`, a test |
| [`sales.ry`](examples/sales.ry) | a report: `scan`, columns lined up with `pad_left`, `windows`, `chunks`, JSON |
| [`calendar.ry`](examples/calendar.ry) | dates: the page of a month, ISO 8601 texts, `days_between`, `add_days` |
| [`logs.ry`](examples/logs.ry) | reading a log with regexes: `named_captures`, `matches`, `find_all`, `replace_all`, `format_number` |
| [`grades.ry`](examples/grades.ry) | grades from a spreadsheet: `csv_records` with `;`, `csv_format`, a repeatable draw with `random_seed` |
| [`report.ry`](examples/report.ry) | a table written with `format` specs and `center`, `tally`, `most_common`, `sort_by_desc`, a date pattern, `word_wrap` |
| [`tidy.ry`](examples/tidy.ry) | tidying the files of a folder: `temp_folder`, `list_folder`, `move_file`, a default value |
| [`python/`](examples/python) | working with a Python program: `ask` sends it a value and reads its answer |
| [`fourmi.ry`](examples/fourmi.ry) | Langton's ant, in French: `break`, a part of a value that changes, default values |
| [`tree.ry`](examples/tree.ry) | a recursive type: binary search tree |
| [`primes.ry`](examples/primes.ry) | a recursive sieve, `all`, `and` |
| [`testing.ry`](examples/testing.ry) | `test` blocks |
| [`modules/`](examples/modules) | `use geometry` then `geometry.area(2)`: a program in several files, private `_names` |
| [`bonjour.ry`](examples/bonjour.ry) | names with accents |
| [`linear_regression.ry`](examples/linear_regression.ry) | linear regression by gradient descent: gradient, scan, plot |
| [`perceptron.ry`](examples/perceptron.ry) | a perceptron, the first artificial neuron: dot, vector_add, fold |
| [`xor_network.ry`](examples/xor_network.ry) | a small neural network learns XOR: sigmoid, matmul, backpropagation |
| [`kmeans.ry`](examples/kmeans.ry) | k-means: groups in points without labels, random_normal, argmin |
| [`knn.ry`](examples/knn.ry) | k nearest neighbours: naming a fruit, train_test_split, norm |
| [`naive_bayes.ry`](examples/naive_bayes.ry) | a naive Bayes classifier sorts spam: words, log, softmax |
| [`markov.ry`](examples/markov.ry) | a Markov chain writes sentences: windows, group_by, random_choice_weighted |
| [`tictactoe.ry`](examples/tictactoe.ry) | minimax plays tic-tac-toe perfectly: recursion, set_at, max_by |
| [`pathfinding.ry`](examples/pathfinding.ry) | the shortest way through a maze: breadth-first search, dict, put |
| [`genetic.ry`](examples/genetic.ry) | a genetic algorithm evolves a sentence: selection, crossover, mutation |
| [`snake.ry`](examples/snake.ry) | a game in the terminal: `read_key_timeout`, `draw_screen`, `style`, a new state at each step |
| [`server.ry`](examples/server.ry) | a tiny web server: `serve`, a handler tested without any server, JSON |
| [`window/pong.ry`](examples/window/pong.ry) | a game in a window: `play`, a state, `step` for each frame and key, shapes to draw |
| [`window/todo.ry`](examples/window/todo.ry) | a desktop application: `app`, text field, checkboxes and buttons whose messages go to `step` |

## Editors

- **VS Code**: the extension in [`editors/vscode`](editors/vscode): colors,
  snippets, and the language server, for the problems as you type, the
  documentation on hover, completion, the parameters of a call, go to
  definition, references, rename, an outline, formatting, the types of the
  names, *Run* and *Run test* above the code, in English or French.
- **Neovim, Helix, Zed, Emacs, Sublime Text, Kate...**: every editor that
  speaks the Language Server Protocol can start `rythme lsp`; a few lines of
  configuration for each are in [`editors/README.md`](editors/README.md).

## AI assistants

Rythme is new, so AI assistants do not know it yet; it is built so that they
learn it fast and fix their own mistakes:

- `rythme help llms` prints [the whole language in one text](docs/llms-full.txt)
  (also [`docs/llms.txt`](docs/llms.txt)): give it to the assistant first.
- `rythme check --format json`, `verify`, `run`, `test`, `explain` and `help` print
  [versioned JSON](docs/rythme-output.schema.json): stable codes, exact
  places, help that names the fix, and fixes as text edits;
  `rythme fix` applies the safe ones.
- `rythme mcp` is a [Model Context Protocol](https://modelcontextprotocol.io)
  server (run in a sandbox, check, test, fix, format, explain, help): how to
  add it to Cursor or VS Code in the [manual](docs/reference.md#710-rythme-and-ai-assistants).
- `rythme new` writes an `AGENTS.md` for the agents working in the project,
  and [`AGENTS.md`](AGENTS.md) guides those working on Rythme itself.

## For teachers

[`docs/teaching.md`](docs/teaching.md) proposes a course outline built on
Rythme, and explains why it fits a first programming course and a
functional programming course alike: exercises checked and graded
automatically, the playground and the debugger in class, and a policy for
AI assistants. It also exists in [French](docs/enseigner.md),
[Spanish](docs/teaching.es.md), [German](docs/teaching.de.md),
[Portuguese](docs/teaching.pt.md), [Chinese](docs/teaching.zh.md),
[Italian](docs/teaching.it.md) and [Japanese](docs/teaching.ja.md).
[`docs/exercises/`](docs/exercises/README.md) holds 36 graded exercises (six about AI), with
statements, hints, tests and solutions, that `rythme exercise` hands out and
checks in every language of the messages.

## How it works

The interpreter has no dependency besides `rustyline` (for the interactive
mode) and `minifb` (for the windows of `play` and `app`, behind the Cargo
feature `window`, on by default) and is organised as a pipeline:

| File | Role |
|------|------|
| [`crates/rythme-syntax/src/lexer.rs`](crates/rythme-syntax/src/lexer.rs) | text → tokens (with `{...}` inside texts) |
| [`crates/rythme-syntax/src/parser.rs`](crates/rythme-syntax/src/parser.rs) | tokens → syntax tree, with hints for common mistakes |
| [`crates/rythme-vm/src/check.rs`](crates/rythme-vm/src/check.rs) | finds errors before running: names, arguments, kinds of values, forgotten cases |
| [`crates/rythme-vm/src/types.rs`](crates/rythme-vm/src/types.rs) | what the checker knows for sure about values: their types |
| [`crates/rythme-vm/src/check/needs.rs`](crates/rythme-vm/src/check/needs.rs) | what the parameters of each function must be, and the calls that always fail |
| [`crates/rythme-vm/src/compile.rs`](crates/rythme-vm/src/compile.rs) | prepares functions: each local name becomes a numbered slot |
| [`crates/rythme-vm/src/vm/`](crates/rythme-vm/src/vm) | the virtual machine: instructions on registers, with tail calls that do not grow the stack |
| [`crates/rythme-vm/src/interp.rs`](crates/rythme-vm/src/interp.rs) | the interpreter: names of the program, calls, what the tools need |
| [`crates/rythme-syntax/src/bigint.rs`](crates/rythme-syntax/src/bigint.rs) | whole numbers beyond 64 bits, without a dependency |
| [`crates/rythme-vm/src/dict.rs`](crates/rythme-vm/src/dict.rs) | the persistent ordered tree behind dictionaries and sets, and the order of their keys |
| [`crates/rythme-vm/src/builtins.rs`](crates/rythme-vm/src/builtins.rs) | 336 built-in functions, each with one name, documented in eight languages, JSON, CSV, HTTP and machine learning included ([compared with Ruby, Python and Elixir](docs/stdlib-audit.md), [and with JavaScript](docs/javascript.md)) |
| [`crates/rythme-vm/src/builtins/`](crates/rythme-vm/src/builtins) | dates, files, other programs (`run`, `ask`), dictionaries and sets, regexes and text tools, CSV, generators of property tests |
| [`crates/rythme-vm/src/processes.rs`](crates/rythme-vm/src/processes.rs), [`src/watch.rs`](src/watch.rs) | stopping the programs that Rythme started, and `rythme run --watch` |
| [`crates/rythme-vm/src/window/`](crates/rythme-vm/src/window) | windows: its own drawing of shapes and texts (a bitmap font), the widgets of applications, PNG files, and the window itself through minifb |
| [`crates/rythme-vm/src/help.rs`](crates/rythme-vm/src/help.rs) | topics, error explanations, guided tour |
| [`crates/rythme-base/src/diagnostic.rs`](crates/rythme-base/src/diagnostic.rs) | Rust-style error messages |
| [`src/repl.rs`](src/repl.rs) | interactive mode with completion |
| [`src/project.rs`](src/project.rs), [`src/manifest.rs`](src/manifest.rs) | projects and packages: `rythme new`, `rythme install`, `rythme.toml`, `use package/file` |
| [`src/registry.rs`](src/registry.rs), [`src/packages.rs`](src/packages.rs), [`src/index.rs`](src/index.rs) | packages: the client of the registry ([`registry/`](registry) is the server), `rythme search`, `info`, `add`, `update`, `publish`, `yank`, `login`, a git index when a project chooses one, checksums ([`crates/rythme-vm/src/sha256.rs`](crates/rythme-vm/src/sha256.rs)) and ranges of versions ([`src/semver.rs`](src/semver.rs)) |
| [`src/testing.rs`](src/testing.rs) | `rythme test`: files and folders, `--filter`, `--watch`, the summary |
| [`crates/rythme-syntax/src/format.rs`](crates/rythme-syntax/src/format.rs) | `rythme fmt`: the official layout, which never changes the meaning |
| [`src/steps.rs`](src/steps.rs) | `rythme steps`: the evaluation shown step by step, for teaching |
| [`src/debug/`](src/debug) | the debugger: `rythme debug` in a terminal, `rythme dap` for editors |
| [`src/lsp/`](src/lsp) | the language server (`rythme lsp`): help inside editors |

`cargo test` runs the examples, checks that every example of the standard
library gives the value it shows and that every sample of the
[reference manual](docs/reference.md) prints what it shows, and runs about
200 tests of the language, the library, the checker, the messages, the
formatter, the language server and the commands, fuzzing included.

## Deploy the website

The website is on [GitHub Pages](https://maxlestage.github.io/Rythme/): the
[`Website`](.github/workflows/pages.yml) workflow publishes every push to
`master`. To run it on your own host, with Docker ([`Dockerfile`](Dockerfile)):

```sh
docker build -t rythme-site . && docker run --rm -p 8080:8080 rythme-site
```

Details in [`site/README.md`](site/README.md#deploy).

## Status

Rythme 5.0 is a complete, tested language: the interpreter, the checker, the
formatter, the language server, the editors, the playground, the manual and
messages in eight languages. What it contains is in
[`CHANGELOG.md`](CHANGELOG.md); ideas for what comes next are at the end of
[`ROADMAP.md`](ROADMAP.md#after-10). Honest limits:

- **Speed.** Programs are compiled to the instructions of a virtual machine
  on registers before running: local names are numbered slots, and most
  calls allocate nothing. The programs of [`bench/`](bench) (`bench/run.sh`)
  run up to about twice as fast as with Rythme 1.0, whose interpreter
  walked the syntax tree (as fast when they spend their time in built-in
  functions, like `regex`), and print exactly the same; that is in the range
  of Python, far from compiled Rust. `rythme build --native` makes machine
  code, 3 to 9 times as fast for calculations
  ([what it refuses](docs/architecture/NATIVE.md), in French).
  Building a text with `+` or `"{acc}..."` and adding to a list (`push`,
  `xs + [x]`, `[..xs x]`) take constant time per addition: 100 000 of them
  take 0.1 s, instead of 23 s (texts) and 150 s (lists) before. Local
  functions that call each other make no closure per call (twice as fast).
- **Types.** Values are checked at run time (strongly: only `+` converts,
  a number added to a text), and `rythme check` infers their types when they
  are certain,
  to report before running the operations that would always fail; it also
  infers what the parameters of each function must be, to report the calls
  that always fail, and the editor shows these signatures on hover. Types
  may also be written where they help to read the code, and are then checked
  (`fn area(w: Int h: Int) -> Int`, `total: Float = 0.0`, `type Tree(a) =
  Leaf | Node(left: Tree(a), value: a, right: Tree(a))`); they are never
  needed (see `rythme help types`).
- **Tooling.** `rythme fmt` formats the code in the official style (see
  `rythme help fmt`), `rythme doc` writes the documentation of files and
  folders from their `##` comments (see `rythme help doc`), `rythme new` and
  `rythme install` make projects with dependencies (see `rythme help
  projects`), `rythme search`, `add` and `publish` find and share packages
  through a registry that you choose, as there is no public one for now (see
  `rythme help packages`), and the language server (`rythme lsp`) brings errors and
  documentation inside every editor (see `rythme help editors`). The web
  playground runs the interpreter compiled to WebAssembly.
- **Languages.** Messages exist in English, French, Spanish, German,
  Portuguese, simplified Chinese, Italian and Japanese; adding a language means writing one
  catalog file, `macros/i18n/<code>.rs`, which a test checks against every text
  of the program (see [CONTRIBUTING](CONTRIBUTING.md#messages-in-every-language)).
  Contributions are welcome.
- **Numbers.** Whole numbers have no size limit and stay exact (up to 100000
  digits), the usual 64-bit ones computed fastest; decimal numbers are 64-bit.

## Stability promise

Rythme follows [semantic versioning](https://semver.org). Rythme 2.0 removed
the second names of functions and the functions that did what another way
already does: `rythme fix` rewrites a program of 1.x. Rythme 2.1 and 2.2
finished that simplification: values print the way they are written
(`[1 2]`, not `[1, 2]`), `for` became a keyword, and inside brackets a space
separates the values (`[1 -2]` is two numbers, `x - 1` subtracts). Rythme 3.0
removed the second ways of writing that came from Ruby: the blocks
(`do |x| ... end`, `{ |x| ... }`), the calls without parentheses
(`print "hi"`), `unless` and `#{x}` in texts. Each one is now an error (E028)
that shows what to write, and `rythme fix` rewrites a program of 2.x (see
[`CHANGELOG.md`](CHANGELOG.md)). Rythme 4.0 made the language closer to
what a beginner expects: a name can be given a new value (`total += 1`),
loops change the names of the code around them, `while` and `return` exist,
and a loop on one line needs no `end`. A few programs of 3.x change meaning
(a block that reused the name of the code around it now changes it):
[`CHANGELOG.md`](CHANGELOG.md) lists them. Rythme 4.1 only adds: `break` and
`continue`, default values of parameters, `xs[0] = 9`, `run` and `ask` to work
with other programs, more functions for files. Rythme 5.0 only adds too:
promises (`requires`, `ensures`, `invariant`, `where`) and `rythme verify`.
No program of 4.x has to change. From 5.0 on, for every 5.x version (5.0,
5.1, 5.2, 5.3, 5.4, 5.5, 5.6, 5.7,
5.9, 5.10...):

- **A program that runs keeps running, with the same output.** The same
  program, given the same input (arguments, files, standard input, clock),
  prints the same thing on the standard output (apart from what `random`
  and `shuffle` draw) and ends with the same exit code. The syntax, the keywords, the built-in functions (their names, their
  parameters and their results), the formats of `rythme.toml` and
  `rythme.lock`, and the commands and options of `rythme` keep working.
  No word becomes a keyword; a new built-in function never replaces a
  function of yours with the same name (your definition wins, and `rythme
  check` mentions it with W003).
- **Error and warning codes are stable.** `E003` or `W004` keep their
  meaning, and `rythme explain` keeps explaining them; new codes may be
  added, never reused.
- **Nothing disappears without notice.** A feature to be removed is first
  *deprecated*: it keeps working and gives a warning, with the way to
  replace it, during at least one whole minor version (deprecated in 5.1,
  still there and warning in all of 5.2). Removals only happen in a 6.0.

What may change in a 5.x version:

- the wording of messages, hints and help pages, in every language (rely on
  the codes, not on the text);
- performance, in either direction for some programs, though the goal is
  always faster;
- new warnings of `rythme check`, new built-in functions, new commands and
  options, new help topics;
- the layout chosen by `rythme fmt` for code it could not format before, or
  formatted wrongly;
- the output of a program that depended on a bug (a crash, a wrong result):
  fixing it is not a break of the promise.

## License

Rythme is proprietary: © 2026 Maxime Nathan Lestage, all rights reserved. Using
the official versions is free, and the programs you write are yours. Copying,
modifying or redistributing Rythme needs a written permission: see the
[license](LICENSE).

Designed and developed by Maxime Nathan Lestage.
