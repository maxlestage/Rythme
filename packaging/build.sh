#!/usr/bin/env bash
# Builds `rythme` and `rythme-native`, the way the published programs are
# built: on Linux, the same code and the same version of Rust give the same
# files, byte for byte, whatever the folder and the computer.
#
#   packaging/build.sh            for this computer
#   packaging/build.sh TARGET     for another one, like aarch64-unknown-linux-gnu or wasm32-wasip1
#
# rythme-build.txt, beside each published version, gives its commit, its Rust
# and its system. The programs are then in target/TARGET/release and in
# crates/rythme-native/target/TARGET/release.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
target="${1:-$(rustc -vV | sed -n 's/^host: //p')}"
export CARGO_INCREMENTAL=0
unset RUSTFLAGS CARGO_TARGET_DIR

# As this system writes it: rustc sees C:\Users\..., not /c/Users/...
path() { if command -v cygpath > /dev/null; then cygpath -w "$1"; else printf '%s' "$1"; fi; }

# Always in the same folder, on a copy: Cargo puts the path of the parts of
# `rythme` in their names. (Not on Windows, where nothing compares the files.)
if ! command -v cygpath > /dev/null; then
    copy=/tmp/rythme-src
    if ! mkdir "$copy"; then
        echo "$copy is in the way: packaging/build.sh builds there, then removes it" >&2
        exit 1
    fi
    trap 'rm -rf "$copy"' EXIT
    tar -cf - --exclude=./target --exclude=./.git --exclude='./*/target' --exclude='./crates/*/target' . | tar -xf - -C "$copy"
    cd "$copy"
fi

# The only things of the computer that these programs would keep: where this
# folder and their libraries are, in the messages of an internal error.
libraries="$(path "${CARGO_HOME:-$HOME/.cargo}")"
separator=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$libraries=/cargo$separator--remap-path-prefix=$(path "$PWD")=/rythme"

# The machine code does not exist for these systems yet.
parts=(. crates/rythme-native)
case "$target" in *wasm32* | aarch64-pc-windows-*) parts=(.) ;; esac

for part in "${parts[@]}"; do
    (cd "$part" && cargo build --locked --release --target "$target")
    if [ "$PWD" != "$root" ]; then
        mkdir -p "$root/$part/target/$target/release"
        find "$part/target/$target/release" -maxdepth 1 -type f -name 'rythme*' ! -name '*.d' ! -name '*.rlib' \
            -exec cp {} "$root/$part/target/$target/release/" \;
    fi
done
