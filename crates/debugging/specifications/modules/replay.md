# Deterministic scoped replay

**ZIP-DEBUGGING-REPLAY-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/replay.rs`

## Boundary and inputs

Reconstruct a bounded replay from exact candidate, runner, approved synthetic inputs, seeds, environment and observed command identity. Prepare through current authorized owning interfaces. Distinguish read-only observation replay, fresh fixture execution and external settlement.

## Behavior and failure handling

Never re-execute an unresolved external operation through generic debugger replay. Reconcile by the original intent with narrow separate authority. Enforce current budget, scope and compatible environment before a fresh synthetic attempt. Preserve old results and differences in new receipts.

## Replay modes and recovery

Separate immutable recorded observations, a fresh authorized execution of the synthetic fixture and reconciliation of an existing intent. Recorded observation replay uses the pinned decoding edition and has no external effects. Fresh execution pins inputs and creates a new attempt under [reproduction](reproduction.md).

Verify available artifact references and explicit environment equivalence. Use bounded deadlines and preserve older observations when comparison is impossible. Only the original effect owner may settle an unresolved intent. A replay request cannot exercise that authority.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for record editions, fresh attempt identity and recovery fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-REPLAY-T01` | Replay a recorded deterministic application fixture. Add a synthetic historical provider operation with an unknown disposition. | The local fixture remains eligible under current scope. Replay generates zero new provider calls and leaves the original effect with its owner. |
| `ZIP-DEBUGGING-REPLAY-T02` | Change the pinned record decoder for observation replay. In a separately authorized fresh fixture plan change the environment identity. | Require qualified decoder compatibility for the first view. Keep fresh results with the changed environment outside the old comparison scope. |

## Acceptance

**ZIP-DEBUGGING-REPLAY-T01.** Replay a recorded local deterministic fixture, then attach a synthetic unknown provider result to the historical run. Verify only the local fixture is eligible and no new provider call occurs.

**ZIP-DEBUGGING-REPLAY-T02.** Change the decoder edition for observation replay and the environment for a fresh run. Verify the former needs compatible evidence and the latter cannot support an equal-scope claim.
