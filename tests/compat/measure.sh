#!/usr/bin/env bash
# The measures of bench/reference-4.0.2.md that bench/run.sh does not take:
# start-up, check and compilation of big programs, JSON, tasks, memory, and
# with valgrind the number of instructions, which hardly depends on what else
# the machine does. Linux only (/proc).
#
#   tests/compat/measure.sh path/to/rythme          everything but the instructions
#   tests/compat/measure.sh path/to/rythme count    the instructions (some minutes)
set -euo pipefail
if [[ $# -lt 1 || ! -x $1 ]]; then
  echo "usage: tests/compat/measure.sh path/to/rythme [count]" >&2
  exit 2
fi
program=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
bench=$(cd "$(dirname "$0")/../../bench" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
export NO_COLOR=1 RYTHME_LANG=en LC_ALL=C

: > empty.ry
echo 'print("Hello, World!")' > hello.ry

cat > generate.ry <<'RY'
## Writes a program of `n` functions of 14 lines.
n = int(first(args()) |> unwrap_or("10"))
group = fn(i) = "## Function number {i}.
fn f{i}(x items)
  total = 0
  for item in items do
    if item > x then total += item * {i} else total -= 1
  end
  label = match total % 3
    0 -> \"zero\"
    1 -> \"one\"
    _ -> \"other {i}\"
  end
  \{total label more: map(items fn(v) = v + total)}
end
"
print(join(map(1..n group) "\n"))
print("print(f1(2 [1 2 3]))")
RY
for n in 100 1000 5000; do "$program" run generate.ry $n > big$n.ry; done

cat > json.ry <<'RY'
## 20,000 records written in JSON, read again and compared.
people = 1..20_000 |> map(fn(i) = {id: i name: "person {i}" score: i / 7 tags: ["a" "b{i % 10}"] ok: is_even(i)})
json = to_json(people)
print(len(json) unwrap(parse_json(json)) == people)
RY

cat > tasks.ry <<'RY'
## 20,000 small tasks started, then awaited.
async fn work(n) = n * n
print(sum(await_all(map(1..20_000 work))))
RY

if [[ ${2:-} == count ]]; then
  # Millions of instructions of a command.
  count() {
    local name=$1
    shift
    valgrind --tool=cachegrind --cache-sim=no --cachegrind-out-file=/dev/null "$@" > /dev/null 2> counted || true
    awk -v name="$name" '/I *refs:/ { gsub(",", "", $NF); printf "%-22s %10.1f\n", name, $NF / 1e6 }' counted
  }
  printf '%-22s %10s\n' command 'millions'
  count 'version' "$program" version
  count 'run empty.ry' "$program" run empty.ry
  for n in 100 1000 5000; do
    count "check big$n.ry" "$program" check big$n.ry
    count "run big$n.ry" "$program" run big$n.ry
  done
  count 'run json.ry' "$program" run json.ry
  for file in "$bench"/*.ry; do count "$(basename "$file" .ry)" "$program" run "$file"; done
  exit
fi

# The best and the middle time of several runs, in milliseconds.
measure() {
  local runs=$1 name=$2 i start
  shift 2
  : > times
  for ((i = 0; i < runs; i++)); do
    start=${EPOCHREALTIME/./}
    "$@" > /dev/null
    echo $((${EPOCHREALTIME/./} - start)) >> times
  done
  sort -n times | awk -v name="$name" '{ t[NR] = $1 } END { printf "%-22s %10.2f %10.2f\n", name, t[1] / 1000, t[int((NR + 1) / 2)] / 1000 }'
}
printf '%-22s %10s %10s\n' command 'best (ms)' 'middle'
measure 200 'nothing (/bin/true)' /bin/true
measure 200 'version' "$program" version
measure 200 'run empty.ry' "$program" run empty.ry
measure 200 'run hello.ry' "$program" run hello.ry
measure 200 'check hello.ry' "$program" check hello.ry
for n in 100 1000 5000; do
  measure 20 "check big$n.ry" "$program" check big$n.ry
  measure 20 "run big$n.ry" "$program" run big$n.ry
  measure 20 "fmt --check big$n.ry" "$program" fmt --check big$n.ry
done
measure 20 'run json.ry' "$program" run json.ry
measure 20 'run tasks.ry' "$program" run tasks.ry
echo 'print(1)' > small.ry
measure 20 'build small.ry' "$program" build small.ry -o small
measure 200 './small' ./small

# The most memory that a program held: it reads it itself at its end.
printf '\n%-22s %10s\n' program 'memory (kB)'
for file in empty.ry hello.ry big1000.ry big5000.ry json.ry tasks.ry "$bench"/*.ry; do
  { cat "$file"; echo 'print(find_first(unwrap(read_file("/proc/self/status")) "VmHWM:.*") |> unwrap)'; } > memory.ry
  printf '%-22s %10s\n' "$(basename "$file" .ry)" "$("$program" run memory.ry | tail -1 | tr -dc 0-9)"
done
