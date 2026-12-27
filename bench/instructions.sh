#!/usr/bin/env sh
# Counts the instructions that two `rythme` execute for the programs of bench/,
# with valgrind: unlike a time, the number is the same on a busy machine.
#
#   bench/instructions.sh OLD NEW [MOST]
#
# Fails when NEW needs MOST % more than OLD for a program (5 by default). The
# CI gives the published program as OLD.
set -eu
if [ $# -lt 2 ] || ! command -v valgrind > /dev/null; then
  echo "usage: bench/instructions.sh OLD NEW [MOST], with valgrind installed" >&2
  exit 2
fi
folder=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
programs="append bst closures count fib match pipeline records sort text"
for name in $programs; do
  echo "$1 $folder/$name.ry $out/$name.old"
  echo "$2 $folder/$name.ry $out/$name.new"
done | xargs -P "$(getconf _NPROCESSORS_ONLN)" -L 1 sh -c '
  valgrind --tool=callgrind --callgrind-out-file=/dev/null "$0" "$1" 2>&1 > /dev/null |
    sed -n "s/.*Collected : *//p" > "$2"'
status=0
for name in $programs; do
  echo "$name $(cat "$out/$name.old") $(cat "$out/$name.new") ${3:-5}"
done | awk '
  NF != 4 || $2 == 0 { print $1 ": no count"; bad = 1; next }
  { more = ($3 / $2 - 1) * 100
    slower = (more > $4)
    printf "%-10s %6d M %6d M %+6.2f %%%s\n", $1, $2 / 1e6, $3 / 1e6, more, (slower ? "  slower" : "")
    if (slower) bad = 1 }
  END { exit bad }' || status=1
exit $status
