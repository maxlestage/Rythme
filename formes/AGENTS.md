# AGENTS.md

This is **formes**, a project in [Rythme](https://github.com/maxlestage/Rythme),
a small, purely functional language. AI assistants do not know Rythme well:
before writing code, read the whole language in one text with

```sh
rythme help llms
```

(also at https://github.com/maxlestage/Rythme/blob/master/docs/llms-full.txt).
Rythme is not Python, JavaScript or Ruby: no `while` (`for x in xs do ... end`
goes through a list for its effects; to compute, use `map`, `filter`, `fold`
or recursion), values never change (no `+=`, no `x = ...`
twice), no `return` (the last expression is the result), no null (`Some`,
`None`), no exceptions (`Ok`, `Err`, `?`), and `if` always has an `else`.
Never guess a function name: `rythme help NAME` or `rythme help builtins`.

## The loop

After each change, until there is nothing left:

```sh
rythme check --format json        # every error and warning, as JSON, without running
rythme fix                        # apply the safe fixes it found (--dry-run to see them first)
rythme test --format json         # run the tests of tests/
rythme run --format json          # run src/main.ry; its output and errors as JSON
```

Each diagnostic has a stable `code` (`rythme explain E003` explains it), a
`range`, a `help` that names the fix in code, and often `fixes` with exact
text edits. Read the help before changing the code. `rythme fmt` gives the
code its official layout.

## The project

- `rythme.toml`: the name, the version, the entry point and the dependencies
  (`rythme install` downloads them).
- `src/main.ry`: the program; the other files of `src/` are modules: for
  `src/shapes.ry`, write `use shapes`, then `shapes.area(2)`. Names starting
  with `_` stay private to their file.
- `tests/`: tests, written `test "name" = assert_eq(actual expected)`; add
  one for each new function.

`rythme mcp` gives these commands to AI assistants through the Model Context
Protocol.
