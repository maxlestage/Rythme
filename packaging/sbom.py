#!/usr/bin/env python3
"""What the published programs contain (SBOM), in the CycloneDX format.

    python3 packaging/sbom.py > rythme-sbom.json

Reads what Cargo resolved for the published systems: every library in `rythme`
and in `rythme-native`, its version, its licence, its checksum and what it
uses. Also the few that write code while they are built (`proc-macro`). Not the
ones that only test them.
"""
import json
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGETS = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
    "wasm32-wasip1",
]
PROGRAMS = {"rythme": ROOT, "rythme-native": ROOT / "crates" / "rythme-native"}


def resolved(folder):
    args = ["cargo", "metadata", "--locked", "--format-version", "1"]
    for target in TARGETS:
        args += ["--filter-platform", target]
    return json.loads(subprocess.run(args, cwd=folder, check=True, capture_output=True, text=True).stdout)


def name(package):
    return f"pkg:cargo/{package['name']}@{package['version']}"


def main():
    components, links = {}, {}
    for program, folder in PROGRAMS.items():
        meta = resolved(folder)
        packages = {p["id"]: p for p in meta["packages"]}
        nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
        lock = tomllib.loads((folder / "Cargo.lock").read_text())
        sums = {(p["name"], p["version"]): p.get("checksum") for p in lock["package"]}
        todo = [p["id"] for p in meta["packages"] if p["name"] == program]
        seen = set(todo)
        while todo:
            id = todo.pop()
            package = packages[id]
            # `kind` is null for what goes into the program, "build" or "dev" for the rest.
            uses = [d["pkg"] for d in nodes[id]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
            links.setdefault(name(package), set()).update(name(packages[u]) for u in uses)
            component = {
                "type": "application" if package["name"] in PROGRAMS else "library",
                "bom-ref": name(package),
                "name": package["name"],
                "version": package["version"],
                "purl": name(package),
            }
            if package.get("license"):
                component["licenses"] = [{"expression": package["license"].replace("/", " OR ")}]
            if checksum := sums.get((package["name"], package["version"])):
                component["hashes"] = [{"alg": "SHA-256", "content": checksum}]
            components[name(package)] = component
            todo += [u for u in uses if u not in seen]
            seen.update(uses)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    print(
        json.dumps(
            {
                "bomFormat": "CycloneDX",
                "specVersion": "1.5",
                "version": 1,
                "metadata": {"component": {"type": "application", "name": "rythme", "version": version}},
                "components": [components[k] for k in sorted(components)],
                "dependencies": [{"ref": k, "dependsOn": sorted(links[k])} for k in sorted(links)],
            },
            indent=1,
        )
    )


if __name__ == "__main__":
    main()
