#!/usr/bin/env bash
# Builds `rythme` and `rythme-native`, the way the published programs are
# built: the same code and the same version of Rust give the same files, byte
# for byte, whatever the folder and the computer.
#
#   packaging/build.sh            for this computer
#   packaging/build.sh TARGET     for another one, like aarch64-unknown-linux-gnu
#
# rythme-build.txt, beside each published version, gives its commit, its Rust
# and its system. The programs are then in target/TARGET/release and in
# crates/rythme-native/target/TARGET/release.
set -euo pipefail
cd "$(dirname "$0")/.."
target="${1:-$(rustc -vV | sed -n 's/^host: //p')}"

# As this system writes it: rustc sees C:\Users\..., not /c/Users/...
path() { if command -v cygpath > /dev/null; then cygpath -w "$1"; else printf '%s' "$1"; fi; }

# The only things of the computer that these programs would keep: where this
# folder and their libraries are, in the messages of an internal error.
home="$(path "${CARGO_HOME:-$HOME/.cargo}")"
here="$(path "$PWD")"
separator=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$home=/cargo$separator--remap-path-prefix=$here=/rythme"
export CARGO_INCREMENTAL=0
unset RUSTFLAGS

cargo build --locked --release --target "$target"
(cd crates/rythme-native && cargo build --locked --release --target "$target")
