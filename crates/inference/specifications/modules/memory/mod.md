# Memory accounting boundary

**ZIP-INFERENCE-MEMORY-MOD-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/memory/mod.rs`

## Required implementation behavior

Expose reservation, KV/model caches and eviction through lease ownership. Capacities derive from resource manager.

## Decision and ownership

Use the lesser of the current lease and physical enforceable capacity per pool. Account for active and draining cache entries. Expose only lease-bound insertion and eviction operations.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Admit,
    Denied,
    UnknownCapacity,
    OutOfMemory,
}
pub(crate) fn cache_budget(
    lease_live: bool,
    limit_known: bool,
    bytes: u64,
    cap_bytes: u64,
) -> Decision {
    if !lease_live {
        return Decision::Denied;
    }
    if !limit_known {
        return Decision::UnknownCapacity;
    }
    if bytes > cap_bytes {
        return Decision::OutOfMemory;
    }
    Decision::Admit
}
#[test]
fn check_cache_budget() {
    assert_eq!(cache_budget(true, true, 8, 8), Decision::Admit);
    assert_eq!(cache_budget(true, false, 8, 8), Decision::UnknownCapacity);
}
```

## Acceptance

**ZIP-INFERENCE-MEMORY-MOD-T01.** Model code cannot allocate an unbounded cache through facade.
