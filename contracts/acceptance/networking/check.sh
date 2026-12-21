#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export GATE="$tmp/gate.rs"
sed -n '/^```rust$/,/^```$/p' ../../../crates/networking/specifications/modules/offline.md | sed '1d;$d' > "$GATE"
rustfmt --edition 2021 --check boundary.rs
rustc --edition=2021 -Dwarnings --test boundary.rs -o "$tmp/check"
"$tmp/check" --test-threads=1
