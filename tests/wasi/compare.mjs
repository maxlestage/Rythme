// Every program of tests/compat/programs and examples/, run by `rythme` and by rythme.wasm: what
// comes out must be the same. The differences that are wanted, and why, are in different.txt.
//
//   node tests/wasi/compare.mjs target/release/rythme target/wasm32-wasip1/release/rythme.wasm [PART]
//
// PART keeps the programs whose name contains it, and shows their differences.
import { execFile } from "node:child_process";
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { availableParallelism, tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..", "..");
const [rythme, wasm, part = ""] = [resolve(process.argv[2]), resolve(process.argv[3]), process.argv[4]];

const files = ["tests/compat/programs", "examples"]
  .flatMap((d) => readdirSync(join(root, d), { recursive: true }).map((f) => `${d}/${f}`))
  .filter((f) => f.endsWith(".ry") && f.includes(part))
  .sort();

const wanted = new Map();
for (const line of readFileSync(join(here, "different.txt"), "utf8").split("\n")) {
  if (line && !line.startsWith("#")) wanted.set(line.split("  ")[0], line.split("  ").slice(1).join("  ").trim());
}

function run(program, args, cwd) {
  const env = { ...process.env, RYTHME_LANG: "en", NO_COLOR: "1", TZ: "UTC", NODE_NO_WARNINGS: "1" };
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

let same = 0;
const wrong = [];
const next = files.values();
await Promise.all(
  Array.from({ length: availableParallelism() }, async () => {
    for (const file of next) {
      const expected = await result(file, rythme, []);
      const got = await result(file, process.execPath, [join(here, "rythme.mjs"), wasm]);
      if (got === expected) {
        same += 1;
        if (wanted.has(file)) wrong.push(`${file}: the same now: remove its line of different.txt`);
      } else if (!wanted.has(file)) wrong.push(file);
      if (part && got !== expected) console.log(`${file}\n=== rythme\n${expected}\n=== rythme.wasm\n${got}\n`);
    }
  }),
);
console.log(`${files.length} programs: ${same} the same, ${files.length - same} different, ${wrong.length} to look at`);
for (const w of wrong.sort()) console.log(`  ${w}`);
process.exitCode = wrong.length ? 1 : 0;
