#!/bin/sh
set -eu
cd "$(dirname "$0")"
umask 077
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rustfmt --edition 2021 --check transfer.rs
rustc --edition=2021 -Dwarnings transfer.rs -o "$tmp/test"
cd "$tmp"
for node in A B; do
    openssl genpkey -algorithm ED25519 -out "$node.key"
    openssl pkey -in "$node.key" -pubout -out "$node.pub"
done
for phase in start resume; do
    timeout 20 ./test "$phase"
done
