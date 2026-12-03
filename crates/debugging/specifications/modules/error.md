# Debug failure vocabulary

**ZIP-DEBUGGING-ERROR-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/error.rs`

## Boundary and inputs

Expose distinct nonreproducible, invalid target, adapter unavailable, denied attachment, exhausted budget, timeout and incomplete evidence classes. Preserve exact scope and bounded safe evidence. Raw debugger messages must not be presented as trusted control or repair results.

## Behavior and failure handling

Treat unknown launch, attachment or callback outcomes as unsettled until qualified reconciliation. A known prelaunch failure may retry only under current policy and budget. Distinguish unavailable observation from contradicted hypothesis. No error path can produce verified repair or widen debug authority.

## Acceptance

**ZIP-DEBUGGING-ERROR-T01.** Lose one valid result and observe unresolved status. Compare a completed nonreproducing run and a missing adapter. Verify each retains distinct classification and no verified repair.
