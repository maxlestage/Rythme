#!/usr/bin/env bash
# Builds the website of Rythme (site/), as the Dockerfile does: its browser side (Rust
# compiled to WebAssembly, with the interpreter for the playground) and its server, from
# the repository: ./build-site.sh. Then start it from site/:
#
#   cd site && target/release/rythme-site        # http://localhost:3000, or PORT
set -euo pipefail

# Cargo fetches the site's git dependencies (Paquets and the repositories it uses)
# through git. If some of them are private, the REPOS_TOKEN variable, a GitHub token
# that can read them, is given to git by a credential helper. The token stays out of
# every URL.
if [ -n "${REPOS_TOKEN:-}" ]; then
  export REPOS_TOKEN CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0=credential.https://github.com.helper \
    GIT_CONFIG_VALUE_0='!f() { test "$1" = get && echo username=x-access-token && echo "password=$REPOS_TOKEN"; }; f'
fi
# With CARGO_TARGET_DIR, the two builds below share that folder; without it, Cargo
# builds into site/target/.
if [ -n "${CARGO_TARGET_DIR:-}" ]; then
  CARGO_TARGET_DIR=$(realpath -m "$CARGO_TARGET_DIR")
  export CARGO_TARGET_DIR
fi
cd "$(dirname "$0")"

echo "-----> Building the browser side (Rust compiled to WebAssembly)"
# site/build.sh installs the wasm32 target and wasm-bindgen-cli (the version of
# site/Cargo.lock) when they are missing: a few minutes, once.
site/build.sh
echo "       site/public/pkg/ ready"

echo "-----> Building the server"
(cd site && cargo build --release --bin rythme-site)
if [ -n "${CARGO_TARGET_DIR:-}" ] && [ "$CARGO_TARGET_DIR" != "$(realpath -m site/target)" ]; then
  mkdir -p site/target/release
  cp "$CARGO_TARGET_DIR/release/rythme-site" site/target/release/
fi
echo "       site/target/release/rythme-site ready"
