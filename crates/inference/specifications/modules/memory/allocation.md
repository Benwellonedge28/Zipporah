# Checked inference memory estimate

**ZIP-INFERENCE-MEMORY-ALLOCATION-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/memory/allocation.rs`

## Required implementation behavior

Reserve model assets, context and runtime overhead before allocation; use checked unit arithmetic and verified cleanup. Unknown required coordinate denies.

## Decision and ownership

Apply independently to host and device coordinates with fixed overhead included once per allocation. Reserve the full vector atomically. An allocation fault releases only confirmed unused coordinates.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Reserve,
    UnknownCapacity,
    Overflow,
    OutOfMemory,
}
pub(crate) fn reserve_bytes(
    known: bool,
    weights_bytes: u64,
    context_bytes: u64,
    overhead_bytes: u64,
    free_bytes: u64,
) -> Decision {
    if !known {
        return Decision::UnknownCapacity;
    }
    if weights_bytes
        .checked_add(context_bytes)
        .and_then(|n| n.checked_add(overhead_bytes))
        .is_none()
    {
        return Decision::Overflow;
    }
    if weights_bytes + context_bytes + overhead_bytes > free_bytes {
        return Decision::OutOfMemory;
    }
    Decision::Reserve
}
#[test]
fn check_reserve_bytes() {
    assert_eq!(reserve_bytes(true, 4, 2, 2, 8), Decision::Reserve);
    assert_eq!(reserve_bytes(true, 4, 2, 2, 7), Decision::OutOfMemory);
    assert_eq!(reserve_bytes(true, u64::MAX, 1, 0, 8), Decision::Overflow);
}
```

## Acceptance

**ZIP-INFERENCE-MEMORY-ALLOCATION-T01.** Overflow and insufficient device memory return distinct typed denial.
