// Every program of tests/compat/programs, tests/spec and examples/, run by `rythme` and by the module of the
// playground, as a browser runs it: what comes out must be the same. The differences that are
// wanted, and why, are in different.txt.
//
//   playground/build.sh
//   node tests/browser/compare.mjs target/release/rythme playground/web/rythme.wasm [PART]
//
// PART keeps the programs whose name contains it, and shows their differences.
import { execFile } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { availableParallelism, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { isMainThread, parentPort, Worker, workerData } from "node:worker_threads";

/** What the page does (playground/web/index.html), in a worker too. */
function inWorker() {
  const { module, code } = workerData;
  const env = { rythme_now: () => Date.now(), rythme_offset: (ms) => -new Date(ms).getTimezoneOffset() };
  const { exports } = new WebAssembly.Instance(module, { env });
  const bytes = new TextEncoder().encode(code);
  const at = exports.rythme_alloc(bytes.length);
  new Uint8Array(exports.memory.buffer, at, bytes.length).set(bytes);
  const result = exports.rythme_run(at, bytes.length, 0, 0);
  parentPort.postMessage(new TextDecoder().decode(new Uint8Array(exports.memory.buffer, result, exports.rythme_result_len())));
}

/** Two texts: what is printed, and the messages (between U+0001 and U+0002 in the module). */
function inBrowser(module, code) {
  return new Promise((done) => {
    const worker = new Worker(fileURLToPath(import.meta.url), { workerData: { module, code } });
    const late = setTimeout(() => end("too long"), 20_000);
    const end = (text) => {
      clearTimeout(late);
      worker.terminate();
      const errors = [];
      const out = text.replace(/\u0001([^\u0002]*)\u0002/g, (_, error) => (errors.push(error), ""));
      done(shown(out, errors.join("")));
    };
    worker.on("message", end);
    worker.on("error", (error) => end(`the module stops: ${error}`));
  });
}

/** In a folder where it is alone: a page has no files. */
function onLinux(rythme, code) {
  const dir = mkdtempSync(join(tmpdir(), "rythme-browser-"));
  writeFileSync(join(dir, "main.ry"), code);
  const env = { ...process.env, RYTHME_LANG: "en", NO_COLOR: "1", TZ: "UTC" };
  return new Promise((done) => {
    const child = execFile(rythme, ["run", "main.ry"], { cwd: dir, env, timeout: 60_000, maxBuffer: 1 << 28 }, (error, out, err) => {
      rmSync(dir, { recursive: true, force: true });
      done(shown(out, error?.killed ? "too long" : err));
    });
    child.stdin.on("error", () => {});
    child.stdin.end();
  });
}

const shown = (out, errors) => `${out}\n--- messages\n${errors.trim()}`;

function firstDifference(got, expected) {
  const [a, b] = [got.split("\n"), expected.split("\n")];
  const i = a.findIndex((line, i) => line !== b[i]);
  return `\n    ${a[i]}\n    instead of\n    ${b[i]}`;
}

async function compare() {
  const here = dirname(fileURLToPath(import.meta.url));
  const root = resolve(here, "..", "..");
  const [rythme, wasm, part = ""] = [resolve(process.argv[2]), resolve(process.argv[3]), process.argv[4]];
  const module = await WebAssembly.compile(readFileSync(wasm));
  const files = ["tests/compat/programs", "tests/spec", "examples"]
    .flatMap((d) => readdirSync(join(root, d), { recursive: true }).map((f) => `${d}/${f}`))
    .filter((f) => f.endsWith(".ry") && f.includes(part))
    .sort();
  const wanted = new Set();
  for (const line of readFileSync(join(here, "different.txt"), "utf8").split("\n")) {
    if (line && !line.startsWith("#")) wanted.add(line.split("  ")[0]);
  }
  let same = 0;
  const wrong = [];
  const next = files.values();
  await Promise.all(
    Array.from({ length: availableParallelism() }, async () => {
      for (const file of next) {
        // (The page shows the value of the last line: this one has none.)
        const code = `${readFileSync(join(root, file), "utf8")}\nprint("the end")\n`;
        const [expected, got] = await Promise.all([onLinux(rythme, code), inBrowser(module, code)]);
        if (got === expected) {
          same += 1;
          if (wanted.has(file)) wrong.push(`${file}: the same now: remove its line of different.txt`);
        } else if (!wanted.has(file)) wrong.push(`${file}: ${firstDifference(got, expected)}`);
        if (part && got !== expected) console.log(`${file}\n=== rythme\n${expected}\n=== the module\n${got}\n`);
      }
    }),
  );
  console.log(`${files.length} programs: ${same} the same, ${files.length - same} different, ${wrong.length} to look at`);
  for (const w of wrong.sort()) console.log(`  ${w}`);
  process.exitCode = wrong.length ? 1 : 0;
}

if (isMainThread) await compare();
else inWorker();
