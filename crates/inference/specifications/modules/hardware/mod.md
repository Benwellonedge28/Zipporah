# Device execution negotiation

**ZIP-INFERENCE-HARDWARE-MOD-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/hardware/mod.rs`

## Required implementation behavior

Resolve approved device adapter by enforceable capacity, compatible model and scoped availability. Resource admission remains authoritative.

## Decision and ownership

Prefer the already leased qualified accelerator. After an unsupported probe, apply explicit CPU policy, check the model and instruction set again and require a fresh CPU reservation. No network route is introduced.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Cpu,
    Accelerator,
    Denied,
    UnsupportedDevice,
    OutOfMemory,
}
pub(crate) fn placement(
    accelerator_ok: bool,
    cpu_allowed: bool,
    cpu_compatible: bool,
    cpu_reserved: bool,
) -> Decision {
    if accelerator_ok {
        return Decision::Accelerator;
    }
    if !cpu_allowed {
        return Decision::Denied;
    }
    if !cpu_compatible {
        return Decision::UnsupportedDevice;
    }
    if !cpu_reserved {
        return Decision::OutOfMemory;
    }
    Decision::Cpu
}
#[test]
fn check_placement() {
    assert_eq!(placement(false, true, true, true), Decision::Cpu);
    assert_eq!(placement(false, false, true, true), Decision::Denied);
    assert_eq!(
        placement(false, true, false, true),
        Decision::UnsupportedDevice
    );
    assert_eq!(placement(false, true, true, false), Decision::OutOfMemory);
    assert_eq!(placement(true, true, true, true), Decision::Accelerator);
}
```

## Acceptance

**ZIP-INFERENCE-HARDWARE-MOD-T01.** Unsupported accelerator does not automatically imply CPU is usable.
