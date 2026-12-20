#!/bin/sh
# Run from this directory with the downloaded crate path as argument.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
printf '%s  %s\n' 3c14b15dffa2f4bd712103e857140aa04a4f2ff6e955c77d7eb8e53ee02a3b64 "$1" | sha256sum -c -
tar -xzf "$1" -C "$tmp"
rustc -V
rustfmt --edition 2021 --check consumer.rs races.rs reference/lib.rs
rustc --edition 2021 --crate-name uuid --crate-type lib "$tmp/uuid-1.29.3/src/lib.rs" -o "$tmp/libuuid.rlib"
compile() {
 rustc --edition 2021 -L "$tmp" --extern uuid="$tmp/libuuid.rlib" "$@"
}
compile --crate-name foundation --crate-type lib -Dwarnings reference/lib.rs -o "$tmp/libfoundation.rlib"
downstream(){
 compile --extern foundation="$tmp/libfoundation.rlib" "$@"
}
for case in consumer races; do
 downstream -Dwarnings --test "$case.rs" -o "$tmp/$case"
 timeout 30 "$tmp/$case" --test-threads=1
done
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
