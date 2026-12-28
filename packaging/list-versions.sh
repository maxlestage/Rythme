#!/bin/sh
# Puts releases/versions.txt on R2: every version published, one on each line, the
# newest last. Written from the folders that are really there (releases/v5.2.0/), so
# that it never names a version which is not published. A tool that installs Rythme
# reads it to know which is the last 5.1.
# Needs R2_BUCKET, R2_ENDPOINT and the keys of aws. See packaging/README.md.
set -eu

folder="s3://$R2_BUCKET/releases"
list="$(mktemp)"
trap 'rm -f "$list" "$list.found"' EXIT

# Apart from the filter, so that an error of aws stops the script.
aws s3 ls "$folder/" --endpoint-url "$R2_ENDPOINT" > "$list.found"
sed -nE 's|^ *PRE v([0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?)/$|\1|p' "$list.found" | sort -V > "$list"
if [ ! -s "$list" ]; then
  echo "no version in $folder: the list is left as it is" >&2
  exit 1
fi
cat "$list"
aws s3 cp "$list" "$folder/versions.txt" --endpoint-url "$R2_ENDPOINT" \
  --content-type "text/plain; charset=utf-8" --cache-control "public, max-age=300" --only-show-errors
