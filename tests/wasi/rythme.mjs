// Runs rythme.wasm with the WASI of Node:
// node --no-turbo-fast-api-calls tests/wasi/rythme.mjs rythme.wasm FILE ARGS...
import { readFileSync } from "node:fs";
import { WASI } from "node:wasi";

const [wasm, ...args] = process.argv.slice(2);
const wasi = new WASI({ version: "preview1", args: ["rythme", ...args], env: process.env, preopens: { ".": "." } });
const module = await WebAssembly.compile(readFileSync(wasm));
process.exitCode = wasi.start(await WebAssembly.instantiate(module, wasi.getImportObject()));
