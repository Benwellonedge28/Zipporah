# Assignment crate boundary

**ZIP-ASSIGNMENTS-LIB-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/assignments/src/lib.rs`

## Required implementation behavior

Expose validated spec, state, typed commands and receipt; composition root injects storage, policy and verification ports. No hidden threads or remote writes.

## Interface and responsibility

Export the validated specification and assignment ID, the [state vocabulary](state.md), [transition commands and receipts](transitions.md) and read projections. Keep writer constructors, raw storage keys, unverified payloads and grant credentials out of the public prelude. Compose one authenticated transition port per scope. The domain depends only on its declared Foundation, Storage, Events, Governance and Verification ports. Inject live supervisor and repository operations from outside this crate.

Building a value or linking a consumer performs no I/O and registers no workers. Runtime startup owns service initialization. Propagate typed errors without converting an unavailable guard into an optional success. The reference compiles pure decision types in isolation. Qualify the full public module exports and dependency graph in a downstream consumer before workspace adoption.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::construction` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-LIB-T01.** Link assignment DTOs without daemon startup.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
