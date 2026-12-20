# Assignment crate boundary

**ZIP-ASSIGNMENTS-LIB-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the reference boundary. Independent review remains open.

**Planned source:** `crates/assignments/src/lib.rs`

## Required implementation behavior

Expose validated spec, state, typed commands and receipt; composition root injects storage, policy and verification ports. No hidden threads or remote writes.

## Interface and responsibility

Export the validated specification and assignment ID, the [state vocabulary](state.md), [transition commands and receipts](transitions.md) and read projections. Keep writer constructors, raw storage keys, unverified payloads and grant credentials out of the public prelude. Compose one authenticated transition port per scope. The domain depends only on its declared Foundation, Storage, Events, Governance and Verification ports. Inject live supervisor and repository operations from outside this crate.

Building a value or linking a consumer performs no I/O and registers no workers. Runtime startup owns service initialization. Propagate typed errors without converting an unavailable guard into an optional success. The reference compiles pure decision types in isolation. Qualify the full public module exports and dependency graph in a downstream consumer before workspace adoption.

The [reference prelude](../../../../contracts/acceptance/assignments/decisions.rs) publicly names AssignmentId, AssignmentError, ValidatedSpec, Progress, Summary, AssignmentState, Action, TransitionCommand, TransitionReceipt and AssignmentTransitions. Bind the port as a shared Send + Sync trait object. Its single method takes the checked assignment identifier and an owned command and returns a typed receipt or assignment error. The authentication context belongs to the injected implementation. Downstream code must be able to construct a Validate command and link a forwarding function without starting a service. The harness also requires compiler error E0616 for direct access to the validated input.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::construction` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-LIB-T01.** Link assignment DTOs without daemon startup.
