# Foundation

This crate's design covers typed UUID IDs, SemVer, tagged SHA-256 digests and bounded byte/count/time newtypes.

- [Implementation design](DESIGN.md)
- [Crate contributor instructions](AGENTS.md)
- [Architecture and component boundaries](../../specifications/0100-architecture/component-boundaries.md)

Acceptance fixture: Property-test lossless encode/decode, overflow boundaries and cancellation races.

## Initial implementation

The root Cargo workspace builds this library from [src/lib.rs](src/lib.rs). The source originated in the 26-module interface rehearsal at commit 226b9c6. The implementation remains unpublished and subject to independent review. It has no first-party dependencies. UUID parsing uses uuid 1.29.3 without default features. stats_alloc 0.1.10 is confined to tests.

Use the pinned Rust toolchain. With dependencies already cached, run these commands at the workspace root.

```sh
cargo fmt --all -- --check
cargo clippy --frozen --workspace --all-targets -- -D warnings
cargo test --frozen --workspace
cargo test --frozen --workspace --release
```

For a fresh offline build with local archives, follow the [acceptance instructions](../../contracts/acceptance/foundation/README.md). The harness also checks downstream imports, unit and privacy errors, allocation behavior and cancellation races. See the [dependency policy](../../DEPENDENCIES.md) before production use.
