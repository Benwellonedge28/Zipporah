#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rustfmt --edition 2021 --check races.rs
for level in 0 3; do
 rustc --edition=2021 -Dwarnings -C opt-level=$level races.rs -o "$tmp/races"
 timeout 30 "$tmp/races"
done
