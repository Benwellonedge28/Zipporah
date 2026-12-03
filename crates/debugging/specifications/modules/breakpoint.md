# Scoped breakpoint requests

**ZIP-DEBUGGING-BREAKPOINT-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/breakpoint.rs`

## Boundary and inputs

Bind approved breakpoint request to exact candidate build, source symbol or range, owned process and current session generation. Use only qualified adapter modes in the local application fixture. A symbolic request has no effect until verified against actual executable revision.

## Behavior and failure handling

Record accepted breakpoint identity and scoped observation separately from the request. An unsupported location, revised program or stale session requires new validation. Remove only session-owned breakpoints. Uncertain control result retains its original identity for reconciliation.

## Acceptance

**ZIP-DEBUGGING-BREAKPOINT-T01.** Change the synthetic build after resolving a location. Verify the old breakpoint request cannot affect the new build or an unrelated target.
