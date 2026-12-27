//! Measures the machine code against `rythme`: the best time of several runs,
//! the start of the program included.
//!
//! ```text
//! RYTHME_VM=path/to/rythme cargo run --release --example speed
//! ```

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const RUNS: usize = 7;

const PROGRAMS: [(&str, &str); 9] = [
    ("fib(32), as in bench/fib.ry", "fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)\nprint(fib(32))\n"),
    ("fib(38)", "fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)\nprint(fib(38))\n"),
    (
        "while, whole numbers",
        "fn run(n)
  total = 0
  i = 0
  while i < n do
    if i % 3 == 0 then total += i * 2 else total -= 1 end
    i += 1
  end
  total
end
print(run(30_000_000))
",
    ),
    ("for, a name of the file", "total = 0\nfor i in 1..20_000_000 do total += i end\nprint(total)\n"),
    (
        "tail calls, Float",
        "fn step(x, y, cx, cy, n) =
  if n == 0 or x * x + y * y > 4.0 then n else step(x * x - y * y + cx, 2.0 * x * y + cy, cx, cy, n - 1)
total = 0
for a in 1..500 do
  for b in 1..500 do total += step(0.0, 0.0, a / 250 - 1.5, b / 250 - 1.0, 200) end
end
print(total)
",
    ),
    (
        "sieve of 5,000,000",
        "fn sieve(n)
  marks = map(0..n fn(i) = i > 1)
  i = 2
  while i * i <= n do
    if marks[i] then
      j = i * i
      while j <= n do
        marks[j] = false
        j += i
      end
    end
    i += 1
  end
  count(marks fn(m) = m)
end
print(sieve(5_000_000))
",
    ),
    (
        "merge sort of 500,000",
        "fn merge(a b)
  out = []
  i = 0
  j = 0
  while i < len(a) and j < len(b) do
    if a[i] <= b[j] then
      out += [a[i]]
      i += 1
    else
      out += [b[j]]
      j += 1
    end
  end
  [..out ..drop(a i) ..drop(b j)]
end
fn merge_sort(xs)
  n = len(xs)
  if n < 2 then return xs
  half = n // 2
  merge(merge_sort(take(xs half)) merge_sort(drop(xs half)))
end
numbers = []
x = 42
for i in 1..500_000 do
  x = (x * 1103515245 + 12345) % 2147483648
  numbers += [x]
end
sorted = merge_sort(numbers)
print(sorted[0] sorted[249_999] sorted[-1])
",
    ),
    (
        "sum of a million numbers, 40 times",
        "xs = map(1..1_000_000 fn(i) = i * 3 % 1000)
fn total(xs)
  t = 0
  for x in xs do t += x
  t
end
whole = 0
for turn in 1..20 do whole += total(xs) + sum(xs)
print(whole)
",
    ),
    (
        "texts (the runtime works)",
        "size = 0\nfor i in 1..1_000_000 do\n  if \"{i} {i + 1}\" == \"5 6\" then size += 1 end\nend\nprint(size)\n",
    ),
];

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let vm = std::env::var_os("RYTHME_VM").map_or(root.join("target/release/rythme"), PathBuf::from);
    let vm = vm.canonicalize().expect("no `rythme` to compare with: give its path in RYTHME_VM");
    let dir = std::env::temp_dir().join(format!("rythme-native-speed-{}", std::process::id()));
    std::fs::create_dir(&dir).expect("a new folder");
    println!("best of {RUNS} runs      rythme   machine code   times faster");
    for (name, text) in PROGRAMS {
        let (file, program) = (dir.join("a.ry"), dir.join("a"));
        std::fs::write(&file, text).expect("a file");
        let native = std::env::current_exe().expect("this program");
        // (target/release/examples/speed is beside target/release/rythme-native.)
        let native = std::env::var_os("RYTHME_NATIVE").map_or_else(|| native.with_file_name("../rythme-native"), PathBuf::from);
        let made = Command::new(&native).arg("build").arg(&file).arg("-o").arg(&program).status();
        assert!(made.is_ok_and(|s| s.success()), "run `cargo build --release` first: {}", native.display());
        let (a, one) = best(Command::new(&vm).arg(&file));
        let (b, two) = best(&mut Command::new(&program));
        assert_eq!(one, two, "{name}: not the same output");
        println!("{name:28} {a:>8.1?} {b:>12.1?} {:>10.1}", a.as_secs_f64() / b.as_secs_f64());
    }
    std::fs::remove_dir_all(&dir).expect("our own folder");
}

fn best(c: &mut Command) -> (Duration, Vec<u8>) {
    let mut best = (Duration::MAX, Vec::new());
    for _ in 0..RUNS {
        let start = Instant::now();
        let out = c.stderr(Stdio::null()).output().expect("the program runs");
        let time = start.elapsed();
        if time < best.0 {
            best = (time, out.stdout);
        }
    }
    best
}
