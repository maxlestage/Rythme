#!/usr/bin/env python3
"""Adds to programs/ what a version of Rythme documents: its examples, its
exercises solved, the samples of its manual and the example of each built-in
function. Run it once for each 4.x version, before that version is recorded.

    tests/compat/extract.py path/to/rythme

It reads this repository and the given program, writes only new files, and
never changes a program that is already there: the programs of 4.0.2 stay as
4.0.2 had them, which is what the comparison is for.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
PROGRAMS = HERE / "programs"
added = 0


def write(name, text):
    global added
    path = PROGRAMS / name
    if path.exists():
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")
    added += 1


def copy_tree(source, target):
    for path in sorted(source.rglob("*.ry")):
        write(f"{target}/{path.relative_to(source).as_posix()}", path.read_text(encoding="utf-8"))


def manual():
    """Each ```rythme block, named by its section: 3-10-match-1.ry."""
    counts = {}
    section, block = "0", None
    for line in (ROOT / "docs/reference.md").read_text(encoding="utf-8").splitlines():
        if block is None:
            title = re.match(r"#+ (\d+(?:\.\d+)?)", line)
            if title:
                section = "-".join(part.zfill(2) for part in title[1].split("."))
            elif line == "```rythme":
                block = []
        elif line == "```":
            code = "\n".join(block) + "\n"
            block = None
            # Files that go together (`# geometry.ry`) are a scenario, not a program alone.
            if re.match(r"# \S+\.ry\n", code):
                continue
            counts[section] = counts.get(section, 0) + 1
            write(f"manual/{section}-{counts[section]}.ry", code)
        else:
            block.append(line)


def builtins(program):
    """`code   # value` is `print([code])`: inside a list, a text keeps its quotes."""
    out = subprocess.run([program, "help", "--format", "json"], capture_output=True, check=True).stdout
    for f in json.loads(out)["builtins"]:
        lines = []
        for line in f["example"].splitlines():
            code, sep, value = line.partition("  # ")
            code = code.strip() if sep else line
            if not sep:
                lines.append(line)
            elif value.strip().startswith("Err("):
                # The words of an error may change in 4.x, not that it is one.
                lines.append(f"print(is_err({code}))")
            else:
                lines.append(f"print([{code}])")
        write(f"builtins/{f['name']}.ry", "\n".join(lines) + "\n")


if len(sys.argv) != 2:
    sys.exit(__doc__)
copy_tree(ROOT / "examples", "examples")
copy_tree(ROOT / "docs/exercises/.solutions/en", "exercises")
copy_tree(ROOT / "docs/exercises/.solutions/fr", "exercices")
manual()
builtins(sys.argv[1])
print(f"{added} program(s) added to {PROGRAMS}")
