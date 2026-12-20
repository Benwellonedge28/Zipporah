#!/bin/sh
# Provide the redb and libc archives in this order.
set -eu
[ "$#" -eq 2 ] || exit 2
umask 077
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export CARGO_HOME="$tmp/home" CARGO_TARGET_DIR="$tmp/target"
mkdir "$CARGO_HOME" "$tmp/vendor"
unpack() {
    printf '%s  %s\n' "$2" "$1" | sha256sum -c -
    tar -xzf "$1" -C "$tmp/vendor"
    printf '{"files":{},"package":"%s"}\n' "$2" >"$tmp/vendor/$3/.cargo-checksum.json"
}
unpack "$1" ef6032b210f6fbd634cb44e40f960d25b7b48f93f7e6a7d4b4e30692f5c7717c redb-5.0.1
unpack "$2" 8cccbe505377e09edd634cc071be482879f2a2c6e8503a71693da34dba924308 libc-0.2.192
cat >"$CARGO_HOME/config.toml" <<CONFIG
[source.crates-io]
replace-with = "offline"
[source.offline]
directory = "$tmp/vendor"
[net]
offline = true
CONFIG
rustc -vV
rustfmt --edition 2021 --check main.rs
cargo tree --frozen -e features
cargo build --frozen
timeout 60 "$CARGO_TARGET_DIR/debug/storage-rehearsal" "$tmp/run"
