# GPU device-specific placement

**ZIP-INFERENCE-HARDWARE-GPU-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/hardware/gpu.rs`

## Required implementation behavior

Compare model demand with approved accelerator's available memory and device capabilities. Avoid summing disjoint pools without qualified sharding.

## Decision and ownership

Filter by kernel and memory class, then compare the largest independently reservable pool against total demand. Two eight-byte devices still reject a nine-byte single allocation. Recheck the chosen pool at reservation.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    ReserveOne,
    UnsupportedDevice,
    Invalid,
    OutOfMemory,
}
pub(crate) fn fit_device(
    qualified: bool,
    needed_bytes: u64,
    largest_eligible_bytes: u64,
) -> Decision {
    if !qualified {
        return Decision::UnsupportedDevice;
    }
    if needed_bytes == 0 {
        return Decision::Invalid;
    }
    if needed_bytes > largest_eligible_bytes {
        return Decision::OutOfMemory;
    }
    Decision::ReserveOne
}
#[test]
fn check_fit_device() {
    assert_eq!(fit_device(true, 8, 8), Decision::ReserveOne);
    assert_eq!(fit_device(true, 9, 8), Decision::OutOfMemory);
}
```

## Acceptance

**ZIP-INFERENCE-HARDWARE-GPU-T01.** Combined VRAM cannot admit single-device workload larger than each pool.
