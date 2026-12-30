# Changelog

All notable changes to Rythme are written down here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and Rythme follows
[semantic versioning](https://semver.org): the
[stability promise](README.md#stability-promise) says what a version may and
may not change within 5.x (and said it for 1.x, 2.x, 3.x and 4.x).

*En français : le journal des modifications de Rythme. La version 1.0 réunit
tout ce qui suit ; la [promesse de stabilité](README.fr.md#promesse-de-stabilité)
dit ce qu'une version 5.x peut changer ou non.*

## [Unreleased]

## [5.11.0] - 2026-12-30

Packages signed by their author, dictionaries twice as fast, a written specification of the language, and machine code on Windows with an ARM processor. Rythme 5.11 adds to 5.10 and removes nothing: a program that runs with 5.10 gives the same result.

### Added

- [The specification of the language](docs/language/SPECIFICATION.md) (in French): what every program that runs Rythme must do, in short numbered rules. Each rule has a program, which the tests run with the virtual machine, in machine code, with WASI and in the module of the browser.
- **`rythme publish` signs the package** with a key that stays with its author, and `rythme.lock` keeps this key: the next version must come from the same author, even if the registry was broken into ([manual, 7.11](docs/reference.md#711-packages-and-the-registry)).
- **`rythme audit`** checks that the packages already installed are still those that their authors signed, without the network.
- **`rythme targets`** shows the systems for which `rythme build` makes programs, and what to write for each.
- `rythme build --native` works on Windows with an ARM processor.

### Changed

- **Dictionaries and sets are faster**, above all the large ones: filling, reading and going through one of 200,000 keys takes half the time in the virtual machine, and counting words in machine code takes half the time too (3.3 times the time of Rust before, 1.7 now). A program that keeps every old version of a large dictionary uses more memory than before.
- In machine code, `update(d key x f)` calculates in the dictionary itself when `f` only calculates, and the functions on texts and numbers (`len`, `upper`, `sqrt`...) are called without a detour.

## [5.10.0] - 2026-12-30

Rythme in WebAssembly outside of a browser, on Windows with an ARM processor, and faster loops in machine code. Rythme 5.10 adds to 5.9 and removes nothing: a program that runs with 5.9 gives the same result.

### Added

- **`rythme build --for wasm hello.ry` makes one `.wasm` file that every system runs**, with [wasmtime](https://wasmtime.dev) or any other program that knows WASI: `wasmtime --dir . hello.wasm`. It calculates, prints and reads files as elsewhere; it has no network, no windows and no threads ([manual](docs/reference.md#712-a-program-to-give-away-rythme-build)).
- `rythme.wasm` (`rythme-wasm.tar.gz`): the command `rythme` itself in WebAssembly.
- Windows on ARM has its own program, faster than the emulated one: `install.ps1` chooses it, and `rythme build --for windows-arm64` makes programs for it.

### Changed

- **`rythme build --native` is faster in loops.** A whole number without a limit stays in one register as long as it has 64 bits, and the program continues with a longer one when it goes beyond: a loop on whole numbers takes 30 % less time. A loop through a list of numbers is up to four times as fast, `repeat([x] n)` eight times; the sieve of the lab takes half the time, the product of matrices a fifth less. A small function that only calculates costs nothing more than its calculation.
- Dictionaries and sets with short texts as keys are faster: a program that counts words takes 22 % less time in machine code, 10 % without it.

### Fixed

- `rythme build --native`: a list that received a record, an `Option` or another value holding this same list could keep its memory until the end of the program.
- The playground said an unknown function after a dot twice, as a warning (W005) and as an error (E003).

## [5.9.0] - 2026-12-30

Machine code two to five times as fast on whole numbers and lists, and `rythme bench` to measure it. Rythme 5.9 adds to 5.8 and removes nothing: a program that runs with 5.8 gives the same result.

### Added

- **`rythme bench a.ry b.ry` says how long programs take, and which one is faster.** It runs each one several times, gives the median and where 8 runs in 10 are, and speaks of a difference only when it is clear. `--native` measures the machine code too, and `--against old.json` compares with a report kept before (exit code 1 when a program got slower).
- Beside each version: `rythme-sbom.json`, the list of every library in the published programs, and `rythme-build.txt`, how they were built. On Linux, `packaging/build.sh` makes the same files again, byte for byte.

### Changed

- **`rythme build --native` is faster when a program calculates**: it knows between which bounds whole numbers stay, keeps lists of numbers and of `true`/`false` in half the memory or less, and makes a second version of a function for ordinary whole numbers. Against `rythme file.ry`, a loop on whole numbers is 9 times as fast (3 in 5.8), a sieve 16 times (3), a merge sort 11 times (9).

### Fixed

- `rythme build --native`: `for a b in xs`, when `xs` is a list, gives the error E004 as `rythme` does, not E006.
- On Windows, a program that stopped while its tasks were still running could, rarely, never end.

## [5.8.0] - 2026-12-30

Not published on its own: it is in 5.9.0. Rythme inside an application: Android, iPhone, Mac, C. Rythme 5.8 adds to 5.7 and removes nothing: a program that runs with 5.7 gives the same result.

### Added

- **Rythme inside an application** ([how](docs/embed.md)): the application opens a program, calls its functions and gets their answers as JSON. `rythme-android.aar` for Kotlin and Java, `rythme-swift.zip` for Swift, and a C interface for the others. A program can neither stop the application nor block it (`calls`), and touches no file unless the application says so.

## [5.7.0] - 2026-12-30

`rythme build --native` works on Windows too, and with every program. Rythme 5.7 adds to 5.6 and removes nothing: a program that runs with 5.6 gives the same result.

### Added

- **`rythme build --native` on Windows** (x86_64), as on Linux and macOS: no other tool is needed.
- **Tasks in machine code**: `async fn`, `await`, `await_all`, `await_for`, `cancel`, channels. Each task runs the machine code, with its own values.
- **Everything else that 5.6 refused**: `serve`, `play`, `app`, `check_all`, `help`, and a type with a condition (`where`) given as a function, like `map(xs Age)`.

### Fixed

- `help` of an `async fn` shows the names of its parameters.

## [5.6.0] - 2026-12-29

`rythme build --native` makes machine code. Rythme 5.6 adds to 5.5 and removes nothing: a program that runs with 5.5 gives the same result.

### Added

- **`rythme build --native file.ry` makes a program of machine code**, on Linux and macOS, x86_64 and ARM64. It prints exactly the same as `rythme file.ry`, and stops with the same errors at the same places. A program that calculates is 3 to 9 times as fast; one that works on texts, as fast as before.
- No other tool is needed, no C compiler and no linker: the first time, Rythme downloads its compiler (11 MB), checks its checksum and keeps it in `~/.rythme/native/`. `RYTHME_NATIVE` gives the path of another one.
- What cannot be machine code yet is refused before anything is written, with its line: `async fn` and tasks, `app`, `play`, `serve`, `check_all` and `help`. `rythme build` without `--native` makes a program of them, as before.

## [5.5.0] - 2026-12-29

`rythme verify` finds by itself what a loop keeps, and follows decimal numbers. Rythme 5.5 adds to 5.4 and removes nothing: a program that runs with 5.4 gives the same result.

### Added

- **`rythme verify` finds what each turn of a loop keeps**, without a written `invariant`: a number that is never below 0 or below its first value, one that does not go past `len(xs)`, two numbers that change together, how long a list gets, and what `ensures all(result fn(x) = x > 0)` says of it. A written `invariant` still says the rest.
- **`rythme verify` follows decimal numbers** by their order: after `if x > 0.0`, `1 / x` does not divide by 0; `price * (1.0 - rate)` is between 0 and `price`; `floor(random() * 6) + 1` is from 1 to 6. The rules are those of the machine, with its rounding, its infinity and its `nan`.
- `rythme verify` tries functions on decimal numbers too, to look for a case where a promise is false.
- `xs[i]` gives the same number each time for the same `i` and the same `xs`.

### Changed

- In the report of `rythme verify`, a proof on decimal numbers says `by the rules of numbers`; in JSON, `"by": "numbers"`, and `relies_on` has `numbers` when one is there.
- `rythme verify`: `random` and `shuffle` no longer keep the end of a program from being `PROVED`.

### Fixed

- `rythme verify` crashed on a program with a written list of more than 30 values that are not all whole numbers.

## [5.4.0] - 2026-12-28

Function calls are faster, and `rythme verify` follows the types with several cases and the functions given to others. Rythme 5.4 adds to 5.3 and removes nothing: a program that runs with 5.3 gives the same result.

### Added

- **`rythme verify` follows the types with several cases**: in a `match`, which cases are left, and that the same value has the same case and the same fields the second time. A `match` that treats every case has nothing left, and the condition of a type (`where`) is known in its case.
- **`rythme verify` follows the functions given to others**: `map(xs half)`, `[4 6] |> map(half)`, `map(xs Age)`, `fold(xs 0 add)`, and `twice(half 3)` where `twice` is a function of the program. The `requires` of `half` is judged for the values that it gets, where the function is given.
- **`rythme verify` finds what a `fold` keeps**: never below 0, never below its first value, or never above it.
- **`rythme verify` proves that a function which goes through a tree ends**: one that calls itself on the parts of a value, also through `map`, `fold`, `sum` or a `for`, and one where the sum of two numbers gets smaller. The function may be written with a `match`, or with one definition for each case (`fn len_of([]) = 0`, then `fn len_of([_ ..rest]) = 1 + len_of(rest)`).

### Changed

- **Function calls are faster**: the virtual machine stays in the same loop for a call, a last call and a call that leaves out a default value. A program made of small calls, like `fib`, takes about 40 % less time; `bench/` gives each number.
- A function may call itself 983,040 times before the error E014, more than with 5.3, and `rythme native` has the same limit.

## [5.3.0] - 2026-12-28

Loops are two to four times faster, `rythme profile` says where a program spends its time, and `rythme verify` follows texts and Options. Rythme 5.3 adds to 5.2 and removes nothing: a program that runs with 5.2 gives the same result.

### Added

- **`rythme profile file.ry`** (`rythme profiler`) runs a program, then says where its time went: for each function, how many times it was called, its own time and its time with what it calls, then the lines that take the most. The program prints what it prints with `run`; the report is on the error output, and `--format json` gives it to a program. `rythme help profile` explains it.
- **`rythme verify` follows texts**, by their length: after `if t != ""`, `t[0]` is there; `ensures len(result) <= 20` can be `PROVED` through `+`, `"{...}"`, `take`, `drop`, `trim`, `repeat`, `pad_left`, `split` and loops.
- **`rythme verify` follows `Option` and `Result`**: `first`, `last`, `get`, `find`, `index_of`, `parse_int`, `map`, `and_then`, `unwrap_or`, `ok_or`, `?`, `match`, `is_some` and `== None`. The report has a new line, `Value to unwrap`: is there always a value at each `unwrap` and `expect`? In JSON, these places have the kind `unwrap`.
- `rythme verify` tries functions on texts and Options too, to look for a case where a promise is false.

### Changed

- **The virtual machine is faster**: whole numbers in a loop, numbers with a point, `for i in 1..n`, `while i < n`, and lists and dictionaries changed where they are (`xs[i] = v`, `d[k] += 1`, `grid[y][x] = v`). In the laboratory (`bench/lab`), four programs of five take between a half and a quarter of the time.
- A function may call itself deeper before the error E014.
- `rythme verify`: an `unwrap` that surely stops the program is `BROKEN`, and one that is not proved is `CHECKED`: a file that was `FULLY VERIFIED` may have such a line now.

### Fixed

- `rythme verify` could say `PROVED` of a division by zero: in a `match`, after the case `[]`, it took the empty text `""` for impossible too.

### Hosting

- `releases/versions.txt`, beside the programs, lists the versions published, one on
  each line: a tool that installs Rythme can find the last 5.1.

## [5.2.0] - 2026-12-27

Tasks can talk to each other while they run, and `rythme verify` follows records, dictionaries and functions that call each other. Rythme 5.2 adds to 5.1 and removes nothing: a program that runs with 5.1 gives the same result.

### Added

- **Channels**: values go from a task to another while both run. `channel()` makes one, `send(channel value)` puts a value in it, `for x in channel` takes them one after the other until `close(channel)`; `receive(channel)` takes one, `Some(value)` or `None`. `channel(10)` holds at most 10 values: `send` then waits.
- **A wait that would last forever is an error** (E023): when every task waits for another one, the program says so, and shows the error of the task that failed, instead of never ending.
- **Promises on an `async fn`**: `requires` is checked by the call, before the task starts, and `ensures` at the end of the task. `rythme verify` follows both.
- **`rythme verify` follows records and dictionaries**: their fields after `{..p x: 3}` or `p.x += 1`, and the keys: after `if contains(d k)`, or in `for k v in d`, it proves that `d[k]` is there. It also tries a function on records and dictionaries, to look for a case where a promise is false.
- **`rythme verify` proves that functions which call each other end**, like `even` and `odd`, when a whole number gets smaller on each way back.
- **The types `Task` and `Channel`** can be written: `fn total(from: Channel(Int)) -> Int`.

### Changed

- A finished task that nothing names any more gives its memory back: a server that starts a task for each request no longer keeps every result.

### Fixed

- The call of an `async fn` with a written result (`-> Int`) was taken for an `Int`, not for a `Task(Int)`: `rythme check` now says that `await` is missing.

## [5.1.0] - 2026-12-27

Tasks can be limited in time and stopped, and `rythme verify` proves more: what lists hold, and that a program ends. Rythme 5.1 adds to 5.0 and removes nothing: a program that runs with 5.0 gives the same result.

### Added

- **`await_for(task seconds)`** waits for a task no longer than this time: `Ok(result)`, or `Err(message)` and the task is cancelled.
- **`await_first(tasks)`** gives the result of the first finished task of a list and cancels the others.
- **`cancel(task)`** stops a task, with the tasks it started. It stops at its next call or turn of a loop; the `sleep`, the request or the program it waits for is stopped at once.
- **`rythme verify` follows the elements of lists**: `requires all(xs fn(x) = x > 0)` is known inside the function, and `ensures all(result ...)` can be `PROVED` through `map`, `filter`, `push`, `+`, `take`, `drop`, `sort`, `slice`, `sum`, `xs[i] = v` and loops. A function given to `map` or `filter` is judged for the elements of the list only.
- **`rythme verify` can prove that a program ends**: `Termination` is `PROVED` when each function that calls itself, and each `while`, gets nearer to its end every time.

### Changed

- A task that waits (`sleep`, a request, `run`) leaves its core to the others: 32 tasks that wait 0.3 seconds take 0.3 seconds, not 2.4 on 4 cores. Up to 64 run at once; those that compute still share the cores.
- At each change, Linux on ARM64 and macOS on Intel now run every test, Miri watches the memory of the virtual machine, and the speed is compared with the published version (`bench/instructions.sh`).

### Fixed

- `[1 ..rest]` in a `match` is a list that starts with 1, like `[1, ..rest]`, not the beginning of a range.
- A program in Rust that has Rythme inside it keeps its own handlers of signals when a Rythme program starts another one.
- The site and the playground color `requires`, `ensures`, `invariant` and `where`.

## [5.0.0] - 2026-12-27

A function can say what it needs and what it gives, and Rythme can prove some of it. Rythme 5.0 adds to 4.1 and removes nothing: a program that runs with 4.1 gives the same result.

### Added

- **Promises**, checked while the program runs and never switched off: `requires n > 0` and `ensures result >= 0` at the top of a function, `invariant total >= 0` at the top of a loop on several lines, and `where value >= 0` after the only constructor of a type. A false one stops the program with the new error **E029**: for `requires`, the message shows the call and its values.
- The condition of a promise only computes, with the functions of the language. `ensures` sees the parameters as the call gave them.
- `requires`, `ensures`, `invariant`, `where` and `result` are not reserved words: a program that uses these names runs as before.
- **`rythme verify file.ry`** (`rythme prouver`) says, without running the program, which promises are `PROVED` (true each time, for every value), `CHECKED` (looked at while the program runs) or `BROKEN` (with a case where it is false). It also looks at divisions by zero and at indexes. The report names what each proof relies on, `--format json` gives it to a program, and the exit code is 1 only when a promise is `BROKEN` or when the file has errors.
- `rythme help promises`, `help(f)`, `rythme doc`, `rythme steps`, `rythme fmt` and the editors know the promises. The Tree-sitter and VS Code grammars color them, and a VS Code snippet writes a function with promises.

### Changed

- Inside, the source files, the messages and the names (`rythme-base`), the syntax (`rythme-syntax`) and the virtual machine (`rythme-vm`) are now crates of their own. The crate `rythme` still has them at the same paths.

### Fixed

- `break` and `continue` work in the block of a default value: `fn f(a b = do ... end)`.

## [4.1.0] - 2026-12-27

Rythme works with your files and with programs in other languages, loops can be left with `break`, functions have default values, and a part of a value can change. A program that runs with 4.0.2 gives the same result; the few exceptions, in the sandbox and in web requests, are under Fixed.

### Added

- `break` leaves the nearest `for` or `while` at once, and `continue` goes on with its next turn, also from an `if`, a `match` or a `do` block of the loop: `if x > 9 then break`. They give no value. They are not reserved words: a name called `break` or `continue` still works. Outside of a loop, or in a function given to `each` or `map`, error E016 says what to write.
- The last parameters of a function may have a default value: `fn greet(name greeting = "Hello") = "{greeting} {name}"`, `fn(x n = 2) = x * n`, `async fn`, and with a type `n: Int = 2`. It is computed at each call that needs it, and sees the parameters before it and the names of the file. `help`, the editors and error E004 ("1 or 2 arguments") show it. A function with several definitions cannot have default values.
- A part of a value gets a new value through its name: `p.x = 3`, `xs[0] = 9`, `d["b"] = 2`, `game.player.score += 1`, `grid[y][x] = 1`, with `=`, `+=`, `-=`, `*=` and `/=`. It means exactly that the name gets a new value (`p = {..p x: 3}`, `xs = set_at(xs 0 9)`, `d = put(d "b" 2)`): another name that had the same value does not change. A loop that fills a long list this way does not copy it at each turn.
- `run(command options)` starts another program and gives `Ok(what it wrote)` or `Err(message)`. The command is a list, or a text cut at its spaces, never read by a shell. A `.py`, `.go`, `.rs`, `.sh`, `.js`, `.rb` or `.ry` file is run with its language. Options: `input`, `folder`, `env`, `seconds`, `live`.
- `ask(command value options)` sends a value in JSON to a program in any language and reads the value that it answers in JSON.
- `rythme help other_languages`: the smallest programs to work with Python, Go, Rust, Shell and JavaScript, in both directions.
- Files: `copy_file` and `move_file` (files and folders, also from one disk to another), `find_files(folder pattern)`, `read_bytes`, `write_bytes`, `current_folder` and `temp_folder`.
- `http_request(method url options)`: a request with any method (PUT, PATCH, DELETE...), with `headers` and `body`.
- `rythme run --watch file.ry` runs the program again each time one of its files changes.
- `rythme.toml`: `rythme = "4.1"` says the oldest version of Rythme that can run the project; an older one (from 4.1 on) says so and runs nothing.
- `rythme install --help`.
- Warning W014: a command written for a shell (`|`, `>`, `$HOME`...) given to `run` or `ask`, with what to write instead.
- Warning W001 for the change of a part of the name of a `for` that nothing reads afterwards: `for e in enemies do e.hp -= 1` does not change the list, and the help shows the loop that does (`for [i e] in enumerate(enemies) do enemies[i].hp -= 1`).
- `rythme check` refuses an option that does not exist (`run`, `ask`, `http_request`: E023), and W008 also reports the lost errors of `run`, `copy_file`, `move_file` and `write_bytes`.
- The names of other languages (`system`, `popen`, `exec`, `getcwd`, `rename`, `glob`, `use subprocess`...) lead to the new functions, and `next` in a loop leads to `continue`.
- Editors: the Tree-sitter grammar (Zed, Helix) and the VS Code grammar know `break`, `continue`, default values and changes of a part (`p.x = 3`, `xs[0] += 1`). New VS Code snippets: `break` (leave a loop) and `fnd` (a function with a default value).
- New examples: `tidy.ry` (tidying the files of a folder), `fourmi.ry` (Langton's ant, in French) and `python/main.ry` (working with a Python program through `ask`).

### Changed

- The messages, the hints, `rythme help` and `rythme explain` that said that Rythme has no `break`, no default values, or that a list, a record or a dict is not changed in place now show the new forms, in every language.
- The title of error E016 is now "Wrong use of ?, return, break or continue".
- `ask` is now a function; with a single text, the error still says to write `input(...)`.
- `rythme help run` shows the function, then the command.
- `rythme test` runs the tests of a file once, even when several tested files use it, or when it is used under two names.
- `rythme check --format json` gives a problem of a file that others use once in `diagnostics` and in `summary`; each entry of `files` still counts what is found when it is checked.
- A program made by `rythme build` reads its files from memory: it writes nothing in the cache folder, and works without a home folder.
- `rythme learn`: the course, still 14 lessons, teaches `break`, default values and changing a part of a value (`ada.age += 1`), in the 8 languages.
- Exercises 08, 10 and 20: new hints and solutions with a default value, `break` and `point.x += dx`, in the 8 languages. Their tests do not change.
- `snake.ry` is simpler, and `loops.ry` shows `break` and `continue`.
- Documentation: the reference manual (English and French) has complete chapters for `break` and `continue`, default values of parameters, parts of a value (`xs[0] = 9`), other programs (`run`, `ask`), the new functions for files, `http_request`, `rythme run --watch`, W014 and the sandbox. The READMEs in eight languages, the teaching guides and the comparisons with JavaScript, Ruby, Python and Elixir are up to date for 4.1. They say what Rythme is for: scripts, files, data and tools, with programs in Python, Go, Rust and Shell, not only the web.
- Website: the tour, the habits and the examples show the language of 4.1, and a sentence presents work with files and with programs in Python, Go, Rust and Shell, in the 8 languages.

### Fixed

- The sandbox: `RYTHME_SANDBOX=1` counts for every command (`rythme run` and `rythme test` ignored it without `--sandbox`); the network (`http_get`, `http_post`, `read` of an address) is closed, also for the `run` tool of `rythme mcp`; an `async fn` stays in the sandbox; `use` opens only `.ry` files there, so that an error never shows a line of another file; `rythme mcp` refuses a `file` that is not a `.ry` file, also through a link.
- `http_get` and `http_post`: an address with `[`, `]`, `{` or `}` is one address, as it is written; a body that starts with `@` is sent as it is, instead of the content of the file of that name; a body that holds the character number 0, or a very long one, is sent whole; a header with an empty value is sent.
- `rythme build -o PATH` no longer replaces a device, a pipe or a socket by a file: it is an error that says so. It no longer follows a link placed beside the program that it writes.
- The temporary folders of `rythme mcp`, `rythme build --for` and `rythme install facile` are private, with a name that nobody can guess.
- `rythme test --watch` sees a file changed while the tests were running.
- `rythme learn` no longer cuts a piece of code at the end of a line.
- A time of one second is written "1 second", in every language.
- The manual said that 917 504 calls may nest; the published program stops earlier, after more than 600 000 (682 793 in 4.0.2).

## [4.0.2] - 2026-12-24

Clearer messages, and loops shown step by step. A correct program gives
exactly the same result.

### Changed

- `rythme steps` (and `:steps`, and the playground's Steps button) follows
  loops: each turn is shown after `•` with the values of the loop's names (for
  a `while`, its condition and what it gives), and below it what the turn does,
  with the new value of each name that changes (`→ total = 5`). The same for
  functions that loop, change names or use `return`, which used to run in one
  step.
- After `--max` steps, `rythme steps` says how many turns of a loop are not
  shown.
- A `while` that never ends, in `rythme steps`, is stopped with a help text
  about its condition.
- A `for` or a `while` used as a value (`squares = for x in 1..3 do x * x`) is
  explained: the message shows the same line with `map`, or the loop that adds
  each value to a list.
- The message about a calculation that nothing keeps (E024) no longer says that
  values never change.
- "Too many nested calls" (E014) suggests a loop first, then an accumulator.
- `counter.total += 4`, on a name of another file, gives the same advice as
  `counter.total = 4`.
- `fn move(p :up)`: the message says that a symbol pattern needs a comma before
  it. A type written `text` now suggests `Text`.
- The braces of a regex in a text (`"\\d{2,5}"`) are explained, and `rythme
  fix` writes them `\{2,5\}`.
- `unless` without `else` is reported as removed (E028), and `rythme fix`
  writes `if not`.
- `xs << 4` suggests `xs = push(xs 4)`.
- Messages, help pages and `rythme fix` write code without needless commas:
  `fn(a b)`, `get(x 5)`.
- The word "note" of the messages is translated in Spanish, German, Portuguese,
  Chinese, Italian and Japanese.
- `rythme steps --help` says that the whole file is shown without an
  expression, and the help of the interactive mode lists `:names`.

### Fixed

- `rythme steps` writes code as in the file: an `if` without `else` no longer
  gets an `else ()`, `total += x` stays as written, and an `if` or a function
  on several lines keeps its lines.
- `rythme test` no longer stops with an internal error when a `return` in a
  test gives the result of a call to a function of the file.
- `rythme explain`: E001, E014, W005, W006, W011 and W012 are corrected, with
  examples that really give their code.
- `rythme help parse_date` and `rythme help options` no longer show an English
  error message in the other languages; nor does the help about files in
  German, Portuguese and Chinese.

## [4.0.1] - 2026-12-23

### Packages

- **There is no public registry of packages for now**: the one that Rythme
  used by default is closed. When neither `rythme.toml` (`registry`, `index`)
  nor the variables `RYTHME_REGISTRY` and `RYTHME_INDEX` choose a place, the
  commands that need one (`search`, `info`, `add`, `login`, `logout`,
  `publish`, `yank`, and `install` or `update` for a dependency with a
  `version`) stop with error E025, which shows what works: a dependency from
  git or from a folder, or the address of a registry.
- A `rythme.lock` that names a registry still installs from it, and the
  tokens kept by `rythme login` still work for their address.
- `rythme help packages`, `rythme explain E025`, the manual and the website
  say it, in every language. On a registry, the page of a package shows the
  `registry = "..."` line to write before `rythme add`.

### Website

- The footer of every page has the links of the site in columns, how to
  install the site as an app, the author's other projects, and a new page,
  *Legal notice and privacy* (`/{lang}/legal/`), in the eight languages.

### Hosting

- The website is deployed with GitHub Pages or with Docker;
  `build-site.sh` builds it without Docker. The files for other hosting
  services are gone.
- The registry server trusts the `X-Forwarded-Proto`, `X-Forwarded-Host` and
  `X-Forwarded-For` headers only with the new variable `BEHIND_PROXY=1`, to
  set when it runs behind a proxy.

## [4.0.0] - 2026-12-23

**New license.** Rythme is now proprietary: © 2026 Maxime Nathan Lestage, all
rights reserved. Using the official versions stays free, and your programs stay
yours; copying, modifying or redistributing Rythme needs a written permission
([LICENSE](LICENSE)). Copies published before under the MIT license keep it.

Rythme 4.0 works **the way a beginner expects**: a name can be given a new
value, loops change the names around them, and `while` and `return` exist.
What made Rythme safe stays: a list or a record is never changed in place,
and a function cannot change the names outside of it. This is a major
version: a few programs written for 3.x change meaning (see *What changes
for a program of 3.x*).

### A name can change

- **`name = value` again gives the name a new value**: `total = total + 1`
  was error E011, and now does what it says. A pattern changes the names
  that exist: `[a b] = [b a]` swaps two values.
- **`+=`, `-=`, `*=`, `/=`**: `total += 1` is `total = total + 1`.
- **In a branch on one line too**: `if x > best then best = x`, and in a
  case of a `match`, `Some(n) -> total += n`.
- **Values still never change.** `xs = push(xs 4)` gives `xs` a new list;
  the old one, kept under another name or given to a function, stays as it
  was. `xs[0] = 5` and `p.age = 37` are errors that show what to write:
  `xs = set_at(xs 0 5)`, `p = {..p age: 37}`.
- **A function cannot change a name defined outside of it.** In a function
  or a test, `score = score + 1` for a `score` of outside is error E011,
  with the way to write it: the function gives the new value back, and the
  code that calls it keeps it (`score = hit(score)`). A function reads the
  names of the top level when it runs; an anonymous function made inside a
  function keeps the values that the names of that function had when it
  was made.

### Loops

- **`for` and `while` run in the code they are written in**: their body
  gives new values to the names around the loop.

  ```rythme
  total = 0
  for x in [1 2 3] do
    total += x
  end
  print(total)                  # 6
  ```

- **`while condition do ... end`** repeats while a condition is true.
- **A loop on one line needs no `end`**: when its body follows `do` on the
  same line, the loop is that one statement.

  ```rythme
  for x in [1 2 3] do print(x)
  while n < 100 do n *= 2
  ```

  `for x in xs do print(x) end`, as written before, is still accepted.
- `break` and `continue` do not exist: their message says what to write (the
  condition of the `while`, an `if`, or a function left with `return`).

### `return`

- **`return value` leaves a function at once**, from an `if` or a loop;
  `return` alone gives `()`. The last line of a function is still its
  result, without `return`.

  ```rythme
  fn first_negative(xs)
    for x in xs do
      if x < 0 then return Some(x)
    end
    None
  end
  ```

### Messages made for beginners

Newcomers (people who never programmed, pupils, developers coming from Python,
JavaScript or C) wrote their first programs with nothing but the help of
Rythme. Every place where they got stuck, about 120, was corrected. No
program that runs gives another result.

- **Forgotten quotes, capitals, names.** `print(Zoe)` says to write `"Zoe"`,
  `Print("hi")` asks `did you mean `print`?`, `my score = 3` gives
  `my_score = 3`, and `MAX = 3` says that a name starts with a small letter.
- **What is not closed is shown where it opens**: a text without its last
  quote, a `(` without its `)`, with the line to correct.
- **A number that was typed.** `total * 2` after `total = input(...)` says to
  convert the text; `45,50` says to write `45.50`.
- **Option and Result.** `first(xs) + 1` or `len(read_file(f))` says how to
  take the value out, with your own names: `unwrap_or(x 0)`, or `match`.
- **Habits of other languages** get the Rythme code to write: `x if c else y`,
  `x in xs`, `[f(x) for x in xs]`, `a, b = b, a`, `f"{x:.2f}"`, `a ?? b`,
  `x => x + 1`, `xs.pop()`, `counts[w] += 1`, `// comment`, `elseif`,
  `print(x, end="")`, default values, keywords in French (`si`, `pour`...)
  and in other languages. `rythme help python` puts Python and Rythme side
  by side.
- **What is lost is said** (warnings; the program still runs): `xs.sort()` or
  `add(list 2)` alone on a line, a `write_file` whose error nobody sees, a
  task never awaited, a new value lost at the end of a function, a `main`
  that nothing calls, `for i in 5..1`, and a line indented under an `else`
  that is not in it (new code W013).
- **The help and the course** say early how to ask a question (`input`), how
  to read a number, and how to write a price (`text(x 2)`). `rythme help`
  finds everyday words (file, loop, json, boucle, fonction...).

### What changes for a program of 3.x

- **A block that reused a name of the function around it now changes it.**
  In 3.x, `y = 100` inside a `do ... end`, a branch of an `if` or the body of
  a `for` made a new `y` for that block; it now gives a new value to the `y`
  of the same function (or of the top level). Names that do not exist
  outside the block are still its own.
- **`?` in the body of a `for` leaves the function the loop is in**, with
  the `Err` or the `None`; in 3.x it only ended that turn of the loop. In a
  `for` of the top level, outside any function, `?` is now error E016: use
  `match` or `unwrap_or`, or put the loop in a function.
- **A function that reads an outer name and gives it a value on the same
  line is refused**: `fn f() ... score = score + 1` made a local `score` in
  3.x, and is now E011, because it looks like a change of the outer name,
  which a function cannot make. Give the local another name.
- **A loop whose body starts on the line of `do` ends with that line.**
  `for x in xs do print(x)`, then more lines, then `end`, is now an error at
  the `end`, which explains it: start the body on the line after `do`.
  (`rythme fmt` always wrote such loops that way.)
- **The last line of the body of a loop must do something**, like the lines
  before it: `for x in xs do total + x`, whose value was lost in silence, is
  now error E024 (and `for x in xs do push(ys x)` warning W008).
- Defining a value twice is no longer E011. E011 remains for functions,
  types, constructors, fields, and names given twice in one pattern.

### Tools

- `rythme run -- ARGS...` gives arguments to the program of a project.
- `--lang CODE` and `--no-color` are accepted after the command too.
- `rythme check` on several files shows a problem of a shared file once.
- In the interactive mode, `use geo` typed again reads geo.ry again when it
  changed.
- `xs = set_at(xs i x)` and `xs = update_at(xs i f)` in a loop no longer copy
  the whole list at each turn when nothing else uses it.
- **The checker** knows the new forms: a `while` whose condition is not
  true or false, `return` outside a function (E016), a line whose result is
  lost when a name should receive it (W008 now proposes `xs = push(xs 4)`).
  A name that is given several values is not followed by the checker: it
  says nothing about it rather than something wrong.
- **`rythme steps`** runs in one step the code that works by changing names
  (a line or a function that reassigns, loops with `while` or uses
  `return`): `rythme debug` follows such code line by line. The errors of a
  `for` (a value that is not a list, names that do not match an element)
  are now the same in `rythme steps` as when the program runs.
- **`rythme debug`** pauses at each turn of a loop, even when its body is on
  the line of `do`, and shows the names of the loop with those of the
  function.
- **`rythme test`** and `rythme steps FILE EXPRESSION` also run the loops and
  branches of the top level that change a name, without showing what they
  print: a test sees the names as the program makes them. Those that use
  `input`, `sleep`, `exit`, files or the web still do not run.
- **An `async fn`** sees the names of the top level as they are when it is
  called. The threads of the tasks no longer run the definitions of the
  program again: with `n = input()` at the top level, a task had asked for
  another line, and with `n = random()`, it had another number. A task may
  also be given, or give back, another task that is finished.
- **A name given in a block and used after it** is explained: "a name given
  for the first time in a block is gone after it", with the line to add.
- **`rythme learn`** has 14 lessons: two new ones, *Change a value* and
  *Repeat while*. A loop that never ends is stopped, with a message.
- `rythme fmt`, the language server, the Tree-sitter grammar and the
  extensions for VS Code, Zed and Helix know `while`, `return`, `+=` and
  loops on one line. `rythme help functional`, `rythme help syntax`,
  `rythme help javascript`, `rythme help ruby`, the page for AI assistants
  (`rythme help llms`) and the explanations of E001, E011, E016, E020, E024
  and W008 are rewritten. The help for `x++` proposes `x += 1`. `total += x`
  for a `total` without a value says to give it a first one, and
  `grid[0][1] = 9` shows how to make the new row.
- `rythme fmt` no longer leaves a file aside when an `else` on its own line
  follows an inner `if` without `else`: it writes that `else` under the
  line of its own `if`, where it keeps its meaning.
- The site, the READMEs, the teaching guides and the messages are up to
  date in the eight languages.

## [3.0.1] - 2026-12-22

Rythme 3.0.1 is easier to begin with: three things that stopped a beginner
now work. Every program that ran with 3.0.0 gives the same result.

### `if` to do something

- **`else` may be left out** when an `if` does something, or nothing: `if age
  >= 18 then print("adult")`. When its value is used (`x = if ...`, an
  argument, a branch that only computes a value at the end of a function),
  a missing `else` is still E019, with a clearer message.
- **On several lines, an `if` is closed by `end`**, as `for`, `match` and
  `fn` are, and its branches hold as many lines as needed, without `do`:

  ```rythme
  if age >= 18 then
    print("adult")
    print("welcome")
  else
    print("too young")
  end
  ```

  One `end` closes a whole `if ... else if ... else`. The form of before,
  with one expression in each branch and no `end`, keeps its meaning: a
  program is read this way first.

### A text and a number

- **`+` joins a text and a number**, in any order: `"age: " + 36` is `"age:
  36"` (it was E005). Only `+`, and only numbers: `"3" * 2` and `"a" + true`
  are still errors. The checker knows it: `fn next(x) = x + 1` accepts a
  text too.

### `rythme learn` is a course

- Twelve short lessons instead of 13 pages of help: each one shows one idea
  in a few lines, asks for a few more, runs what is typed and corrects it at
  once. [Enter] alone shows the answer, `rythme learn 5` starts at lesson 5.
  The pages it showed are still in `rythme help`.

### Editors and tools

- `rythme fmt`, the language server (a snippet for `if ... end`), the
  indentation of VS Code and the Tree-sitter grammar know the new `if`. In
  the interactive mode, an `if ... else` on several lines waits for its `end`
  (or a blank line).
- Two messages about anonymous functions no longer show the blocks removed
  in 3.0.

## [3.0.0] - 2026-12-21

Rythme 3.0 has **one way to write each thing**. The ways of writing borrowed
from Ruby that did what another way already does are removed: each one is an
error (E028, new) that says what to write, and `rythme fix` rewrites them. A
newcomer learns one form for each idea: a call has parentheses, a function
without a name is `fn(x) = ...`, a loop is `for`. This is a major version:
programs written for 2.x may need `rythme fix` (see the table).

### Removed (E028, rewritten by `rythme fix`)

| Rythme 2.x | Rythme 3.0 |
|---|---|
| `"Hello #{name}"` | `"Hello {name}"` |
| `unless done then a else b` | `if not done then a else b` |
| `print "hi"`, `print x y`, `assert_eq a b` | `print("hi")`, `print(x y)`, `assert_eq(a b)` |
| `xs.map do \|x\| x * 2 end`, `xs.filter { \|x\| x > 2 }` | `xs.map(fn(x) = x * 2)`, `xs.filter(fn(x) = x > 2)` |
| `db.transaction do ... end` | `db.transaction(fn() ... end)` |
| `xs.each do \|x\| ... end` | `for x in xs do ... end` |

- **The fixes are exact**: `rythme fix` writes a block as `fn(x) = x * 2`
  inside the parentheses of its call (or `fn(x)`, its lines, `end`), a block
  given to `each` as a `for` loop, a call with its parentheses, and the
  opposite of `unless` with `not` (`if not (a and b)`). It applies them in
  turn: `each xs do |x| print x end` becomes `for x in xs do print(x) end`.
- `await task` is still written without parentheses.
- **Chains stay**: `xs.filter(is_even).sum`, `"hi".upper`, `xs.len` call
  the function with the value when it has no such field, as before, and
  `xs |> filter(is_even) |> sum` is the same.
- The language server no longer offers `unless`, and `rythme explain E001`
  no longer lists `for` among the words of other languages.
- `rythme help syntax`, `ruby` (now a table Ruby → Rythme), `essentials`,
  `fmt`, `explain E028`, the manual, `docs/llms-full.txt`, the READMEs, the
  examples and the website show only the 3.0 way.

Kept: method chains, `|>`, names ending with `?` (`fn adult?(p)`), symbols
(`:ok`), `for`, `do ... end`, optional commas, `each(xs f)` and every
function of the library.

## [2.2.0] - 2026-12-13

Rythme 2.2 has one rule for the spaces between values: **a space separates
them**. In a list, the arguments of a call, a record, a pattern or the
arguments of a call without parentheses, a `-` after a space that touches
what follows, a `[` after a space and a `(` after a space start a new
element. Values are shown without any comma. This changes the meaning of
some code written for 2.1: see below, and `rythme check` (W012) finds it.

### A space separates the values (behaviour change)

Rythme 2.1 read a bracket with its commas first, and without them only when
that failed, so the same spaces meant different things from one bracket to
the next: `[1 -2]` was `[-1]`, but `[1 -2 3]` three numbers. Rythme 2.2
reads every bracket the same way:

| Code | 2.1 | 2.2 |
|---|---|---|
| `[1 -2]` | `[-1]` | `[1 -2]` |
| `[x -1]` (x = 5) | `[4]` | `[5 -1]` |
| `max(3 -1)` | E005 (`max(2)`) | `3` |
| `[[1] [2]]` | E007 (an index) | `[[1] [2]]` |
| `[xs [0]]` | `[10]` | `[[10 20 30] [0]]` |
| `print(x -1)` | `4` | `5 -1`, two arguments |
| `[f (x)]` | `[f(x)]` | a function and a value |
| `[x - 1]`, `[x-1]`, `[xs[0]]`, `[f(x)]` | one value | one value, the same |

- **With commas, the rule is the same**: `[x -1, 2]` is three values
  (`[x - 1, 2]` two). A comma never joins two values, so the meaning does
  not depend on whether the others are written with commas.
- **Outside a sequence nothing changes**: after `=`, in an operation, in the
  condition of an `if`, its branch after `then` and what a `for` goes
  through, `x -1` still subtracts, `xs [0]` is an index and `f (x)` a call.
  They look like two values, so `rythme check` warns (W012, new) with a fix:
  `rythme fix` and `rythme fmt` write them `x - 1`, `xs[0]` and `f(x)`.
- **W012 finds code written for 2.1** whose meaning changes: a space that
  separates two values in a bracket that uses commas (`[x -1, 2]`, which
  subtracted in 2.1), and a function followed by a value in parentheses in
  a list or a call (`[f (x)]`, surely a call). When a call gets one argument
  too many because of a space (`f(n -1)`), E004 says which space and how to
  write one value. A `(` after a space that does not parse as a value (`[f
  (x, y)]`) says to write the call without a space (E001).
- **A program whose meaning changes**: in every case above where 2.1 gave a
  result, 2.2 gives another one. This is an exception to the
  [stability promise](README.md#stability-promise): the 2.1 reading
  depended on the commas of the whole bracket, a trap rather than a rule.
  Run `rythme check` on code written for 2.1: every bracket whose meaning
  changes and that mixes commas and spaces gets W012; `rythme fmt` writes
  the new reading. In this repository, no example, exercise or test of a
  course changed meaning; one sample of the manual did (`print x -1`, now
  two arguments, in 3.15).
- `{a: 1 and: 2}` and `{a: Some(1) do: 2}`: a field named `and`, `or` or
  `do` no longer needs a comma before it.
- `rythme fmt` removes every comma between values (it kept `[x, -1]`), and
  writes `--x` for `- -x`.
- The grammar of tree-sitter (and so Zed and Helix) reads the spaces the
  same way; the language server already counted the arguments this way.
- `rythme help syntax`, `lists`, `essentials`, `fmt`, `explain W012`, the
  manual (3.16, now "Without commas: a space separates the values"),
  `docs/llms-full.txt` and the exercises show it.

### Values are shown without any comma (output change)

2.1 kept a comma where, without it, the code would have meant something
else: `[1, -2]`, `[[1], [2]]`, `[(), ()]`, `{a: 1, and: 2}`. With the new
rule none is needed: `print([1 -2])` shows `[1 -2]`, `[[1] [2]]`,
`[() ()]`, `{a: 1 and: 2}`, everywhere a value is shown (`print`, the REPL,
`inspect`, the messages of errors, `rythme test`, the steps view and the
debugger). What is shown still reads back as the same value.

### Fixed

- The long test of the formatter (`tests/format.rs`, which formats
  generated programs, respaces them and formats them again) added spaces
  that change the meaning: before a `(` (`unless ... f (y) end`,
  `each (xs, ...)`), a `[`, a `-` or a `..`, and after a `-` or a `..`. It
  now leaves those gaps alone, and checks every generated program again.
- With those programs, `rythme fmt` wrote a range `..` that started a
  continuation line against what followed (`.."a"`), which reads as a
  spread: it now keeps the space.

## [2.1.0] - 2026-12-13

Rythme 2.1 has one loop, `for`, to go through a list for its effects, and
shows every value the way it is written in code, without commas. Programs
whose output is compared to a text (`.out` files, tests of a course, scripts
that read the output of another) may need updating: see below.

### The `for` loop

`for x in xs do ... end` goes through a list, a dictionary or a set, one
element at a time, for its effects: it is `each(xs fn(x) ... end)` written
as a loop. Nothing changes: the body runs once for each element, and the
loop gives what `each` gives. To compute a value, use `map`, `filter`, `fold`
or recursion, as before.

```rythme
for x in [1 2 3] do
  print(x * 10)
end
for [i name] in enumerate(["Ada" "Alan"]) do
  print("{i}: {name}")
end
for {name age} in people do
  print(name age)
end
for k v in dict({"a": 1}) do
  print(k v)
end
```

- The name after `for` is a pattern, as the parameter of a function: a list
  (`[i x]`), a record (`{name age}`), a constructor... A dictionary gives
  two names, its key and its value.
- `for` is a keyword (16 now); `in` is one only after the names of a `for`,
  and stays a name everywhere else. A program that used `for` as a name gets
  an error that says so. `for` is no longer among the words of other
  languages that Rythme explains (E001): `while`, `loop`, `break` and
  `return` still are, and their help now shows `for` beside `map` and `fold`.
- Errors that say what to write: `for x in 5` (E005, a list, a dictionary or
  a set, as `each`), the wrong number of names for a dictionary (E004), a
  missing `in`, `do` or `end`, commas between the names, parentheses or
  braces as in other languages (E001, E020), in the eight languages.
- `rythme fmt` writes `for x in xs do`, without commas between the names,
  and keeps the body on its own lines. The steps view shows the loop as the
  `each` it is.
- The language server completes the keyword (and a snippet), explains `for`
  and `in` on hover, colors them, and finds the names of the loop (go to
  definition). The grammars of tree-sitter, VS Code, Zed and Helix,
  the website and the playground color them too.
- `rythme help loops`, `lists`, `essentials` and `learn`, the manual
  (3.17), the READMEs, the website, `docs/llms-full.txt` and a new example,
  `examples/loops.ry`, show it.

### Values are shown as they are written in code (output changes)

Rythme 2.0 showed lists, records, dictionaries and sets with commas:
`print([1 2 3])` showed `[1, 2, 3]`. **Rythme 2.1 shows every value the way
it is written in code, as `rythme fmt` writes it**: `[1 2 3]`,
`{name: "Ada" age: 36}`, `Some([1 2])`, `dict("a" => 1 "b" => 2)`,
`set(1 2)`, `[[1 2] [3 4]]`. Text inside a value keeps its quotes
(`["a" "b c"]`).

- Everywhere a value is shown: `print`, the REPL, `inspect`, `debug`, `text`,
  `"{xs}"` in a text, the messages of errors (E006), the differences of
  `rythme test`, the steps view and the debugger.
- A comma stays only where, without it, the code would mean something else,
  so that the text of a value read back as code gives the same value:
  `[1, -2]` (`[1 -2]` is `[-1]`), `[[1], [2]]` (`[1] [2]` is an index),
  `[(), ()]`; `[1 -2 3]` and `[[1 2] [3 4]]` need none. A record keeps a
  comma before a field named `and` or `or`.
- **Programs whose output is compared to a text may need updating**: an
  expected output written with 2.0 (`[1, 2]`) no longer matches (`[1 2]`).
  Run the program again and compare by eye, then write the new output; what
  a program computes is the same, only how a list, a record, a dictionary
  or a set is shown changes. A program that only prints numbers and texts
  shows the same thing as before.

### Performance

- **Values move at their last use instead of being copied**, printing the
  same: the virtual machine finds, for each function, which registers are
  still read after each instruction; a local name copied where nothing
  reads it again (the arguments of `insert(l x)`, `size(l) + size(r)`, a
  call in tail position) moves to its new register, a constructor pattern
  (`Node(l v r)`) moves the fields of a value that nothing else shares, and
  `{..r a: x}` updates the record in place when `r` is not read after it.
  Fewer counts of references go up and down, and less memory is touched.
  Code prepared for the debugger keeps its copies, so it shows the same
  local names. Also: a constructor called last builds its value without a
  copy of the constructor, a built-in function given to `map` or `filter`
  (`map(upper)`) is called without going through the general path of
  calls, and `map`, `filter` and `fold` check the number of arguments of
  the function given once instead of before each call. `bench/` (best time,
  this machine): `bst` 0.75 s to 0.43 s, `records` 0.15 s to 0.11 s,
  `match` 0.26 s to 0.20 s, `local` −9 %, `closures` −6 %, `count` and
  `text` −4 %, the others the same; in instructions, `records` −28 %,
  `bst` −18 %, `pipeline` −10 %, `closures` −8 %, `local` −8 %, `match`
  −6 %, `count`, `append` and `sort` −5 %.

## [2.0.0] - 2026-12-13

Rythme 2.0 is simpler: one name for each function and one way for each thing,
a short `rythme help` for a newcomer, the essentials of the language, and
READMEs and a website that start in one minute. Programs written for 1.x
that use a removed name get an error that says what to write, and
`rythme fix` rewrites them.

### Rythme 2.0 (breaking): one name for each function

Rythme 1 gave 76 built-in functions a second name, the one Ruby or REBOL
uses (`upcase` for `upper`, `probe` for `debug`). Two names for one thing
made the language harder to learn and to read, so Rythme 2.0 keeps only the
Rythme name.

- **Run `rythme fix` on your files** (`rythme fix *.ry`): it writes the
  Rythme name everywhere a removed name is used (a call, a method
  `x.upcase(...)`, a value `map(xs upcase)`, a name ending with `?`), as a
  safe fix, since each one was exactly that function. `rythme fix --dry-run`
  shows the changes first. A method without parentheses on a value whose
  kind the checker cannot know (`p.size` inside a block) may also be a field:
  there, the error comes when the program runs, and names the function.
- A program that still uses one gets an error that names the function to
  write: "`upcase` was removed in Rythme 2.0: use `upper`" (E003, E010 after a
  value, W005 for a method), in the eight languages, in `rythme check`, while
  running, in the editors and in `--format json` (with the fix).
- A program may give these names to its own functions and values (`fn
  size(tree)`, `form = ...`), as before.
- `rythme help ruby` and `rythme help rebol` are migration guides now: what
  is the same, what is written differently, and the Rythme name of each
  removed name. `rythme help upcase` says which function to use. The
  `aliases` fields of `rythme help --format json` stay, empty.
- `rythme version --verbose` no longer counts Ruby and REBOL names.
- **Functions that did what another way already does are removed too**:
  `has` (write `contains`, which does the same and more), `rest`
  (`drop(xs 1)`), `each_with_index` (`enumerate(xs).each do |[i x]| ... end`),
  `is_positive`, `is_negative` and `is_zero` (`x > 0`, `x < 0`, `x == 0`),
  `sort_desc` (`reverse(sort(xs))`), `count_by` (`tally(map(xs f))`) and
  `std_dev` (`stats(xs).std_dev`). Their error shows what to write, and
  `rythme fix` rewrites the call when its shape makes the new code exact
  (`rest(xs)`, `xs.sort_desc`, `filter(xs is_positive)`...), never when the
  program defines its own `sort`, `drop`... Each pair was checked: functions
  that only look alike stay (`equals_ignore_case` folds `ß` and `SS`,
  `is_upper` needs letters, `sort_by_desc` keeps the order of equal keys,
  `split_at` takes negative positions, `filter_map`, `unwrap_or_else`,
  `intersperse`, `most_common`, `from_entries` (a record, where `dict` makes a
  dict), `variance`, the `vector_*` functions, `time` and `now`, `inspect`,
  `format_number` (languages), `replace_all` (regexes)).

| Removed | Write |
|---|---|
| `puts` | `print` |
| `to_s`, `form` | `text` |
| `to_i` | `int` |
| `to_f` | `float` |
| `even?` | `is_even` |
| `odd?` | `is_odd` |
| `length`, `size`, `length?` | `len` |
| `upcase`, `uppercase` | `upper` |
| `downcase`, `lowercase` | `lower` |
| `strip` | `trim` |
| `include?` | `contains` |
| `start_with?` | `starts_with` |
| `end_with?` | `ends_with` |
| `select` | `filter` |
| `reduce`, `inject` | `fold` |
| `uniq` | `unique` |
| `each_slice` | `chunks` |
| `each_cons` | `windows` |
| `any?` | `any` |
| `all?` | `all` |
| `empty?` | `is_empty` |
| `key?` | `contains` |
| `lstrip` | `trim_start` |
| `rstrip` | `trim_end` |
| `casecmp?` | `equals_ignore_case` |
| `clamp` | `constrain` |
| `swapcase` | `swap_case` |
| `ljust` | `pad_right` |
| `rjust` | `pad_left` |
| `ord` | `char_code` |
| `chr` | `char` |
| `delete_prefix` | `remove_prefix` |
| `delete_suffix` | `remove_suffix` |
| `rindex` | `last_index_of` |
| `positive?` | `x > 0` |
| `negative?` | `x < 0` |
| `zero?` | `x == 0` |
| `nan?` | `is_nan` |
| `finite?` | `is_finite` |
| `detect` | `find` |
| `collect`, `map_each` | `map` |
| `rotate` | `rotate_by` |
| `combination` | `combinations` |
| `permutation` | `permutations` |
| `transform_values` | `map_values` |
| `transform_keys` | `map_keys` |
| `each_pair`, `foreach` | `each` |
| `to_h` | `dict` |
| `subset?` | `is_subset` |
| `disjoint?` | `is_disjoint` |
| `warn` | `print_error` |
| `probe` | `debug` |
| `ask` | `input` |
| `mold` | `inspect` |
| `rejoin` | `join` |
| `remove_each` | `reject` |
| `found?` | `is_some` |
| `none?` | `is_none` |
| `write` | `write_file` |
| `exists?` | `file_exists` |
| `info?` | `file_info` |
| `delete` | `delete_file` |
| `make_dir` | `create_folder` |
| `enbase` | `base64_encode` |
| `debase` | `base64_decode` |
| `dehex` | `url_decode` |
| `wait` | `sleep` |
| `quit` | `exit` |
| `has` | `contains` |
| `rest` | `drop(xs 1)` |
| `each_with_index` | `enumerate(xs).each do \|[i x]\| ... end` |
| `is_positive`, `is_negative`, `is_zero` | `x > 0`, `x < 0`, `x == 0` |
| `sort_desc` | `reverse(sort(xs))` |
| `count_by` | `tally(map(xs f))` |
| `std_dev` | `stats(xs).std_dev` |

### Added

- **Screens of a program that embeds Rythme.** `window::claim_main_thread_for_screens`
  and `MainThread::serve_with` let a program built on the crate show the frames of
  `play` and `app` on a screen of its own, through the trait `window::Screen`
  (each frame's pixels, and what the user did since the last one), even without
  the feature `window`. Rythme Mobile uses it to run these programs on Android.
- **`rythme help essentials`** (also `essentiel`, `basics`...): the few notions
  and the 29 functions most programs need (`print`, `input`, `read_file`, `text`,
  `int`, `float`, `parse_int`, `round`, `len`, `upper`, `lower`, `trim`, `split`,
  `join`, `contains`, `replace`, `map`, `filter`, `fold`, `sum`, `each`, `sort`,
  `reverse`, `first`, `get`, `count`, `find`, `unwrap_or`, `assert_eq`), each with a
  one-line example, in the eight languages. `builtins::ESSENTIALS` lists them.
- **`rythme help --all`** (and `rythme --help --all`): every command, topic and
  tool, the text `rythme help` showed until now.

### Changed

- **A shorter `rythme help`** for a newcomer: what Rythme is in one line, the six
  commands to start with (run a file, the interactive mode, `learn`, `new`, `test`,
  `help TOPIC`), five topics to begin with, and `rythme help --all` for everything,
  in 19 lines instead of 76. `rythme help TOPIC`, `rythme CMD --help` and
  `--format json` are unchanged.
- **`rythme help builtins` starts with the essentials**, then lists the other
  functions by category; the Ruby and REBOL names of the functions are no longer
  mixed into this list: they are in `rythme help ruby` and `rythme help rebol`
  (and the JavaScript equivalents in `rythme help javascript`), and `rythme help
  upcase` still names the function it is.
- **The READMEs start with "Start in 1 minute"**, in the eight languages: the
  installer, a five-line program, `rythme hello.ry`, `rythme learn`, then the
  manual, the examples and Facile. The details come after.
- **The website**: the first screen of the home page is one sentence, the line that
  installs Rythme, a small program and a *Start* button (to the tour of the
  language); the reference lists the essentials first, then the other functions by
  category.

## [1.2.0] - 2026-12-01

Rythme is for programming anything, not only the web: programs to give
away, the terminal, windows, games and desktop applications, and packages
from its own registry.

### Packages come from the registry

The package commands use the registry of packages (its code is in
`registry/`) instead of the git index `rythme-index`, which was never
created.

- **`rythme search`**, **`rythme info`**, **`rythme add`**, **`rythme
  install`** and **`rythme update`** ask its API v1. A version is the
  archive the registry gives (downloaded with `curl`), whose SHA-256 must be
  the checksum of the registry and of `rythme.lock`; its entries are listed
  with `tar` before it is opened (plain files and folders only, no path out
  of its folder), and checked again once written. A withdrawn version is no
  longer chosen, unless `rythme.lock` keeps it.
- **`rythme.lock`**: a package of the registry is locked by `version`,
  `registry` and `checksum` (no `git` line). The entries of a package index
  written by 1.1 are still read; Rythme 1.1 cannot read the new ones.
- **`rythme login`** keeps an API token, read from the standard input (never
  from the command line), in `RYTHME_HOME/credentials.toml`, readable only by
  its owner; **`rythme logout`** forgets it; the variable `RYTHME_TOKEN`
  comes first.
- **`rythme publish`** checks the package (`description`, `license`,
  keywords, no folder, `rythme check`, `rythme test`), makes its archive with
  `tar -czf` (`rythme.toml`, the `.ry` files, `README`, `LICENSE`,
  `CHANGELOG`), shows its files and checksum, then sends it;
  **`--dry-run`** only shows it. No git tag or `repository` is needed any
  more.
- **`rythme yank NAME@VERSION`** withdraws a version, **`--undo`** brings it
  back.
- Every refusal of the registry (401, 403, 404, 409, 413, 422, 429, 503) and
  a missing `curl` or `tar` have their own message, in the eight languages.
- Another registry: `registry = "..."` in `rythme.toml`, or the variable
  `RYTHME_REGISTRY` (https only; http on 127.0.0.1 or localhost). A package
  index of git or a folder stays possible with `index = "..."` or
  `RYTHME_INDEX`, as before, and so does `rythme publish --verify`.
- `--format json` of `search` and `info`: a new field `registry`, `index`
  is `null` with the registry, each package has `owners`, and the `commit` of
  a version of the registry is `null`.
- The template of the index (`packaging/index-template/`) is removed: it was
  only there to create the official index, which the registry replaces.
### Installed from Cloudflare R2, nowhere else

The two installers are served from Cloudflare R2, without GitHub, so that
the repositories can be private:

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

The release workflow puts them at the root of the bucket; the website, the
READMEs and `rythme upgrade` give these addresses, and the website's
*Install* page shows only the installers.

### `rythme build`: one program to give away

`rythme build hello.ry` writes `hello` (`hello.exe` for Windows), one
executable that runs the program on a computer without Rythme.

- The program is checked first (a program with errors is not built), and
  the file holds every Rythme file it uses: the files of `use`, and in a
  project those of `src/` and of its installed packages. Without a file, at
  the root of a project, its program is built.
- Every argument is the program's (`args()`, `options()`), never a command
  of `rythme`; the output, the errors and the exit code are those of
  `rythme run`.
- `-o OUTPUT` names the file; `--for linux-x86_64|linux-arm64|macos-arm64|macos-x86_64|windows-x86_64`
  builds for another system with the ready-made `rythme` of the same version
  from R2, checked against `SHA256SUMS` (`RYTHME_DOWNLOAD_URL` replaces the
  folder). For macOS, the program is signed again ad hoc when `codesign` is
  there; built elsewhere, it may need `codesign --force -s -` on the Mac.
- The file is a copy of `rythme` followed by the Rythme files and a fixed
  end (the length of the payload and the marker `%RYTHME-PROGRAM%`); the
  program writes its files once in a cache folder named by their SHA-256.

### The terminal and a small web server

Programs for the terminal (menus, games) and small servers, with nothing
more than the standard library of Rust and the system's C library (or the
console of Windows).

- `rythme help terminal`: `style(text styles)` (colors and styles, like
  `[:bold :red]`), `clear_screen()`, `move_cursor(row column)`,
  `hide_cursor()`, `show_cursor()`, `draw_screen(lines)` (a whole frame at once,
  without flicker) and `terminal_size()` (`Ok({columns rows})`).
- `read_key()` reads one key without Enter: `Ok("a")`, `Ok(:up)`,
  `Ok(:enter)`... and `read_key_timeout(ms)` gives `Ok(Some(key))` or
  `Ok(None)`, for a game that goes on between the keys. The terminal is in
  raw mode from the first key read (termios on Unix, `SetConsoleMode` on
  Windows); `input`, the end of the program and Ctrl-C give it back, and
  show the cursor again.
- Outside a terminal (a file, a pipe, the tests), `style` gives the text
  unchanged, the cursor functions write nothing, `draw_screen` prints the lines,
  and the keys and the size give `Err(message)`. `NO_COLOR` and
  `CLICOLOR_FORCE` are respected.
- `rythme help server`: `serve(port handler)`, a small HTTP/1.1 server on
  `std::net`. The handler receives `{method path query headers body}` and
  returns a text or `{status headers body}`. A bad request gets its error
  status (400, 408, 411, 413, 431, 505) and the server goes on; a mistake in
  the handler answers 500 and stops the program.
- In the playground and with `--sandbox`, these functions give an `Err` that
  says so, like `http_get`.
- The examples `snake` (a game) and `server`.

### Windows: drawings, games and desktop applications

Rythme programs more than the terminal and the web: windows, written like
the rest of the language, with values and functions in the style of Elm
(a first state, `step(state event)` for the next one, `draw` or `view` for
what to show). `rythme help window` sums it up.

- `play(settings init step draw)` runs a game or an animation: `draw(state)`
  gives shapes at each frame, `step` gets `{tick: seconds keys: [...]}`,
  `{key: "a"}`, `{key: :left}`, `{key_up: k}`, `{click: {x y}}`,
  `{release: {x y}}` and `{move: {x y}}`, and gives `:quit` to stop.
- `app(settings init step view)` runs a desktop application: `view(state)`
  gives widgets (`label`, `button`, `text_field`, `checkbox`, `list_box`,
  `row`, `column`), laid out and drawn by Rythme; a click or a key sends the
  message of its widget to `step`.
- Shapes are records: `rect`, `circle`, `line`, `polygon` and `text_at` (a
  bitmap font built in, no font file), filled or outlined
  (`{..shape fill: false}`), in colors written `:red`, `"#ff8800"` or
  `{r g b a}`.
- Without a window: `events: [...]` in the settings replays events and gives
  the last state (for tests, and in the playground); `render(width height
  picture)` gives the pixels and their checksum, `pixel(image x y)` reads one,
  `save_png(image path)` writes a PNG file (with the standard library only),
  and `RYTHME_SCREENSHOT=frame.png rythme game.ry` writes a frame of `play` or
  `app` without opening a window.
- The window itself comes from the crate `minifb` (Linux with X11 or Wayland,
  macOS, Windows; nothing to install to build on Linux but a C compiler),
  behind the Cargo feature `window`, on by default. Without it, and in the
  playground, `play` and `app` give an `Err` that says so. The `rythme`
  program keeps its first thread for the windows, as macOS requires.
  `rythme version --verbose` says whether this build has windows.
- A program that already gives one of these names (`label`, `row`, `line`,
  `play`...) to something of its own keeps running without a warning (no
  W003 for them).
- Two examples, drawn without a window by the tests:
  [`examples/window/pong.ry`](examples/window/pong.ry) and
  [`examples/window/todo.ry`](examples/window/todo.ry).

## [1.1.0] - 2026-12-01

### Its own installers, on Cloudflare R2

Rythme installs itself, without Rust or cargo: the two installers download
the ready-to-use program from Cloudflare R2, then check its SHA-256
checksum.

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

- Each version tag builds the programs for Linux (x86_64, arm64), macOS
  (arm64, x86_64) and Windows (x86_64) and puts them, with `SHA256SUMS` and
  the two installers, in the bucket `rythme` of Cloudflare R2:
  `releases/<tag>/` and `releases/latest/`. This is the first version there.
- Nothing goes through Homebrew, winget, crates.io or GitHub releases: their
  templates are removed. Building from the source stays possible, with
  `cargo install --git https://github.com/maxlestage/Rythme rythme` (the
  program is named: without it cargo stopped, the repository holding three).
- `rythme upgrade` gives the command of the installer, or the cargo command
  when Rythme was built with cargo.
- `rythme install facile` installs Facile, the web framework, the same way:
  its ready-to-use program from R2 (`facile/latest/`, or `--version`),
  checked against `SHA256SUMS`, put next to `rythme` (or in `--dir`).
- The website (home and *Install*, in the eight languages), the READMEs and
  the guide for contributors say it.

### Without commas, as in REBOL

The commas between the elements of a bracket may be left out, everywhere
elements follow each other: lists (`[1 2 3]`), the arguments of a call
(`f(a b)`), records (`{name: "Ada" age: 36}`), calls without parentheses
(`print x y`), the parameters of a function or a block (`fn add(a b)`,
`do |acc x|`), patterns (`[first ..rest]`, `Rect(w h)`), types
(`Result(Int Text)`) and the fields of a variant. `;` was never needed
either: a new line ends a statement.

- Every program written with commas keeps its meaning: a bracket is read
  with commas first, exactly as before, and read again without them only
  when that fails between two elements, or when a bracket inside it is
  written without commas (`[[1 2] [3 4]]` is two lists, not an index).
  Without commas, a `[`, a `(`, a `-x` or a `..x` after a space starts the
  next element; elsewhere `[n -1]` stays `n - 1`.
- `rythme fmt` writes code without commas. It keeps one only where the next
  element would continue the one before (`[x, -1]`, `[a, [0]]`,
  `[0, ..xs]`), never one after the last
  element, and it checks the syntax tree as always. Values are still shown
  with commas: `print([1 2])` shows `[1, 2]`.
- Every example, exercise (and its solutions, in the eight languages),
  sample of the manual and of the guides for teachers, the help, the guided
  tour, the examples of the built-in functions and `docs/llms-full.txt` are
  written without commas; the manual has a section for it (3.16), `rythme
  help syntax` and `rythme help rebol` say it.
- The messages too: the code an error, a warning or the help of a function
  gives as an example is written without commas (`remove(record "name")`,
  `text(x 2)`), in the eight languages, as is the code quoted in the
  sentences of the manual and of the exercises.
- Signatures and types are shown without commas too: `map(list f)` in the
  help, the errors, `rythme doc`, the hover and the signature help of the
  editors (which still read a signature written with commas), `Result(Int
  Text)` and `{name: Text age: Int}` for a type, `Rect(_ _)` and `[_ ..]`
  for a case that is missing. A value that is shown keeps its commas
  (`[1, 2]`, `Rect(1, 2)`, `set(1, 2)`), as do the fixes `rythme fix`
  writes.
- The home page of the site says it (a card, a row of the habits table, the
  guided tour), in the eight languages.
- `rythme fmt` leaves the comma out between parameters and in patterns
  where nothing can be indexed or subtracted: `fn learn(net [x target])`,
  `fn f(x -1)`, `{name ..} = person`.
- The examples that needed a comma are written another way (a negative
  number or a list first, a longer list, `[r c - 1]` for a neighbour), in the
  manual, the examples, the built-in functions, the exercises and the guide
  for teachers, whose sample is now an average. List patterns are quoted as
  `[first ..rest]`. A signature with several forms separates them with `|`:
  `random(a b) | random(list)`.
- The language server counts an argument written after a space for its
  signature help, and the Tree-sitter grammar reads code without commas.

### As few words as REBOL

REBOL showed how far a small language goes with a few words that say what
they do. Rythme takes that simplicity, keeping its values that never change
and its errors that are values:

- `read(source)`: one word for every place a text comes from, a file
  (`read("notes.txt")`, like `read_file`) or a web address
  (`read("https://example.com")`, like `http_get`), as REBOL's `read`; the
  checker knows it, the debugger refuses it in its `print` (the network may
  answer), and the sandbox and the browser give an `Err` (301 built-in
  functions now).
- REBOL names, second names exactly like the Ruby ones (same function, same
  messages, free for a program to use for something else, without W003):
  `probe` (`debug`), `ask` (`input`), `form` (`text`), `mold` (`inspect`),
  `rejoin` (`join`), `length?` (`len`), `uppercase` and `lowercase`,
  `foreach` (`each`), `map_each` (`map`), `remove_each` (`reject`), `found?`
  and `none?`, `write` (`write_file`), `exists?`, `info?`, `delete`
  (`delete_file`), `make_dir` (`create_folder`), `enbase`, `debase`, `dehex`,
  `wait` (`sleep`) and `quit` (`exit`). `rythme help NAME`, `rythme help
  builtins`, the language server, `rythme doc`, the site's page of each
  function and `docs/llms-full.txt` name them as REBOL names;
  `rythme version --verbose` counts them apart.
- The habits of REBOL get a message that says how Rythme writes them:
  `x: 10` (`x = 10`, with a fix for `rythme fix`), `%notes.txt` (a text),
  `'ok` (the symbol `:ok`), `either`, `func`, `does`, `prin`, `forever`,
  `until`, `attempt`, `halt`, `make`, `pick`, `second`, `what`.
- `rythme help rebol` (or `rebol3`, `r3`) sums up what is the same and what
  is written differently, in the eight languages; the manual (EN and FR,
  section 6), the READMEs and the grammars of VS Code (`length?`, `found?`,
  `none?`, `exists?`, `info?`) know it.

Nothing else changes: every program that ran before runs the same.

### What JavaScript has too

[`docs/javascript.md`](docs/javascript.md) goes through the standard library
of JavaScript (`Math`, `Number`, `String`, `Array`, `Object`, `Map`, `Set`,
`JSON`, `Date`, `RegExp`, `Promise`, and the web APIs `console`,
`setTimeout`, `URL`, `URLSearchParams`, `crypto`): what Rythme has under
another name, and what it leaves out on purpose. The 15 functions it was
missing are added (300 built-in functions now):

- numbers: `cbrt`, `hypot(x, y)`, `sinh`, `cosh`, `asinh`, `acosh`, `atanh`
  (outside their domain, E023 like `asin`);
- lists: `find_last` and `find_last_index`;
- `sleep(seconds)`, and `uuid()` (version 4, from the numbers of `random`:
  `random_seed` makes it repeatable);
- the web: `parse_url` (a Result of the parts of an address), `parse_query`
  (a dict of decoded texts) and `format_query` (a record or a dict as a
  query), `sha256(text)`.

`rythme help javascript` (or `js`, `typescript`) sums it up, and a
JavaScript name gives the Rythme one in the messages: `xs.findLast(f)` says
"in Rythme, this is called `find_last`". Like every built-in function added
after 1.0, a program that defines one of these names gets the warning W003;
`sign` is not added for that reason, since the manual and the help define
their own `sign` as an example.

The site has a page for each built-in function, like MDN's, in the eight
languages (`/en/reference/find_last/`): its syntax and documentation, its
example with a button that opens it in the playground, its Ruby names, what
JavaScript writes for it, the command of the terminal, the functions to see
with it, and the ones before and after it in the reference. The list of the
reference links to them; they are in the sitemap, the static export and as
Markdown for AI assistants (`index.md`).

### Tasks: `async fn` and `await`

Functions that run at the same time, on the other cores: `async fn fetch(url)
= ...` starts when it is called and gives a `Task` at once; `await task`
gives its result, and `await_all(tasks)` the results of a list of tasks.

- No program changes meaning: `async` is a keyword only right before `fn` and
  a function name, and `await` is a built-in function that can also be
  written without parentheses before a name, a constructor or a list
  (`await task`, `await fetch(url) + 1`); elsewhere both stay names.
- Values never change, so tasks need no locks: each one runs on a worker
  thread with an interpreter of its own and the program loaded again (its
  definitions, without its other top-level statements); arguments and
  results are copied. Where that is not possible (the REPL, the playground,
  an argument that is a function), the task runs when it is called, with the
  same result.
- An error in a task stops the program at its `await`, with the task's
  message. `rythme check` knows that a call of an `async fn` gives a `Task`
  (`Task + Int` is E005, with a help that says to write `await`), and what
  `await` gives.
- The formatter, `rythme help async` and `rythme help await`, the manual
  (4.11, EN and FR), the VS Code and Tree-sitter grammars, the site and the
  playground know them.

### A lighter playground

The website's playground downloads its interpreter with English and French
only, and the catalog of the page's language beside it: adding a language no
longer grows the download.

- A feature of the crate, `runtime-catalogs`: `t!` and `lang::pick` find
  the other languages in catalogs registered while running
  (`lang::register`), files written by `lang::catalog`. Without the feature
  (the command, the standalone playground), nothing changes.
  `tests/catalogs.rs` checks that both give the same messages and help, in
  every language.
- The playground's WebAssembly goes from 4.5 MB to 2.1 MB (1.05 MB to
  0.58 MB in Brotli); each catalog is about 90 KB in Brotli, fetched with it,
  cached and kept offline. On a slow phone, the first run comes 2 s sooner.
  If a catalog cannot be fetched, the messages are in English and a note
  says so.

### Italian and Japanese

Rythme now speaks eight languages: Italian (`--lang it`, `it_IT`) and
Japanese (`--lang ja`, `ja_JP`) join English, French, Spanish, German,
Portuguese and Chinese.

- Every message, help page, explanation of a code, documentation of a
  function, page of `rythme learn`, file of `rythme new` and exercise of
  `rythme exercise` (with its reference solution) in both languages; the
  topics of `rythme help` under their Italian and Japanese names
  (`rythme help liste`, `rythme help リスト`). Japanese characters take two
  columns: the `^` stay under the code.
- The website in both languages (`/it/`, `/ja/`), with its playground, its
  examples and the guide for teachers (`docs/teaching.it.md`,
  `docs/teaching.ja.md`); `README.it.md` and `README.ja.md`; the VS Code
  extension (`package.nls.it.json`, `package.nls.ja.json`, and `it`, `ja` for
  `rythme.language`); `"it"` and `"ja"` for `language` in the JSON output.
- The playground's WebAssembly grows by about 0.85 MB (0.15 MB in Brotli)
  with the two catalogs.

### The package index

Packages are found and shared by name, beside the dependencies from git or
a folder (manual 7.11, `rythme help packages`). The index needs no server:
it is a public git repository with one file per package
(`packages/NAME.toml`: description, repository, license, keywords, authors,
and for each version its tag, its commit and a checksum of its files), by
default `https://github.com/maxlestage/rythme-index` (to be created by the
owner from `packaging/index-template/`, which has its README, an example
entry and the workflow that checks its pull requests).

- **`rythme search WORDS`** and **`rythme info NAME`** read a copy of the
  index kept in `RYTHME_HOME/index`, without a network (`--update` gets the
  newest one; without a network the copy is used, with a warning), with
  `--format json` (`"command": "search"` and `"info"` in
  `docs/rythme-output.schema.json`).
- **`rythme add NAME[@RANGE]`** writes `NAME = { version = "^1.2.0" }` at the
  end of `[dependencies]` (the rest of `rythme.toml` untouched), then
  installs; `rythme.lock` keeps the version, the exact commit and the
  checksum, so `rythme install` needs neither the index nor the network
  afterwards.
- **`rythme update [NAME...]`** takes the newest version within the range of
  each dependency (`^1.2.0`, `~1.2`, `=1.2.0`, `>=1.2.0, <1.5.0`, as in
  Cargo and npm; withdrawn versions are never chosen) and the commit of each
  tag of git now, and lists what changed.
- **`rythme publish`** checks a package (`description`, `license` and
  `repository` in `rythme.toml`, a clean git repository, the tag of the
  version on the current commit and in the repository, `rythme check` and
  `rythme test`, a name and a version free in the index), then prints its
  entry and the steps of the pull request: it never sends anything.
  `rythme publish --verify FILE...` checks entries for the index's CI.
- **Safety**: names of packages are Rythme names (no path in them),
  addresses use https, ssh or file only (git is limited to these
  protocols), git runs without hooks, the files of each version must have
  the checksum of the index, and nothing of a package runs when it is
  installed.
- `rythme.toml` accepts `description`, `license`, `repository`, `keywords`,
  `authors` and `index` (another index: an address, or a folder read as it
  is; or the variable `RYTHME_INDEX`), lists of texts on one line, and
  dependencies `{ version = "..." }`. Files of 1.0 read the same.
### Embedding

- **Programs that embed Rythme can give records of functions** (`db.all(q)`,
  `mw.cors(...)`, the way [Facile](https://github.com/maxlestage/Facile) does):
  the checker knows the fields of a record found among the interpreter's
  names, so calling one checks its number of arguments (E004), and a
  misspelled one is reported (W005) with the closest field suggested. A
  function given under the name of one of the language (`db.all`) is not
  taken for it. `tests/embedding.rs` shows how.
- **A function given by the embedding program may be defined again**
  without W003: a web page's own `fn header(...)` hides the framework's
  `header` element on purpose. The language's own functions still warn.

### Rythme and AI assistants

AI assistants and coding agents can now learn Rythme, write it and fix their
own mistakes in a loop (manual 7.10, README "AI assistants"):

- **`--format json`** for `rythme check`, `run`, `test`, `fix`, `explain` and
  `help`: one JSON document (`"version": 1`, described by
  `docs/rythme-output.schema.json`) with each diagnostic's stable code,
  severity, message in the chosen language, file, line/column and byte
  ranges, labels, notes, help, call trace and fixes as text edits; the
  output of the program for `run`, each test for `test`, every built-in
  function (signature, doc, example, Ruby names, arity), keyword, topic and
  code for `help` and `explain`. The messages for people stay the default.
- **Fixes**: diagnostics carry the exact change when it is known (a misspelt
  name, a missing `use`, `a ? b : c`, `&&`, `===`, `<>`, `let`, `def`,
  `elif`, `return`, `lambda`, `=>`, `|x| ...`, `f"..."`, `"n = " + n`,
  `"%s" % x`, `xs[1:]`, `Math.sqrt`, a missing `then`...), marked safe or a
  guess. **`rythme fix FILE`** applies the safe ones until none is left
  (`--dry-run` prints a diff, `--all` also applies the guesses); the
  language server offers them all as quick fixes.
- **`rythme help llms`** prints `docs/llms-full.txt`, the whole language in
  one text for a model (rules, syntax by example, every built-in function,
  habits from other languages, every code), and `rythme help llms.txt` its
  index `docs/llms.txt`; both are generated from the sources and tested.
- **`rythme mcp`**, a Model Context Protocol server (stdio): run in a
  sandbox with a time and memory limit, check, test, fix, format, explain,
  help, steps, and the reference as a resource. `rythme run --sandbox`,
  `rythme test --sandbox` and `RYTHME_SANDBOX=1` keep a program away from
  files, folders and environment variables.
- **`AGENTS.md`** for the agents of contributors, and in
  every project made by `rythme new`.
- **Messages for the habits of other languages**: named arguments, `n = n +
  1`, `x += 1`, slices, `|x|` and `->` lambdas, Kotlin blocks, format
  specifiers, `Math.`, `yield`, `case`/`when`, `{name = 1}`, an `if` without
  `else` on one line... now say exactly what to write, in every language.
- **The website for assistants**: `/llms.txt` (with the addresses of the
  site) and `/llms-full.txt`, linked from every page and from `robots.txt`,
  saved for offline use; every page with content also as clean Markdown
  (`/en/learn/index.md`: the code fenced as `rythme`, run by the tests
  through the real interpreter), advertised by a `<link rel="alternate">`;
  structured data (JSON-LD: Rythme, its interpreter with version, license
  and download, the code of *Learn* and of the examples); a page *For AI
  assistants* (`/{lang}/ai/`, in the six languages) with the message to
  paste, the MCP configurations for Cursor and VS Code with copy buttons, the loop of `--format json` and `rythme fix`,
  and `AGENTS.md`; and **Copy for AI** in the playground, which copies the
  program and its output or errors as Markdown, ready for a chat.

### Language

- **Types written in the code, optional and checked**:
  `fn area(w: Int, h: Int) -> Int = w * h`, `total: Float = 0.0`,
  `type Shape = Circle(radius: Float) | Dot`, `xs.map do |n: Int| ... end`.
  The types are those of the messages (`Int`, `Float`, `Text`, `Bool`,
  `Unit`, `Symbol`, `List(Int)` or `[Int]`, `Set(T)`, `Dict(K, V)`,
  `Option(T)`, `Result(T, E)`, `Record`, `Function`), records with at least
  some fields (`{name: Text}`), functions (`fn(Int) -> Bool`), the types of
  the program (`Shape`, `geometry.Shape`) and type variables (`a`). Running
  never looks at them. `rythme check` reports a value, an argument or a
  result that surely has another type, and a type that does not exist, with
  the new code **E027** (explained in every language); it also uses them: a
  parameter has its type inside its function, a call gives the written type
  of its result (`first_of(xs: List(a)) -> a`), across used files too. They
  are read only where nothing could be written before: every program written
  for 1.0 keeps its syntax tree (checked on the examples, the manual, the
  tests and 260 000 generated programs). `rythme fmt`, hover and signature
  help of the language server, `rythme doc`, the Tree-sitter, Helix, Zed
  and VS Code grammars, `rythme help types` and the manual (4.10) know them.
- **Types with parameters**: `type Tree(a) = Leaf | Node(left: Tree(a),
  value: a, right: Tree(a))`, `type Pair(a, b) = Pair(first: a, second: b)`,
  then `fn total(t: Tree(Int)) -> Int` or `p: Pair(Text, Int) = ...`. The
  parameters are type variables (one lowercase letter: a longer word stays
  a type named as in another language, which `rythme check` renames), used
  in the types of the fields; running never looks at them. `rythme check`
  reports, with E027, a value whose contents surely have another type
  (`Node(Leaf, "two", Leaf)` for a `Tree(Int)`, shown as `Tree(Text)`), a
  constructor whose type variable gets two types, a wrong number of types
  (`Tree(Int, Text)`), and parameters that are not one letter, written twice
  or missing (`type Box(a) = Box(value: b)`); it uses them as it uses those
  of `List`: the fields of a `Tree(Int)` are Ints in patterns, a call gives
  the types found in its arguments (`fn first_of(p: Pair(a, b)) -> a`),
  across used files too. `Tree` alone holds anything. Read only where `=`
  was the only thing allowed after the name of a type: every program of the
  repository, the manual and 457 000 generated programs (292 000 that parse)
  keep exactly the same syntax tree. `rythme fmt`, `rythme doc`, the
  Tree-sitter (regenerated) and VS Code grammars, `rythme help types`,
  `rythme help syntax`, `rythme learn`, E027's explanation and the manual
  (4.10, Appendix A) know them.
- **A symbol may end with `?`**, as in Ruby: `:even?` is one symbol. It was
  read as `:even` followed by the operator `?`, which the checker always
  refuses (E016) before running, so no program that ran changes meaning (a
  fuzz test puts the old reading in thousands of programs made from the
  examples and the tests: every one is refused). `rythme fmt` keeps the space
  in `:even ?`; the VS Code and Tree-sitter grammars know the new form.

### Library

- **CSV**: `csv_parse(text, separator)` (`Ok(rows)`, lists of texts),
  `csv_records(text, separator)` (`Ok(records)`, one record per line with the
  names of the header as fields, in the order of the columns) and
  `csv_format(rows, separator)` (lists of fields or records; quotes only where
  they are needed). RFC 4180: fields between quotes with separators, line
  breaks and doubled quotes inside, `\n` or `\r\n`, an optional final line
  break, empty lines skipped, a BOM skipped. The separator is `","` by default,
  `";"` for French spreadsheets, `"\t"` for tabs. A text that is not valid CSV
  is an `Err` with the line and the column of the mistake, in every language
  of the messages; a header with two columns of the same name or a line
  without as many fields as the header too. `rythme help csv`, the manual
  (6, *CSV*) and `examples/grades.ry`.
- **Draws that can be repeated**: `random_seed(n)` makes the draws of
  `random` and `shuffle` that follow the same on every run, and
  `rythme run --seed N file.ry` does it for the whole run. Same seed, same
  version of Rythme: same draws. Without a seed nothing changes.
  `rythme help random`, the manual (6, *Chance and seeds*, and 7.1).
- **Numbers for machine learning**, over lists: vectors are lists of
  numbers, matrices lists of rows. `dot`, `norm`, `vector_add`,
  `vector_sub`, `vector_mul`, `vector_scale` (vectors or matrices of the same
  shape), `zip_with`, `matmul` (by a matrix or a vector), `transpose`,
  `zeros`, `ones`, `identity_matrix`, `shape`; `sigmoid`, `tanh`, `relu`,
  `softmax`; `stats` (a record: count, mean, median, std_dev, min, max),
  `variance`, `std_dev`, `percentile`, `argmax`, `argmin`, `normalize`;
  `random_normal`, `random_choice_weighted` and `train_test_split`, which
  follow `random_seed`. Computed in Rust (a product of 100×100 matrices
  takes about 0.4 ms), given back as Floats. A mistake of shape names both
  shapes; empty or ragged lists, `nan` and deep nesting never crash.
  `mean`, `median` and `average`, which exercises and examples define, stay
  free: `stats(xs).mean`, `percentile(xs, 50)`.
- **Slopes**: `derivative(f, x)` and `gradient(f, xs)`, by central
  differences, keeping only the digits the calculation makes sure of
  (`derivative(fn(x) = x * x, 3)` is `6.0`).
- **Charts as text**: `plot(ys)`, `plot(xs, ys)` and `histogram(xs, bars)`
  give a text to print, lined up by display width, the same everywhere.
- **HTTP requests**: `http_get(url, headers)` and `http_post(url, body,
  headers)` give `Ok(text)` or `Err(message)` (no network, a wrong address,
  an error status, a 30-second timeout, TLS). They run the program curl, as
  `rythme install` runs git: no new dependency; the address, the headers and
  the body go through its standard input, never its command line. In the
  playground, an `Err` says they are not available.
- `rythme help ml` (also `ai`, `ia`, `ki`...), the manual (6, *Machine
  learning*, *Charts as text*, *The web*), `bench/ml.ry`, ten AI examples
  (linear regression, perceptron, a network learning XOR, k-means, k nearest
  neighbours, naive Bayes, a Markov chain, minimax, breadth-first search, a
  genetic algorithm), and six AI exercises
  (31 to 36) in every language of `rythme exercise`.
- **The library, completed** after an audit against Ruby's core, Python's
  builtins, `itertools`, `statistics` and `string`, and Elixir's `Enum`,
  `String` and `Map` ([`docs/stdlib-audit.md`](docs/stdlib-audit.md)): 72
  new functions, all pure.
  - Text: `center`, `format(value, spec)` (the format specs of Python:
    `".2f"`, `">8"`, `"08,.2f"`, `"#x"`, `".1%"`...), `replace_first`,
    `occurrences`, `last_index_of`, `remove_prefix`, `remove_suffix`,
    `capitalize_words`, `snake_case`, `camel_case`, `kebab_case`,
    `swap_case`, `is_upper`, `is_lower`, `bytes`, `split_once`, `word_wrap`,
    `edit_distance`, `inspect`, `print_error`.
  - Numbers: `constrain` (Ruby's `clamp`), `divmod`, `binomial` (exact),
    `digits`, `to_base` and `from_base` (bases 2 to 36, any size),
    `is_positive`, `is_negative`, `is_zero`, `is_nan`, `is_finite`.
  - Lists: `find_index`, `update_at`, `rotate_by`, `intersperse`,
    `interleave`, `tally`, `count_by`, `most_common`, `unique_by`,
    `sort_desc`, `sort_by_desc`, `chunk_by`, `split_at`, `combinations`,
    `permutations`, `cartesian_product` (bounded: E023 beyond 10 million
    elements), `unzip`, `iterate`, `unfold`, `filter_map`; `zip` takes two
    lists or more.
  - Records and dicts: `dig`, `merge_with`, `invert`, `select_keys`,
    `reject_keys`, `map_keys`, `update(x, key, default, f)`; sets:
    `symmetric_difference`, `is_disjoint`.
  - Option and Result: `unwrap_or_else`, `expect`, `all_ok`.
  - Dates: `add_months`, `day_of_year`, and patterns for `format_date` and
    `parse_date` (`%Y %m %d %H %M %S %y %B %b %A %a %I %p %j %z %%`).
  - The web and statistics: `base64_encode`, `base64_decode`, `url_encode`,
    `url_decode`, `linspace`, `correlation`, `covariance`.
  - 26 more Ruby names: `clamp`, `swapcase`, `ljust`, `rjust`, `ord`, `chr`,
    `delete_prefix`, `delete_suffix`, `rindex`, `detect`, `collect`,
    `rotate`, `combination`, `permutation`, `transform_values`,
    `transform_keys`, `each_pair`, `to_h`, `warn`, `positive?`,
    `negative?`, `zero?`, `nan?`, `finite?`, `subset?`, `disjoint?`.
  - Each one is known to the checker (an argument that never fits is
    reported before running), documented with an example run by the tests,
    in the six languages, in `rythme help` (a block at the end of the topics
    `lists`, `text`, `dicts`, `errors` and `dates`), the manual (6, *More of
    the library*), the lists of the site, the playground and VS Code, and
    `docs/llms-full.txt`. Names that the examples and the exercises define
    (`is_prime`, `mean`, `median`, `clamp`, `merge`, `title_case`,
    `frequencies`, `factorial`, `sign`...) were left free.
- 283 built-in functions. Names from other languages point to the new ones
  (`parse_csv`, `DictReader`, `to_csv`, `srand`, `median`, `stdev`, `eye`,
  `randn`, `logistic`, `removeprefix`, `Counter`, `levenshtein`, `btoa`,
  `encodeURIComponent`, `strptime`...). As the stability promise says, a
  function of a program with one of these names stays its own (W003).

### Tools

- **`rythme CMD --help`** (or `-h`) for every command: its usage, its
  options and its exit codes, in the six languages (before the file for
  `run`, `steps`, `debug` and `-e`, whose following words belong to the
  program).
- **`rythme run -`** and `rythme -` run the program read from the standard
  input (also with `--format json`); **`rythme check FOLDER`** checks every `.ry` file of a folder.
- **`rythme completions bash|zsh|fish|powershell`** writes a completion
  script (commands, options, topics of `help`, codes of `explain`,
  languages, `.ry` files), and **`rythme man`** the manual page, in roff.
- **`rythme version --verbose`** adds the system, the languages, the numbers
  of functions and codes, and the version of the JSON output;
  **`rythme upgrade`** says which command installs the latest version,
  guessed from where Rythme is installed (nothing is downloaded).
- **A debugger: `rythme debug file.ry`.** Breakpoints on lines (`break 12`,
  `break geometry.ry:3`; a line without code moves to the next one) and on
  functions (`break fact`), `run`, `next`, `step`, `finish` (which shows the
  result), `continue`, `where` (the calls in progress with their arguments,
  `map` and the other built-in functions that call yours included), `frame`,
  `print` (any expression, computed in the paused call with values only:
  output, files, input, `exit` and chance are refused), `locals`, `list`,
  `help`, `quit`. Each pause shows the depth and how many calls of the same
  function are in progress; a call in tail position says that it replaced
  the frame of its caller. An error pauses where it happens, before its
  message. It works across files (`use`), blocks and local functions written
  one after the other. Messages in the six languages; `rythme help debug`,
  the manual (7.9, with a session checked by the tests).
- **`rythme dap`**: the same debugger for editors, with the Debug Adapter
  Protocol (launch, breakpoints on lines and functions, call stack, scopes
  and values that open, evaluate, continue, next, step in, step out, pause).
  The **VS Code extension** contributes the debugger type `rythme`: `F5` on a
  `.ry` file, a *Debug this file* button, a default launch configuration.
- Without the debugger, programs run at the same speed: the places where it
  may pause are only added to the code of a program it runs, and calls are
  followed through a check that the interpreter already makes (the
  instructions counted on `bench/` differ by 0.0 to 1.2 %).
- **The debugger names the parameters written as patterns** by their
  pattern in the definition that runs: `total([x, ..rest] = [1, 2], acc =
  0)` instead of `total(arg1 = [1, 2], acc = 0)`, in `where`, the pauses,
  `locals` and the call stack of `rythme dap`.
- **The language server completes the names of types** where a type is
  written: after the `:` of a parameter, of a name given a value, of a field
  of a variant or of a block's parameter, after `->`, inside `List(` or
  `Dict(Text, `, after `geometry.` for the types of a used file, with the
  type variables of the type being defined; it shows what a type of Rythme
  is, or the definition of a type of the program, on hover, goes to that
  definition, renames it and colors it (semantic tokens). The hover of a
  constructor shows the types of its fields and its type with its
  parameters (`constructor of the type `Tree(a)``), and so does
  `help(Node)` in a program.

### Documentation

- **The guide for teachers, up to date and in six languages**: grading a
  class with `rythme test --sandbox --format json` (and a Rythme program
  that turns the results into grades), the playground for students without
  an installation, `rythme steps` and the debugger to show how code runs,
  the messages in the students' language, the AI unit (exercises 31 to 36),
  types written in the code, and a policy for AI assistants in class.
  [`docs/teaching.md`](docs/teaching.md) and
  [`docs/enseigner.md`](docs/enseigner.md) are translated into Spanish,
  German, Portuguese and Chinese (`docs/teaching.es.md`, `.de.md`, `.pt.md`,
  `.zh.md`); the website shows each language its own guide, and each README
  links its own. The tests run the samples of every guide in its language.

### Fixed

- `rythme fix` and the suggestions for `x => ...` and `{name = ...}` no
  longer stop with an internal error when a character of several bytes
  comes right before the name (found by fuzzing).
- **`capitalize` uses the titlecase of Unicode** where it differs from the
  uppercase: `capitalize("ǆungla")` gives `ǅungla` (not `Ǆungla`), and so do
  `ǈ ǋ ǲ`; `ß` gives `Ss`, the ligatures `ﬁ ﬂ ﬀ...` give `Fi Fl Ff...`, the
  Greek letters with iota subscript keep it (`ᾳ` gives `ᾼ`), Armenian `և`
  gives `Եւ`, and Georgian letters stay as they are. A program that
  capitalizes one of these characters prints another text: a bug fix.
  `upper` does not change.
- **Found by auditing the tools around the interpreter** (with new fuzzers
  of the checker, the formatter, the fixes, the language server and every
  built-in function on edge values):
  - `from_base("0é", 16)` and `zeros(0, 10 ** 18)` (also `ones`) stopped
    Rythme with an internal error; they give `Err(...)` and E023.
  - The checker no longer reports a function that is never called on an
    empty value written in the code: `map_keys({}, len)`,
    `take_while("", len)`, `merge_with` of two records without a name in
    common (as it already did for `[]`). For `sum(list, f)`, it says that
    `f` must return a number (it said "true or false").
  - `rythme fix`: `else ()` goes where `else` was expected (inside
    `print(if x then y)`, not after the `)`), and `else ()` and `then` go
    before a comment that ends the line, not inside it; `fn f"..."` is no
    longer taken for an f-string.
  - A command-line word that is not UTF-8 (a file name made on another
    system) is a usage error (exit code 2) instead of a crash; `rythme fmt`
    says why a file cannot be read like the other commands (not UTF-8, saved
    in UTF-16...) and refuses unknown options written with one `-`.
  - `rythme.lock` must give a commit in hexadecimal and an address that git
    cannot take as an option.

### Performance

- **A bytecode virtual machine runs programs** instead of the interpreter
  that walked the syntax tree: functions are compiled once to instructions
  on registers (`src/vm/`), and the programs of `bench/` run up to about
  twice as fast (`count`, `fib`, `match`, `records`; 1.1 to 1.8 times for
  the others, as fast for `regex` and `ml`, which spend their time in
  built-in functions), printing exactly the same (output, errors with their
  places and traces, what the debugger and `rythme steps` show, the draws
  of `random_seed`). Calls are cheap: built-in functions are called
  directly, functions given to `map`, `fold`, `sort_by`... are called in
  place, and the instructions that read or update a field keep its
  position for records with the same fields.
- Every program of the repository (examples, exercises, benchmarks, the
  samples of the manual, the code in the tests) and millions of generated
  ones print the same as with 1.0, with `rythme run` and `rythme test`, in
  the debugger, with `rythme steps` and in the REPL; every kind of
  instruction runs under Miri (`cargo +nightly miri test --lib vm`).
- The limit of nested calls (E014) is now the same for every function:
  917 504 with `rythme` (it was about 900 000, fewer for functions that do
  more in each call), still 600 in the playground, which needs less of the
  browser's stack than 1.0, also when functions given to `map` or `fold`
  call them again.
- **The virtual machine is faster still**, printing the same: a value is
  16 bytes instead of 24 (a text or a list takes the 15 bytes after its
  tag); a value of a type keeps up to three fields in place and a record up
  to four, so making `Node(l, v, r)` or `{..r, a: 1}` takes one block of
  memory instead of two; the lists of Floats made by `matmul`,
  `transpose`, `vector_scale`, `softmax`... keep their numbers as they are
  (8 bytes each), read as they are by these functions; the value stack
  keeps its room, so that a function given to `map` or `fold` no longer
  writes its registers again at each call; a constructor called last, and
  a function of a group calling another one last, skip the path of calls;
  `None` and `Leaf` are kept by the instructions that read them. `bench/`
  (instructions, against 1.0): `local` −32 %, `bst` −20 %, `ml` −15 %,
  `records` −14 %, `match` and `sort` −13 %, `pipeline` −10 %, `closures`
  −9 %, `count` −5 %, `fib` −4 %, `append` −3 %; in time, `bst` 0.91 s to
  0.57 s, `local` 0.28 s to 0.17 s. The limits of nested calls are the same
  (917 504; 600 in the playground, which needs no more of the browser's
  stack than 1.0).
- **`find_all`, `split_by` and `replace_all` are no longer quadratic** on
  regexes that read far ahead: their searches skip the ways that an earlier
  search showed to lead nowhere, and share their memory. `a*b|a` on 40 000
  `a`s took about 30 seconds and now takes a few milliseconds; the matches
  are the same (`bench/regex.ry`).
- **Regexes about twice as fast**: a search tries the ways of a match one
  after the other, in order of preference, remembering each step and place
  it reached (so it never takes forever, and finds exactly the same matches
  and groups as before); it goes straight to the characters that can start
  a match, and reads classes like `[a-z]` from a table for ASCII characters.
  `bench/regex.ry`: 2.8 to 1.1 billion instructions (0.23 s to 0.11 s).
- **Fewer copies in the built-in functions**: numbers are written in texts
  without the machinery of Rust's `format!` (`bench/textbuild.ry`: 13 %
  fewer instructions), `take`, `drop`, `slice`, `first`, `last` and `rest`
  of a text copy the part once (`last` read the whole text), `chars` is
  20 % faster, `upper` and `lower` of short ASCII texts skip a copy.
- **A faster start**: the names of the built-ins are made with a faster
  hasher, and what the checker knows of them is no longer copied. `rythme
  hello.ry` runs 1.5 million instructions instead of 2.1 (most of the time
  left is the system starting the program).
- **Long programs are checked and formatted much faster**: reading a field
  (`p.name`) made the checker look at every constructor of the program
  (quadratic), it searched the list of built-ins at each call, and `rythme
  fmt` compared the syntax trees again when the code was already formatted.
  On a program of 25 000 lines: `rythme check` 3.6 to 1.6 billion
  instructions, `rythme fmt --check` 3.6 to 1.4, `rythme run` 3.8 to 1.7; in
  the language server, the diagnostics after opening it come in 0.34 s
  instead of 0.65 s, and formatting it takes 0.23 s instead of 0.48 s.

### Messages

- **A case of `match` on several indented lines** (`Ok(x) ->` then the
  lines, as in Ruby or Python) is explained: the error says that a case
  gives one expression and shows `Ok(x) -> do ... end`, instead of a hint
  about `==` or "put each case on its own line".
- **W011, index or subtraction instead of a call**: `show [1, 2]` and
  `show -1` at the start of a statement are an index and a subtraction as
  soon as the file gives `show` a value anywhere, even to a parameter of
  another function. The reading does not change, but where `show` is a
  function, `rythme check` (and the editor) now warns, shows where `show`
  gets its value, and asks for parentheses: `show([1, 2])`. A syntax error
  in such a line says it too. `rythme explain W011`, manual §3.15.
- **`condition ? a : b`** (Ruby, C, JavaScript) is explained: the error
  points at the `?` and says to write `if condition then a else b`, in the
  terminal and in the editor. Only code that was already an error gets it.
- **`record[:name]`** says that a symbol is not a text, and how to read the
  field (`r.name`, `r["name"]`, `get(r, "name")`), before running and while
  running (where it said "cannot use `[...]` on Record"). A dict missing the
  key `:a` but holding `"a"` (or the reverse) says so.
- **`:explain` alone** in the REPL shows how to use it and the known codes,
  instead of "unknown code"; an unknown code is named, like with
  `rythme explain`.
- **`rythme steps`**: an unknown option (`--bogus`) is an error that names
  it, with the closest option, like the other commands (it was read as the
  expression `--bogus`); the mistakes in the expression given after the file
  are shown in `<expression>:1:...`, not as one more line of the file.
- **`rythme.toml` with a section written twice** (two `[dependencies]`, or
  `[dependencies]` and `[[dependencies]]`, or a key and a section of the same
  name) is an error E025 at the second one, with the first, as TOML wants
  (keys written twice already were); it was read without a word.

### Website

- **Sharing links in the playground**: *Share* makes a link that opens the
  program (and its test mode). The program travels in the fragment of the link
  (`#code=`, compressed with deflate, URL-safe), never sent to any server, so
  the links work on GitHub Pages and offline. The link is copied (or handed to
  the share sheet of a phone) and shown in a field to copy by hand; programs too
  long for a link are refused with a message. Opening a link shows the program
  without replacing the saved draft until it is changed, with a notice and
  *Back to my draft*. In the six languages of the site.
- **A seed in the playground**: *Seed*, next to Run, takes a whole number:
  every run then makes the same draws of `random` and `shuffle` (like
  `rythme run --seed N`), and Test the same values of `check_all` and
  `sample` too (like `rythme test --seed N`). Empty, the draws change as
  before. A dice picks a new seed; the seed is kept with the draft, shown in
  the head of the output, and *Share* puts it in the link (`&seed=42`), so a
  teacher's link gives every student the same draws. In the six languages of
  the site.
- **Steps in the playground, and links that open on them**: *Steps* shows the
  calculation of the last expression (or of the selected code) one step at a
  time, with *Previous* and *Next*, a slider and the keyboard, the step before,
  what the program printed and the error if any, announced to screen readers.
  *Share* from the steps makes a link that opens on the same step
  (`&mode=steps&step=3`, with `&expr=` for a selected piece of code), and the
  tour of *Learn* opens on the steps of `fib(4)`. Offline too, in the six
  languages of the site.
- **Truly mobile first, as real phones show it**: nothing scrolls sideways any
  more with the text enlarged (Android's font size, Safari's and Chrome's text
  zoom), the page zoomed (down to a window of 180px), in landscape or with the
  keyboard open. Every word may break where the layout needs it (titles and
  buttons too), every one-column grid is `minmax(0, 1fr)` (a select, a field
  or a long seed widened the page), the language menu hangs under the bar and
  scrolls when the screen is short, the tools of the editor and the banners
  wrap, runs of spaces in an output wrap, deep code lines keep room to wrap.
  The editor's text is 16px on every touch screen, landscape included: iOS
  zoomed into it at 14px and the page then scrolled sideways. Every control is
  44px at least for a finger; the bar gets compact on short screens,
  titles shrink with the height in landscape, the editor fits above the
  keyboard, and opening the playground no longer scrolls the page by itself.
  The media queries only add room (`min-width`, `min-height`).
  `tests/pwa/mobile.js` (run by CI) checks all of it on emulated phones, in
  every language and page, with every menu and panel open.
- **The installed app updates itself**: a new version found when the app opens
  or comes back, before anything is touched, comes in by itself; so does a new
  version waiting when the app goes to the background with no field being
  edited, and at the next launch. The banner stays for the other cases, and
  nothing reloads while something is being typed. Pages are revalidated with
  the server by the service worker (GitHub Pages kept them 10 minutes).
- **The website is fast on a slow phone**: on Lighthouse's mobile profile (CPU
  4× slower, 1.6 Mb/s, 150 ms), the home page works in 0.8 s instead of 1.5,
  the playground's menus in 0.9 s instead of 2.1, and its first run comes in
  5.7 s instead of 18.4 (5.0 instead of 28.5 when the service worker shares
  the network, as on a real phone). The server sends everything compressed:
  the bundles from Brotli and gzip copies made once at build time
  (`site/build.sh`, the interpreter 3.2 MB → 0.8 MB), the pages and the rest
  on the fly; files linked with `?v=` are kept a year
  (`immutable`), pages are revalidated with an `ETag`. The playground compiles
  the interpreter once and hands it to its worker (no second download, a
  worker started again after *Stop* is ready at once), fetches its examples
  and its worker's script while the interpreter downloads, and lets the
  service worker save the site only after its first run. On GitHub Pages,
  GitHub's gzip does the compression. `site/tests/pwa/speed.js` measures it.
- **The bar stays at hand in landscape**: on a short screen it is compact and
  still sticks to the top, so the burger is always reachable; with the keyboard
  open in the playground it scrolls away, leaving the editor the height above
  the keyboard.
- **GitHub Pages**: the `Website` workflow says in its summary whether the
  source of Pages is "GitHub Actions", and while it is "Deploy from a branch"
  waits for GitHub's own build of the README to end, so that the site always
  deploys last instead of sometimes being replaced (a 404).
- **The website is Rust in the browser too**: its menus, themes, installable
  app, service worker and playground were hand-written JavaScript (about 1,700
  lines); they are now Rust compiled to WebAssembly (`site/client`), and the
  playground runs the interpreter from Rust, in a web worker, rather than
  through the C functions of `rythme.wasm`. Same pages, same behavior, same
  strict Content-Security-Policy (`'wasm-unsafe-eval'` for WebAssembly); the
  only JavaScript left is what wasm-bindgen generates, the lines that start
  the bundles, and the one line that applies the theme before the first paint.
  Building the site needs `wasm-bindgen-cli` 0.2.129 (`site/build.sh`
  installs it).
- **Five new sections of the website**, in the eight languages, each with its
  Markdown, structured data, place in the sitemap and in the offline app:
  *Install & tools* (`/{lang}/install/`: the ways to install of the README,
  `rythme upgrade`, the completions and `rythme man`, VS Code, Zed, Helix and
  Tree-sitter, the language server, the debugger and `rythme dap`, `rythme
  mcp`); *Reference* (`/{lang}/reference/`: every built-in function with its
  signature, documentation and example, and every error and warning code
  with its explanation, one anchor each, like `/en/reference/#E014`, made from
  `BUILTINS` and `help::CODES` at build time, with a filter that leaves the
  whole list without the browser side); *Packages* (`/{lang}/packages/`: the
  index, `rythme.toml` and ranges of versions, publishing, safety); *Rythme at
  work* (`/{lang}/work/`: CSV, JSON, logs and a command-line tool that run in
  the playground, tests and CI, `--format json`, the stability promise, the
  speed of the virtual machine as `bench/` measures it); *Exercises*
  (`/{lang}/exercises/`: the 36 exercises of `rythme exercise` by level, each
  opening in the playground with its tests, in the language of the page). The
  site's server now depends on the interpreter, so these pages cannot fall
  behind it.
- **The menu**: the five sections follow the other links in the burger menu
  of a phone, and open from *More* in the bar of a computer; without the
  browser side they are plain links. The footer lists every page.
- **Up to date with the language**: *Learn* has a ninth idea, types written
  in the code with a type with parameters (`type Tree(a)`) and E027; the
  commands of the home page add `rythme search`, `rythme exercise`, `rythme
  debug` and `rythme upgrade`; the AI page shows `run --format json -` from
  the standard input; `/llms.txt` lists the new pages and the eight
  languages; every description for search engines has 160 characters or
  fewer.

### Dependencies

- Every dependency at its latest version. The interactive mode uses
  `rustyline` 19 (was 14): history, completion, colors and code on several
  lines work as before. The website builds with `walrus` 0.28 (was 0.27) and
  `wasm-bindgen` 0.2.130 (was 0.2.129): building it needs `wasm-bindgen-cli`
  0.2.130 (`site/build.sh` and the Dockerfile install it). No minimum
  version of Rust is set: the latest stable one builds Rythme.

## [1.0.0] - 2026-10-18

The first stable version: every item of the [roadmap](ROADMAP.md) is done.
It gathers the pull requests #3 to #10 and the 1.0 release itself.

### Language

- **Modules with names**: `use geometry`, `use shapes/circle`,
  `use "geometry.ry" as geo`, then `geometry.area(2)`; names starting with
  `_` stay private to their file. Plain `use "x.ry"` keeps working.
- **Ruby style**: blocks given to calls (`xs.map do |x| x * 2 end`,
  `xs.select { |x| x > 2 }`), method chains without parentheses and over
  several lines (a field wins over a function), names ending with `?`
  (`even?`, `fn adult?(p)`), `unless ... then ... else`, symbols (`:ok`),
  `"#{x}"` in texts, and the Ruby names of the library (`puts`, `upcase`,
  `select`, `reduce`, `size`...) as real built-in names.
- **Calls without parentheses** at the start of a statement or of a result:
  `puts "Hello"`, `print x, y`, `if ok then puts "yes" else puts "no"`;
  `x [0]` and `x -1` stay an index and a subtraction when `x` has a value.
- **Patterns on ranges and texts** in `match`, function definitions and
  definitions: `1..9`, `-5..-1`, `0.0..0.5` (both ends included) and
  `"Mr " + name`.
- **Whole numbers without limit**: `Int` grows beyond 64 bits instead of
  overflowing (up to 100 000 digits), with the 64-bit fast path kept; `pow`,
  `gcd`, `text`, `parse_int`, JSON and comparisons with `Float` are exact.

### Library

- **Dates and times**: `now()`, `today()`, dates as records, ISO 8601
  parsing and printing, differences and additions in days and seconds, the
  day of the week, UTC and the local offset; no dependency.
- **Dictionaries and sets**: persistent dictionaries whose keys are any
  comparable value (`dict`, `get`, `put`, `has`, `keys`...), and sets
  (`set`, `union`, `intersection`, `difference`), printed and compared like
  the other values.
- **Text tools**: a small, well-explained subset of regular expressions,
  `format_number` (thousands separators, padding), `lines`, `words`,
  `trim_start`, `trim_end`, `equals_ignore_case`.
- **Files and the system**: `list_folder`, `create_folder`, `file_info`,
  `delete_file` (never a folder), `input_lines`, documented `exit` codes,
  `options()` (the command-line arguments as a record), `join_path` and
  `split_path`.
- **Property tests**: `check_all(generator) { |x| ... }` with generators of
  values and shrinking of the failing case, shown with its seed.
- 174 built-in functions in all (from 90 in 0.1), each documented with an
  example that the tests run.

### Checker

- `rythme check` infers the types of values when they are certain and
  reports the operations that would always fail (W006 to W009), with zero
  false positives.
- It infers what the parameters of each function must be and reports the
  calls that always fail (`area("big")` when `area` multiplies).
- W004 for empty ranges and for ranges already handled by the cases before,
  W010 for ranges that overlap.
- 26 error codes (E001 to E026) and 10 warning codes (W001 to W010), each
  explained by `rythme explain`.

### Tools

- `rythme fmt`: the official layout, which never changes the meaning
  (`--check` for CI, folders).
- `rythme lsp`: a language server with problems as you type, documentation
  on hover, completion (after `use ` and `geo.` too), signature help, go to
  definition, rename, formatting, a quick fix adding a missing `use`,
  inferred types as inlay hints, semantic highlighting, code lenses to run a
  test or a file, workspace symbols, folding and selection ranges.
- `rythme test`: folders, `--filter`, `--watch`, a summary with times, and
  property tests.
- `rythme doc`: the documentation of a file or a folder from its `##`
  comments, types and signatures, in Markdown or HTML.
- `rythme steps file.ry ["expression"]` (`:steps` in the REPL, the Steps
  button of the playground): how an expression is reduced, step by step.
- `rythme exercise`: 30 graded exercises for a first course (`list`,
  `start`, `check`), with hints and tests.
- Projects and packages: `rythme new`, the `rythme.toml` manifest,
  dependencies from git or a folder with a `rythme.lock` file
  (`rythme install`), `use "package/file.ry"`, and `rythme run` and
  `rythme test` at the root of a project.
- Installers: `install.sh` (`curl | sh`) and `install.ps1` (PowerShell),
  which check the checksums of the release; a Homebrew formula and winget
  manifests filled in by each release; crates.io metadata.

### Editors

- VS Code: the extension starts the language server, and is published on
  the Marketplace by a workflow when the `VSCE_PAT` secret exists; its
  settings and texts exist in every language of the messages.
- A Tree-sitter grammar (`editors/tree-sitter-rythme`) with its tests, for
  Neovim, Helix and Zed highlighting, indentation and outline.
- The Zed extension: the grammar and the language server.

### Website

- The website is written in Rust with Paquets, mobile first: home page,
  tour, examples, the guide for teachers and the playground, which runs the
  interpreter compiled to WebAssembly.
- Published on GitHub Pages as a static export, and deployable as a server
  with Docker.
- An installable app (PWA) that works offline.
- Color themes, and no page scrolls sideways.
- In six languages (`/en/`, `/fr/`, `/es/`, `/de/`, `/pt/`, `/zh/`), with
  the pieces of code of each page written in that language and run by the
  tests, `Accept-Language`, `hreflang` and a compact language menu.
- The home page shows the version, 1.0.

### Languages of the messages

- Messages in any number of languages: `t!(en, fr)` stays in the code, and
  each other language is a catalog `src/i18n/<code>.rs` that a test checks
  complete.
- **Spanish**, **German**, **Portuguese** (Brazilian) and **simplified
  Chinese**, beside English and French: every message, help topic,
  `rythme learn`, the 30 exercises, the files of `rythme new`, the VS Code
  extension and a README in each language. `--lang es|de|pt|zh`,
  `RYTHME_LANG`, or the language of the system.
- The `^` under a mistake are placed by display width, so Chinese lines
  stay aligned.

### Speed

- Local names become numbered slots before running and most calls allocate
  nothing: the programs of `bench/` run 1.2 to 4.3 times faster than 0.1.
- Building a text with `+` and adding to a list (`push`, `xs + [x]`,
  `[..xs, x]`) take constant amortized time: 100 000 additions take 0.1 s
  instead of 23 s (texts) and 150 s (lists).
- Local functions that call each other make no closure per call (twice as
  fast).

### Documentation

- A reference manual in English and French ([`docs/reference.md`](docs/reference.md),
  [`docs/reference.fr.md`](docs/reference.fr.md)) whose every sample is run
  by the tests and shows its real output.
- This changelog, and the stability promise of 1.x in every README.

### Fixed

- The bugs found by fuzzing (thousands of random programs, none may crash,
  hang or point outside of the code) and by reviews, each with a regression
  test.
- Constructors of two types with the same name in two files are no longer
  mixed at run time: patterns, `==`, order and dict keys tell them apart.
- `check_all` stops at once with E014 when a property recurses too deep,
  instead of running for ever while simplifying.
- The checker no longer refuses dicts given to `d["k"]`, nor a REPL function
  defined again.
- `rythme steps --width` counts terminal columns (Chinese text), and the
  help for names defined further down a block and for `xs.select(m.f?)` is
  right.

## [0.1.0] - 2026-10-17

The first version (pull requests #1 and #2).

### Added

- The Rythme language: an interpreter in Rust, purely functional, with
  `Option` and `Result` instead of `null` and exceptions, algebraic types,
  pattern matching and tail calls that do not grow the stack.
- Rust-style messages with error codes, `rythme explain`, `rythme help`,
  `rythme learn` and help for those coming from other languages, in English
  and French.
- `rythme check`, the interactive mode, tests next to the code
  (`rythme test`), examples and guides for teachers.
- A VS Code extension (colors and snippets), continuous integration,
  release builds for Linux, macOS and Windows, and the web playground.

### Fixed

- Crashes, wrong results, false positives of the checker and problems of
  the interactive mode found by an independent review.

[Unreleased]: https://github.com/maxlestage/Rythme/compare/v5.2.0...HEAD
[5.2.0]: https://github.com/maxlestage/Rythme/releases/tag/v5.2.0
[5.1.0]: https://github.com/maxlestage/Rythme/releases/tag/v5.1.0
[5.0.0]: https://github.com/maxlestage/Rythme/releases/tag/v5.0.0
[4.1.0]: https://github.com/maxlestage/Rythme/releases/tag/v4.1.0
[4.0.2]: https://github.com/maxlestage/Rythme/releases/tag/v4.0.2
[4.0.1]: https://github.com/maxlestage/Rythme/releases/tag/v4.0.1
[4.0.0]: https://github.com/maxlestage/Rythme/releases/tag/v4.0.0
[3.0.1]: https://github.com/maxlestage/Rythme/releases/tag/v3.0.1
[3.0.0]: https://github.com/maxlestage/Rythme/releases/tag/v3.0.0
[2.2.0]: https://github.com/maxlestage/Rythme/releases/tag/v2.2.0
[2.1.0]: https://github.com/maxlestage/Rythme/releases/tag/v2.1.0
[2.0.0]: https://github.com/maxlestage/Rythme/releases/tag/v2.0.0
[1.2.0]: https://github.com/maxlestage/Rythme/releases/tag/v1.2.0
[1.1.0]: https://github.com/maxlestage/Rythme/releases/tag/v1.1.0
[1.0.0]: https://github.com/maxlestage/Rythme/releases/tag/v1.0.0
[0.1.0]: https://github.com/maxlestage/Rythme/tree/af427701d94e22addeddef618bde7380c331a20f
