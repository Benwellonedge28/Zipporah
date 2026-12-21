#!/bin/sh
set -eu
cd "$(dirname "$0")"
umask 077
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rustfmt --edition 2021 --check transfer.rs failover.rs
rustc --edition=2021 --test -Dwarnings failover.rs -o "$tmp/failover"
TMPDIR="$tmp" timeout 20 "$tmp/failover" --exact fenced_recovery
timeout 20 python3 tls_test.py
rustc --edition=2021 -Dwarnings transfer.rs -o "$tmp/test"
cd "$tmp"
for node in A B; do
    openssl genpkey -algorithm ED25519 -out "$node.key"
    openssl pkey -in "$node.key" -pubout -out "$node.pub"
done
timeout 20 ./test start
status=0
timeout 20 ./test resume || status=$?
[ "$status" -eq 42 ] || { echo "unexpected interruption status $status" >&2; exit 1; }
timeout 20 ./test recover
