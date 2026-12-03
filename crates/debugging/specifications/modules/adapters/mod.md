# Debugger capability negotiation

**ZIP-DEBUGGING-ADAPTERS-MOD-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/adapters/mod.rs`

## Boundary and inputs

Select the approved DAP, GDB or LLDB adapter by exact identity, edition, target and policy-supported features. Separate read-only analysis from owned process launch or explicitly authorized attachment. Discovery records metadata only and does not acquire ownership.

## Behavior and failure handling

Reject missing required qualification or ambiguous selection before setup. No fallback to another debugger or process. Bind successful selection to the current scope, attempt and allowed operations. Unsupported input leaves the session inactive and explicit.

## Acceptance

**ZIP-DEBUGGING-ADAPTERS-MOD-T01.** Provide an unqualified adapter and a running unrelated synthetic target. Verify the session reports unavailable and makes no process or attach calls.
