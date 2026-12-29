#!/bin/sh
# embed/build.sh android|ios [FOLDER]: what an application takes (docs/EMBED.md), in FOLDER (dist/).
#
#   android   rythme-android.aar: the library for the phones (arm64) and the emulator (x86_64), and
#             the classes `dev.rythme`. Needs the NDK (ANDROID_NDK_HOME) and javac; no Android SDK.
#   ios       rythme-swift.zip: a Swift package for the iPhone, the simulator and the Mac.
#             Needs a Mac with Xcode.
set -e
cd "$(dirname "$0")"
kind=$1
mkdir -p "${2:-dist}"
dist=$(cd "${2:-dist}" && pwd)
target=${CARGO_TARGET_DIR:-$PWD/target}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)

add() { rustup target add "$@"; }

android() {
    : "${ANDROID_NDK_HOME:?the path of the Android NDK}"
    tools=$(echo "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin)
    api=24
    add aarch64-linux-android x86_64-linux-android
    for pair in aarch64:arm64-v8a x86_64:x86_64; do
        cpu=${pair%%:*} abi=${pair#*:}
        upper=$(echo "$cpu" | tr '[:lower:]' '[:upper:]')
        # (Pages of 16 KB: some phones of Android 15 have them.)
        env "CARGO_TARGET_${upper}_LINUX_ANDROID_LINKER=$tools/$cpu-linux-android$api-clang" \
            RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384" \
            cargo build --release --target "$cpu-linux-android"
        mkdir -p "$work/aar/jni/$abi"
        "$tools/llvm-strip" "$target/$cpu-linux-android/release/librythme_embed.so" -o "$work/aar/jni/$abi/librythme_embed.so"
    done
    mkdir "$work/classes"
    javac -Xlint:-options --release 8 -d "$work/classes" android/src/dev/rythme/*.java
    (cd "$work/classes" && jar cf ../aar/classes.jar dev)
    cat > "$work/aar/AndroidManifest.xml" <<EOF
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="dev.rythme" android:versionName="$version">
    <uses-sdk android:minSdkVersion="$api" />
</manifest>
EOF
    # (Its names are found by the machine code: they stay.)
    echo '-keep class dev.rythme.** { *; }' > "$work/aar/proguard.txt"
    : > "$work/aar/R.txt"
    cp ../LICENSE "$work/aar/LICENSE"
    rm -f "$dist/rythme-android.aar"
    (cd "$work/aar" && zip -q -r -X "$dist/rythme-android.aar" .)
    ls -l "$dist/rythme-android.aar"
}

ios() {
    export IPHONEOS_DEPLOYMENT_TARGET=13.0 MACOSX_DEPLOYMENT_TARGET=10.15
    add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios aarch64-apple-darwin x86_64-apple-darwin
    for t in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios aarch64-apple-darwin x86_64-apple-darwin; do
        cargo build --release --target "$t"
    done
    lib() { echo "$target/$1/release/librythme_embed.a"; }
    mkdir -p "$work/ios" "$work/sim" "$work/mac" "$work/include" "$work/Rythme"
    cp "$(lib aarch64-apple-ios)" "$work/ios/librythme_embed.a"
    lipo -create "$(lib aarch64-apple-ios-sim)" "$(lib x86_64-apple-ios)" -output "$work/sim/librythme_embed.a"
    lipo -create "$(lib aarch64-apple-darwin)" "$(lib x86_64-apple-darwin)" -output "$work/mac/librythme_embed.a"
    cp include/rythme.h "$work/include/"
    printf 'module CRythme {\n    header "rythme.h"\n    export *\n}\n' > "$work/include/module.modulemap"
    for l in ios sim mac; do strip -S "$work/$l/librythme_embed.a" 2>/dev/null; done
    cp -R swift/Package.swift swift/Sources swift/Tests ../LICENSE "$work/Rythme/"
    rm -r "$work/Rythme/Sources/CRythme"
    xcodebuild -create-xcframework \
        -library "$work/ios/librythme_embed.a" -headers "$work/include" \
        -library "$work/sim/librythme_embed.a" -headers "$work/include" \
        -library "$work/mac/librythme_embed.a" -headers "$work/include" \
        -output "$work/Rythme/RythmeCore.xcframework"
    rm -f "$dist/rythme-swift.zip"
    (cd "$work" && zip -q -r -X -y "$dist/rythme-swift.zip" Rythme)
    ls -l "$dist/rythme-swift.zip"
}

case $kind in
android | ios) "$kind" ;;
*) echo "embed/build.sh android|ios [FOLDER]" >&2 && exit 2 ;;
esac
