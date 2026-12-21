# Agent runtime boundary

**ZIP-AGENTS-LIB-001 · v1.1 · Owner:** Agents maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/agents/src/lib.rs`

## Boundary and inputs

Declare modules from the [Agents crate design](../../DESIGN.md) and forbid unsafe first-party code. Export typed manifest and identity views, agent status, errors and the authorized lifecycle and dispatch interface. Keep mutable registry, mailbox and state transitions, provisional outputs and private authority constructors inside the crate.

## Behavior and failure handling

Use Foundation, Governance, Intelligence and Runtime as the only first-party dependencies. Composition supplies other identity, persistence and verification evidence through bounded typed interfaces. Import and object construction do not enable work, enumerate models, read credentials or open network connections. Effect controls require explicitly assembled, validated adapters.

## Acceptance

**ZIP-AGENTS-LIB-T01.** Compile a synthetic consumer inspecting a manifest and state view through public exports. Verify no adapter calls occur and the consumer cannot construct an approved grant or mutate the mailbox directly.

## Proposed consumer surface

The [isolated Rust reference](../../../../contracts/acceptance/agents/reference.rs) specifies the root names AgentId, Key, ManifestView, Lifecycle, StateView, AgentError, GrantRef, TaskRef, ReceiptRef and Dispatch. Re-export these names from the corresponding identity, manifest, lifecycle, state, error, permissions and execution modules. A Key represents an opaque 16-byte fixture identifier. Use typed validated identities at the service boundary. Public projections are untrusted input if returned to the service. Only the owning adapter may create the grant reference after authenticated lookup. The reference exposes no constructor. A borrowed view is valid only while the caller retains the scoped descriptor.

Dispatch borrows the bound adapter and grant for the call. Match assignment, caller and current epoch before inspecting the task. The expected revision guards admission. A returned receipt identifies the accepted task, without implying completion. On OutcomeUnknown query the original intent before considering another attempt. Keep the mailbox private. Run `sh contracts/acceptance/agents/check.sh` from the root for a positive consumer, two privacy failures, concurrent session isolation and both serialized orders of the revocation decision. The synthetic cases cover only the local boundary. Real grant verification, queue durability and model isolation remain integration gates.
