// Every program of tests/compat/programs, tests/spec and examples/, run by `rythme` and by rythme.wasm: what
// comes out must be the same. The differences that are wanted, and why, are in different.txt.
//
//   node tests/wasi/compare.mjs target/release/rythme target/wasm32-wasip1/release/rythme.wasm [PART]
//
// PART keeps the programs whose name contains it, and shows their differences.
import { execFile, execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { availableParallelism, tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..", "..");
const [rythme, wasm, part = ""] = [resolve(process.argv[2]), resolve(process.argv[3]), process.argv[4]];

// (Node 22 sometimes crashes in these faster calls, once a module has a lot of memory.)
const node = ["--no-turbo-fast-api-calls", join(here, "rythme.mjs")];

const files = ["tests/compat/programs", "tests/spec", "examples"]
  .flatMap((d) => readdirSync(join(root, d), { recursive: true }).map((f) => `${d}/${f}`))
  .filter((f) => f.endsWith(".ry") && f.includes(part))
  .sort();

const wanted = new Map();
for (const line of readFileSync(join(here, "different.txt"), "utf8").split("\n")) {
  if (line && !line.startsWith("#")) wanted.set(line.split("  ")[0], line.split("  ").slice(1).join("  ").trim());
}

function run(program, args, cwd, more = {}) {
  const env = { ...process.env, RYTHME_LANG: "en", NO_COLOR: "1", TZ: "UTC", NODE_NO_WARNINGS: "1", ...more };
  return new Promise((done) => {
    const child = execFile(program, args, { cwd, env, timeout: 60_000, maxBuffer: 1 << 28 }, (error, out, err) => {
      const code = error ? (error.killed ? "too long" : (error.code ?? error.signal)) : 0;
      done(`${out}\n--- errors\n${err}\n--- code ${code}`);
    });
    child.stdin.on("error", () => {});
    child.stdin.end("one\ntwo\n");
  });
}

/** `file` run in a copy of its folder. */
async function result(file, program, before) {
  const dir = mkdtempSync(join(tmpdir(), "rythme-wasi-"));
  try {
    cpSync(join(root, dirname(file)), dir, { recursive: true });
    return await run(program, [...before, "run", file.split("/").pop()], dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

/** `rythme build --for wasm`, with a release of our own: the program is in the file it makes. */
async function built() {
  const dir = mkdtempSync(join(tmpdir(), "rythme-wasi-"));
  const version = execFileSync(rythme, ["--version"], { encoding: "utf8" }).trim().split(" ")[1];
  const release = join(dir, "release", `v${version}`);
  mkdirSync(release, { recursive: true });
  mkdirSync(join(dir, "lib"));
  execFileSync("tar", ["-czf", join(release, "rythme-wasm.tar.gz"), "-C", dirname(wasm), basename(wasm)]);
  const sum = createHash("sha256").update(readFileSync(join(release, "rythme-wasm.tar.gz"))).digest("hex");
  writeFileSync(join(release, "SHA256SUMS"), `${sum}  rythme-wasm.tar.gz\n`);
  writeFileSync(join(dir, "lib", "double.ry"), "fn of(x) = x * 2\n");
  // (Much more text than one page of memory, and a list that needs more memory.)
  const words = Array.from({ length: 20_000 }, (_, i) => `"word ${i}"`).join("\n  ");
  const program = `use "lib/double" as double\nnames = [\n  ${words}\n]\nprint(double.of(21), args(), names.len, names[19999])\n`;
  writeFileSync(join(dir, "app.ry"), `${program}print(sum(map((1..300000) fn(n) = len("{n}"))))\n`);
  const server = createServer((ask, answer) => answer.end(readFileSync(join(dir, "release", ask.url)))).listen(0, "127.0.0.1");
  await new Promise((ready) => server.once("listening", ready));
  const url = `http://127.0.0.1:${server.address().port}`;
  const made = await run(rythme, ["build", "app.ry", "--for", "wasm"], dir, { RYTHME_DOWNLOAD_URL: url, NO_PROXY: "127.0.0.1", no_proxy: "127.0.0.1" });
  server.close();
  const args = ["version", "--help"];
  const expected = await run(rythme, ["app.ry", ...args], dir);
  const got = made.endsWith("--- code 0") ? await run(process.execPath, [...node, "app.wasm", ...args], dir) : made;
  rmSync(dir, { recursive: true, force: true });
  return got === expected ? [] : [`rythme build --for wasm:\n${got}\n  instead of:\n${expected}`];
}

function firstDifference(got, expected) {
  const [a, b] = [got.split("\n"), expected.split("\n")];
  const i = a.findIndex((line, i) => line !== b[i]);
  return `\n    ${a[i]}\n    instead of\n    ${b[i]}`;
}

let same = 0;
const wrong = part ? [] : await built();
const next = files.values();
await Promise.all(
  Array.from({ length: availableParallelism() }, async () => {
    for (const file of next) {
      const expected = await result(file, rythme, []);
      const got = await result(file, process.execPath, [...node, wasm]);
      if (got === expected) {
        same += 1;
        if (wanted.has(file)) wrong.push(`${file}: the same now: remove its line of different.txt`);
      } else if (!wanted.has(file)) wrong.push(`${file}: ${firstDifference(got, expected)}`);
      if (part && got !== expected) console.log(`${file}\n=== rythme\n${expected}\n=== rythme.wasm\n${got}\n`);
    }
  }),
);
console.log(`${files.length} programs: ${same} the same, ${files.length - same} different, ${wrong.length} to look at`);
for (const w of wrong.sort()) console.log(`  ${w}`);
process.exitCode = wrong.length ? 1 : 0;
