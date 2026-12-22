#!/bin/sh
# Arguments are the UUID and stats_alloc crate archives.
set -eu
[ "$#" -eq 2 ] || { echo "usage: sh check.sh uuid.crate stats.crate" >&2; exit 2; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
printf '%s  %s\n' 3c14b15dffa2f4bd712103e857140aa04a4f2ff6e955c77d7eb8e53ee02a3b64 "$1" | sha256sum -c -
tar -xzf "$1" -C "$tmp"
rustc -V
rustfmt --edition 2021 --check surface.rs consumer.rs races.rs boundary.rs allocation.rs ../../../crates/foundation/src/lib.rs
rustc --edition 2021 --crate-name uuid --crate-type lib "$tmp/uuid-1.29.3/src/lib.rs" -o "$tmp/libuuid.rlib"
compile() {
 rustc --edition 2021 -L "$tmp" --extern uuid="$tmp/libuuid.rlib" "$@"
}
compile --crate-name foundation --crate-type lib -Dwarnings ../../../crates/foundation/src/lib.rs -o "$tmp/libfoundation.rlib"
downstream(){
 compile --extern foundation="$tmp/libfoundation.rlib" "$@"
}
downstream -Dwarnings --crate-type lib surface.rs -o "$tmp/libsurface.rlib"
echo "Foundation downstream signatures compiled"
for case in consumer races boundary; do
 downstream -Dwarnings --test "$case.rs" -o "$tmp/$case"
 timeout 30 "$tmp/$case" --test-threads=1
done
rustfmt --edition 2021 --check ../assignments/decisions.rs
downstream -Dwarnings --test ../assignments/decisions.rs -o "$tmp/assignments"
timeout 30 "$tmp/assignments" --test-threads=1
downstream -Dwarnings --crate-name assignment_reference --crate-type lib ../assignments/decisions.rs -o "$tmp/libassignment_reference.rlib"
cat > "$tmp/customer.rs" <<'RS'
#![forbid(unsafe_code)]
use assignment_reference::prelude::*;
pub fn consumer(port: &dyn AssignmentTransitions, id: AssignmentId, _: &ValidatedSpec<'_>, command: TransitionCommand) -> Result<TransitionReceipt, AssignmentError> {
    port.transition(id.identifier(), command)
}
fn main() {
    let _ = TransitionCommand { id: [1;16], expected_revision: 1, action: Action::Validate };
    assert_ne!(AssignmentState::Submitted, AssignmentState::Validated);
}
RS
downstream -Dwarnings --extern assignment_reference="$tmp/libassignment_reference.rlib" "$tmp/customer.rs" -o "$tmp/customer"
timeout 5 "$tmp/customer"
echo 'pub fn forge(s: ValidatedSpec) { let _ = s.input; }' >> "$tmp/customer.rs"
if downstream --extern assignment_reference="$tmp/libassignment_reference.rlib" "$tmp/customer.rs" -o "$tmp/rejected" 2>"$tmp/private.err"; then exit 1; fi
grep -F 'error[E0616]' "$tmp/private.err"
echo 'ZIP-ASSIGNMENTS-LIB-T01 consumer and privacy checked'
negative(){
 printf '%s\n' '#![forbid(unsafe_code)]' "$3" >"$tmp/reject.rs"
 if downstream --crate-type lib "$tmp/reject.rs" -o "$tmp/reject.rlib" 2>"$tmp/err";then
 echo "unexpected success $1";exit 1
 fi
 grep -Fq "$2" "$tmp/err" || { cat "$tmp/err";exit 1; }
 echo "expected rejection $1 ($2)"
}
negative token E0432 'use foundation::prelude::CancellationSource;'
negative uuid E0432 'use foundation::prelude::Uuid;'
negative fields E0451 'use foundation::prelude::*;fn bad(){let _=Identifier{kind:IdKind::Task,uuid:uuid::Uuid::from_u128(1)};}'
negative bounds E0451 'use foundation::validation::constraints::U64Range;fn bad(){let _=U64Range{min:1,max:0};}'
negative units E0308 'use foundation::types::quantity::Quantity;struct Bytes;struct Tokens;fn bad(){let _=Quantity::<Bytes>::new(1).checked_add(Quantity::<Tokens>::new(2));}'
negative lifetime E0515 'use foundation::{identity::namespace,prelude::Limit,contracts::component::ComponentDescriptor,types::version::Version};fn bad()->ComponentDescriptor<'"'"'static>{let n=namespace::parse("a",Limit::inclusive(1)).unwrap();ComponentDescriptor{id:&n,version:Version::parse("1.0.0").unwrap(),capabilities:&[]}}'
negative unsafe 'usage of an `unsafe` block' 'fn bad(){unsafe{}}'

# Counters run in a standalone process so unrelated test threads cannot charge them.
printf '%s  %s\n' 5c0e04424e733e69714ca1bbb9204c1a57f09f5493439520f9f68c132ad25eec "$2" | sha256sum -c -
tar -xzf "$2" -C "$tmp"
rustc --edition 2015 --crate-name stats_alloc --crate-type lib "$tmp/stats_alloc-0.1.10/src/lib.rs" -o "$tmp/libstats_alloc.rlib"
downstream -Dwarnings --extern stats_alloc="$tmp/libstats_alloc.rlib" allocation.rs -o "$tmp/allocation"
timeout 30 "$tmp/allocation"

mkdir -p "$tmp/vendor" "$tmp/cargo"
mv "$tmp"/uuid-1.29.3 "$tmp"/stats_alloc-0.1.10 "$tmp/vendor/"
export CARGO_HOME="$tmp/cargo" CARGO_TARGET_DIR="$tmp/target"
cat >"$CARGO_HOME/config.toml" <<CONFIG
[source.crates-io]
replace-with = "local"
[source.local]
directory = "$tmp/vendor"
CONFIG
for package in "$tmp"/vendor/*; do
 case "$package" in
 */uuid-*) checksum=3c14b15dffa2f4bd712103e857140aa04a4f2ff6e955c77d7eb8e53ee02a3b64 ;;
 */stats_alloc-*) checksum=5c0e04424e733e69714ca1bbb9204c1a57f09f5493439520f9f68c132ad25eec ;;
 esac
 printf '{"files":{},"package":"%s"}\n' "$checksum" > "$package/.cargo-checksum.json"
done

archives=$(dirname "$1")
unpack() {
    printf '%s  %s\n' "$2" "$1" | sha256sum -c -
    tar -xzf "$1" -C "$tmp/vendor"
    printf '{"files":{},"package":"%s"}\n' "$2" >"$tmp/vendor/$3/.cargo-checksum.json"
}
unpack "$archives/redb-5.0.1.crate" ef6032b210f6fbd634cb44e40f960d25b7b48f93f7e6a7d4b4e30692f5c7717c redb-5.0.1
unpack "$archives/libc-0.2.192.crate" 8cccbe505377e09edd634cc071be482879f2a2c6e8503a71693da34dba924308 libc-0.2.192
timeout 120 cargo test --workspace --frozen -- --test-threads=1
cargo tree --frozen -p foundation -e features
cargo metadata --frozen --format-version 1 > "$tmp/graph.json"
python3 - "$tmp/graph.json" <<'PYGRAPH'
import json,sys
if not __debug__: raise RuntimeError("Cargo graph checks require Python assertions")
with open(sys.argv[1]) as source:
    graph=json.load(source)
packages={p['id']: p['name'] for p in graph['packages']}
expected={
    'foundation': {'uuid','stats_alloc'}, 'configuration': {'foundation'},
    'storage': {'redb','foundation'}, 'events': {'storage','foundation'},
    'journal': {'storage','events','configuration','foundation','scheduler','runtime','resources'},
    'resources': {'foundation'}, 'runtime': {'foundation','storage','resources'},
    'scheduler': {'foundation','storage','resources'},
    'redb': {'libc'}, 'libc': set(), 'uuid': set(), 'stats_alloc': set(),
}
assert sorted(packages.values()) == sorted(expected)
for node in graph['resolve']['nodes']:
    name=packages[node['id']]
    assert set(node['features']) == {'redb':{'std'},'libc':{'default','std'}}.get(name,set())
    assert {d['name'] for d in node['deps']} == expected[name]
    for dep in node['deps']:
        dev = name=='journal' or dep['name']=='stats_alloc'
        assert {kind['kind'] for kind in dep['dep_kinds']} == {'dev' if dev else None}
print('Workspace dependencies and feature sets verified')
PYGRAPH
unset CARGO_TARGET_DIR

# The negative member has no local forbid attribute. The workspace must supply it.
cargo -V
mkdir -p "$tmp/lints/member/src"
cd "$tmp/lints"
cat >Cargo.toml <<'TOML'
[workspace]
resolver = "2"
members = ["member"]
[workspace.lints.rust]
unsafe_code = "forbid"
TOML
cat >member/Cargo.toml <<'TOML'
[package]
name = "lint-consumer"
version = "0.0.0"
edition = "2021"
[lints]
workspace = true
TOML
export CARGO_HOME="$tmp/cargo"
export RUSTFLAGS="-L dependency=$tmp --extern foundation=$tmp/libfoundation.rlib"
cat >member/src/lib.rs <<'RS'
pub use foundation::{cancellation,contracts,error,identity,limits,prelude,provenance,result,types,validation};
pub use foundation::prelude::{Digest,FoundationError,Identifier,IdKind,Limit,Result,Usage};
pub use foundation::types::{bounded,digest,duration,quantity,timestamp,version};
pub use foundation::identity::{generation,identifier,namespace};
pub use foundation::contracts::{capability,compatibility,component,lifecycle};
pub use foundation::validation::{constraints,invariant};
RS
cargo generate-lockfile --offline
cargo check --frozen
echo 'pub fn rejected() { unsafe {} }' >>member/src/lib.rs
if cargo check --frozen 2>"$tmp/lint.err"; then exit 1; fi
grep -F 'usage of an `unsafe` block' "$tmp/lint.err"
grep -F -- '-F unsafe-code' "$tmp/lint.err"
echo 'FND-ROOT-T01 inherited forbid verified'
