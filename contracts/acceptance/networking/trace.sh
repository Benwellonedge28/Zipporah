#!/bin/sh
# Run only where tracing child processes is permitted. Record syscall names and counts only.
set -eu
cd "$(dirname "$0")"
out=$(mktemp -d)
echo "$out"
unset ZIP_TEST_TCP
run() {
 name=$1
 shift
 strace -f -qq -c -e trace=%network -o "$out/$name.stats" "$@" >"$out/$name.log" 2>&1
 cat "$out/$name.stats"
 awk '$1 ~ /^[0-9]+[.]/ && $NF !~ /^(socketpair|recvfrom|total)$/ {exit 1}' "$out/$name.stats"
}
run networking sh check.sh
run configuration python3 ../configuration/check.py
run scheduler sh ../scheduler/check.sh
run distributed sh ../distributed/check.sh
