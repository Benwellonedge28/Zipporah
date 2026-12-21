# Deterministic eligible reclamation

**ZIP-INFERENCE-MEMORY-EVICTION-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/memory/eviction.rs`

## Required implementation behavior

Evict only unpinned compatible device entries according to approved usage/age order. Reconcile release before admitting new capacity.

## Decision and ownership

Sort eligible entries by oldest use then digest. Compare pins again under the cache revision fence before marking draining. Reconcile device release before crediting any bytes.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Credit,
    Skip,
    Pinned,
    ScheduleDrain,
}
pub(crate) fn eviction_candidate(same_pool: bool, pins: u64, teardown_confirmed: bool) -> Decision {
    if !same_pool {
        return Decision::Skip;
    }
    if pins != 0 {
        return Decision::Pinned;
    }
    if !teardown_confirmed {
        return Decision::ScheduleDrain;
    }
    Decision::Credit
}
#[test]
fn check_eviction_candidate() {
    assert_eq!(eviction_candidate(true, 0, true), Decision::Credit);
    assert_eq!(eviction_candidate(true, 1, false), Decision::Pinned);
    assert_eq!(eviction_candidate(true, 0, false), Decision::ScheduleDrain);
}
```

## Acceptance

**ZIP-INFERENCE-MEMORY-EVICTION-T01.** Pinned model survives eviction pressure.
