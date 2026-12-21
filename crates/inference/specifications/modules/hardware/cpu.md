# CPU execution budget

**ZIP-INFERENCE-HARDWARE-CPU-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/hardware/cpu.rs`

## Required implementation behavior

Use qualified CPU features and bounded thread/memory requests. Detect capabilities at runtime; deny unsupported required instructions.

## Decision and ownership

Check runtime instruction support and use at most the leased threads. Free bytes exclude fixed assets and overhead. Reduce to the integer quotient of free bytes and per-item bytes, then reacquire the smaller reservation.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Keep,
    UnsupportedDevice,
    Invalid,
    OutOfMemory,
    Reduce,
}
pub(crate) fn fit_batch(
    isa_ok: bool,
    threads: u64,
    requested_items: u64,
    bytes_per_item: u64,
    free_bytes: u64,
) -> Decision {
    if !isa_ok {
        return Decision::UnsupportedDevice;
    }
    if threads == 0 || requested_items == 0 || bytes_per_item == 0 {
        return Decision::Invalid;
    }
    if free_bytes / bytes_per_item == 0 {
        return Decision::OutOfMemory;
    }
    if requested_items > free_bytes / bytes_per_item {
        return Decision::Reduce;
    }
    Decision::Keep
}
#[test]
fn check_fit_batch() {
    assert_eq!(fit_batch(true, 2, 4, 8, 32), Decision::Keep);
    assert_eq!(fit_batch(true, 2, 4, 8, 16), Decision::Reduce);
    assert_eq!(fit_batch(false, 2, 4, 8, 32), Decision::UnsupportedDevice);
}
```

## Acceptance

**ZIP-INFERENCE-HARDWARE-CPU-T01.** Low-capacity device reduces admitted batch without profile recompilation.
