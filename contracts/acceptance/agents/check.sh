#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rustfmt --check --edition 2021 reference.rs
rustc --edition 2021 -Dwarnings --test reference.rs -o "$tmp/tests"
"$tmp/tests" --test-threads=1
rustc --edition 2021 -Dwarnings --crate-name agent_reference --crate-type lib reference.rs -o "$tmp/libagent_reference.rlib"
cat >"$tmp/client.rs" <<'RS'
#![forbid(unsafe_code)]
use agent_reference::*;
fn main(){
 let view=ManifestView{role:"reader",digest:[1;32],model:[2;16]};
 let id=AgentId{workspace:[1;16],assignment:[2;16],principal:[3;16],instance:[4;16],epoch:1};
 let state=StateView{id,revision:1,lifecycle:Lifecycle::Ready};
 assert_eq!((view.role,state.lifecycle),("reader",Lifecycle::Ready));
}
RS
compile_consumer(){
 rustc --edition 2021 --extern agent_reference="$tmp/libagent_reference.rlib" "$1" -o "$tmp/client"
}
compile_consumer "$tmp/client.rs"
"$tmp/client"
reject(){
 printf '%s\n' "$1" >"$tmp/negative.rs"
 if compile_consumer "$tmp/negative.rs" 2>"$tmp/error"; then exit 1; fi
 grep -F "$2" "$tmp/error"
}
reject 'fn main(){let _=agent_reference::GrantRef([1;16]);}' 'private'
reject 'fn main(){let _=agent_reference::mailbox::Mailbox;}' 'module `mailbox` is private'
echo 'ZIP-AGENTS-LIB-T01 view and privacy checks passed'
