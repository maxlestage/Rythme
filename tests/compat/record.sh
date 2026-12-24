#!/usr/bin/env sh
# Writes tests/compat/recorded/ again, from the program given: the reference of
# every later comparison (docs/COMPATIBILITY.md). On Windows, from Git Bash.
#
#   tests/compat/record.sh path/to/rythme
set -eu
if [ $# -ne 1 ] || [ ! -f "$1" ]; then
  echo "usage: tests/compat/record.sh path/to/rythme (the published program of the reference)" >&2
  exit 2
fi
program=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
cd "$(dirname "$0")/../.."
"$program" version
RYTHME_COMPAT_PROGRAM="$program" cargo test --release --test compat -- --ignored --exact --nocapture record
