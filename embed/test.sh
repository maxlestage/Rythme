#!/bin/sh
# embed/test.sh: the library, from Rust, C, Java and Swift (each one when its tools are here).
set -e
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-target}
case $target in /*) ;; *) target=$PWD/$target ;; esac
cargo test --release
cargo build --release
lib=$target/release
out=$(mktemp -d)
trap 'rm -r "$out"' EXIT
export LD_LIBRARY_PATH="$lib" DYLD_LIBRARY_PATH="$lib"
${CC:-cc} -Wall -Wextra -Werror -Iinclude tests/c/check.c -o "$out/check" -L"$lib" -lrythme_embed
"$out/check"
if command -v javac >/dev/null; then
    javac -Xlint:all,-options,-try -Werror --release 8 -d "$out" android/src/dev/rythme/*.java tests/java/Check.java
    java -Xcheck:jni -Djava.library.path="$lib" -cp "$out" Check
fi
if [ "$(uname)" = Linux ] && command -v swift >/dev/null; then
    swift test --package-path swift --scratch-path "$out/swift" -Xlinker -L"$lib"
fi
