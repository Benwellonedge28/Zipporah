# Qualified GDB adapter

**ZIP-DEBUGGING-ADAPTERS-GDB-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/adapters/gdb.rs`

## Boundary and inputs

Use the exact pinned enrolled executable and debugger edition, authorized target identity, ABI and approved capability set. Build adapter requests from typed operations in a bounded local synthetic application session. Keep arbitrary command text and unreviewed scripts outside the interface.

## Behavior and failure handling

Verify ownership before requesting launch or an expressly allowed attachment. Apply the composed Terminal limits and read-only diagnostic policy where applicable. Mismatched identity or unsupported required commands block. Termination remains under the original supervisor.

## Typed local adapter handoff

Resolve a typed observation request against the enrolled GDB edition and the approved synthetic application session. Verify exact binary, target profile and owned stop event before using the qualified read-only operation. Raw debugger command text and project scripts are excluded from the request model.

Normalize bounded observations under the pinned adapter edition. Verify session generation before publishing evidence and retain an unavailable disposition if the stopped snapshot changed. [Session](../session.md) owns cancellation and effect reconciliation.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for typed request conformance and stopped-snapshot attribution and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-ADAPTERS-GDB-T01` | Use an enrolled mock local debugger with two requests, one naming an unenrolled dummy target and one outside the declared operation set. | Both preflight checks block. Record zero debugger starts and zero attachments. |
| `ZIP-DEBUGGING-ADAPTERS-GDB-T02` | Return an authorized synthetic frame observation for stop event `S1`, then deliver it after the owning fixture advances to `S2`. | Record the obsolete generation as unavailable for `S2` and withhold unpublished data from the new view. |

## Acceptance

**ZIP-DEBUGGING-ADAPTERS-GDB-T01.** Submit an unknown target identity and an undeclared command in separate tests. Verify both deny before any attachment or debugger process begins.

**ZIP-DEBUGGING-ADAPTERS-GDB-T02.** Collect an allowed observation for a synthetic stopped fixture, then resume or replace it before publication. Verify stale evidence remains unqualified.
