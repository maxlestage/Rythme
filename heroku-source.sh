#!/bin/sh
# heroku-source.sh OUT.tgz TREE MANIFEST...
# Makes the source tarball that Heroku builds: TREE of this repository (HEAD for the
# website, HEAD:registry for the registry), with the git dependencies of each
# MANIFEST (a path in TREE) vendored in vendor/ and a .cargo/config.toml that takes
# them from there. Heroku then builds without access to GitHub: the repositories can
# be private. Crates from crates.io are still downloaded as usual.
#
# Private git dependencies are read with the REPOS_TOKEN environment variable (a
# GitHub token that can read them), given to git by a credential helper.
set -eu
out=$1 tree=$2
shift 2
if [ -n "${REPOS_TOKEN:-}" ]; then
  export CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0=credential.https://github.com.helper \
    GIT_CONFIG_VALUE_0='!f() { test "$1" = get && echo username=x-access-token && echo "password=$REPOS_TOKEN"; }; f'
fi
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
git archive --format=tar "$tree" | tar -x -C "$stage"
first=$1
shift
set -- --manifest-path "$stage/$first" $(for m in "$@"; do printf ' --sync %s' "$stage/$m"; done)
(cd "$stage" && cargo vendor --locked "$@" vendor > vendor.toml)
mkdir -p "$stage/.cargo"
{
  echo "# Git dependencies, vendored by heroku-source.sh: Heroku builds without GitHub."
  # Only the git sources are replaced: crates.io stays as it is (cargo install too).
  awk 'BEGIN { RS = ""; ORS = "\n\n" } /^\[source\."git\+/ || /^\[source\.vendored-sources\]/' "$stage/vendor.toml"
} > "$stage/.cargo/config.toml"
rm "$stage/vendor.toml"
tar -czf "$out" -C "$stage" .
