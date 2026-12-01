#!/usr/bin/env bash
# Builds the registry of Rythme packages. Run on Heroku by RustConfig once the emk/rust
# buildpack has installed Rust; works by hand too: ./heroku-build.sh. The Procfile starts
# target/release/rythme-registry.
set -euo pipefail

# Cargo fetches the git dependencies (Paquets and the repositories it uses, Rythme)
# through git. If some of them are private, the REPOS_TOKEN config var, a GitHub token
# that can read them, is given to git by a credential helper (the buildpack hands config
# vars over in ENV_DIR). The token stays out of every URL and of the logs.
if [ -z "${REPOS_TOKEN:-}" ] && [ -n "${ENV_DIR:-}" ] && [ -f "$ENV_DIR/REPOS_TOKEN" ]; then
  REPOS_TOKEN=$(<"$ENV_DIR/REPOS_TOKEN")
fi
if [ -n "${REPOS_TOKEN:-}" ]; then
  export REPOS_TOKEN CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0=credential.https://github.com.helper \
    GIT_CONFIG_VALUE_0='!f() { test "$1" = get && echo username=x-access-token && echo "password=$REPOS_TOKEN"; }; f'
fi
cd "$(dirname "$0")"
# On Heroku, Cargo builds into the buildpack's cache (CARGO_TARGET_DIR); here, into
# target/.
if [ -n "${CARGO_TARGET_DIR:-}" ]; then
  CARGO_TARGET_DIR=$(realpath -m "$CARGO_TARGET_DIR")
  export CARGO_TARGET_DIR
fi

echo "-----> Building the registry"
cargo build --release --locked --bin rythme-registry
mkdir -p target/release
if [ -n "${CARGO_TARGET_DIR:-}" ] && [ "$CARGO_TARGET_DIR" != "$(realpath -m target)" ]; then
  cp "$CARGO_TARGET_DIR/release/rythme-registry" target/release/
fi
echo "       target/release/rythme-registry ready"
