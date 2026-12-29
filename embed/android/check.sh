#!/bin/sh
# embed/android/check.sh FILE.aar: tests/java/Check.java on the phone or the emulator that `adb` sees.
# Needs the Android SDK (ANDROID_HOME) with its build tools, and javac.
set -e
aar=$(realpath "$1")
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
d8=$(ls "$ANDROID_HOME"/build-tools/*/lib/d8.jar | tail -n 1)
adb=${ADB:-$ANDROID_HOME/platform-tools/adb}
unzip -q "$aar" -d "$work/aar"
mkdir "$work/classes" "$work/dex"
javac -Xlint:-options --release 8 -cp "$work/aar/classes.jar" -d "$work/classes" tests/java/Check.java
java -cp "$d8" com.android.tools.r8.D8 --min-api 24 --output "$work/dex" "$work/aar/classes.jar" "$work/classes/"*.class
(cd "$work/dex" && zip -q check.jar classes.dex)
abi=$("$adb" shell getprop ro.product.cpu.abi | tr -d '\r')
there=/data/local/tmp/rythme
"$adb" shell "rm -rf $there; mkdir -p $there"
"$adb" push "$work/dex/check.jar" "$work/aar/jni/$abi/librythme_embed.so" "$there/" >/dev/null
echo "Android $("$adb" shell getprop ro.build.version.release | tr -d '\r'), $abi"
# (A program run by the shell: its output says whether it ended well.)
"$adb" shell "CLASSPATH=$there/check.jar app_process -Djava.library.path=$there $there Check 2>&1" | tee "$work/said"
grep -q '^java: [0-9]* ok' "$work/said"
