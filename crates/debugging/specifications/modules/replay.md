# Deterministic scoped replay

**ZIP-DEBUGGING-REPLAY-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/replay.rs`

## Boundary and inputs

Reconstruct a bounded replay from exact candidate, runner, approved synthetic inputs, seeds, environment and observed command identity. Prepare through current authorized owning interfaces. Distinguish read-only observation replay, fresh fixture execution and external settlement.

## Behavior and failure handling

Never re-execute an unresolved external operation through generic debugger replay. Reconcile by the original intent with narrow separate authority. Enforce current budget, scope and compatible environment before a fresh synthetic attempt. Preserve old results and differences in new receipts.

## Acceptance

**ZIP-DEBUGGING-REPLAY-T01.** Replay a recorded local deterministic fixture, then attach a synthetic unknown provider result to the historical run. Verify only the local fixture is eligible and no new provider call occurs.
