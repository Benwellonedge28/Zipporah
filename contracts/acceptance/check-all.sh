#!/bin/sh
# Run with a directory containing the four pinned crate archives.
set -eu
[ "$#" -eq 1 ] || { echo "usage: sh check-all.sh ARCHIVE_DIRECTORY" >&2; exit 2; }
archives=$(CDPATH='' cd "$1" && pwd)
cd "$(dirname "$0")/../.."
umask 077
unset ZIP_TEST_TCP
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export TMPDIR="$tmp"
python3 contracts/acceptance/traceability.py >"$tmp/trace.csv"
cd contracts/acceptance
for area in agents networking scheduler distributed; do
    sh "$area/check.sh"
done
python3 configuration/check.py
for model in cli/model cli/gateway storage/model; do
    rustfmt --edition 2021 --check "$model.rs"
    rustc --edition 2021 -Dwarnings --test "$model.rs" -o "$tmp/model"
    timeout 60 "$tmp/model" --test-threads=1
done
(cd foundation && sh check.sh "$archives/uuid.crate" "$archives/stats.crate")
(cd storage/disk && sh check.sh "$archives/redb-5.0.1.crate" "$archives/libc-0.2.192.crate")
echo "Local acceptance checks passed"
