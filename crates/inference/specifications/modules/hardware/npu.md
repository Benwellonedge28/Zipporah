# NPU qualification gate

**ZIP-INFERENCE-HARDWARE-NPU-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/hardware/npu.rs`

## Required implementation behavior

Require supported runtime, model shape and enforceable resource data. Unknown capacity denies required admission.

## Decision and ownership

Probe driver revision, operator shapes and enforceable memory limits without loading weights. Invalidate the candidate on a driver change and delegate the final capacity check to resources.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Candidate,
    Unavailable,
    UnsupportedDevice,
    UnknownCapacity,
}
pub(crate) fn npu_probe(
    driver_available: bool,
    shape_ok: bool,
    capacity_known: bool,
    enforceable: bool,
) -> Decision {
    if !driver_available {
        return Decision::Unavailable;
    }
    if !shape_ok {
        return Decision::UnsupportedDevice;
    }
    if !capacity_known || !enforceable {
        return Decision::UnknownCapacity;
    }
    Decision::Candidate
}
#[test]
fn check_npu_probe() {
    assert_eq!(npu_probe(true, true, true, true), Decision::Candidate);
    assert_eq!(npu_probe(false, true, true, true), Decision::Unavailable);
    assert_eq!(
        npu_probe(true, true, false, true),
        Decision::UnknownCapacity
    );
}
```

## Acceptance

**ZIP-INFERENCE-HARDWARE-NPU-T01.** Unavailable driver produces typed unavailability, not optimistic placement.
