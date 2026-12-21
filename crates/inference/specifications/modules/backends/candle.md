# Candle adapter contract

**ZIP-INFERENCE-BACKENDS-CANDLE-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/backends/candle.rs`

## Required implementation behavior

Check supported model/format and device/tokenizer pin, resolve admitted memory and execute under supervised cancellation. Report missing compiled features.

## Decision and ownership

Intersect the compiled feature set with the runtime probe before opening weights. Pin the exact tokenizer and device through teardown and report measured peak memory to the lease owner.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    UnsupportedDevice,
    UnsupportedFormat,
    Mismatch,
    Denied,
}
pub(crate) fn candle_load(
    compiled_for_device: bool,
    format_ok: bool,
    pair_verified: bool,
    lease_live: bool,
) -> Decision {
    if !compiled_for_device {
        return Decision::UnsupportedDevice;
    }
    if !format_ok {
        return Decision::UnsupportedFormat;
    }
    if !pair_verified {
        return Decision::Mismatch;
    }
    if !lease_live {
        return Decision::Denied;
    }
    Decision::Prepare
}
#[test]
fn check_candle_load() {
    assert_eq!(candle_load(true, true, true, true), Decision::Prepare);
    assert_eq!(
        candle_load(false, true, true, true),
        Decision::UnsupportedDevice
    );
}
```

## Acceptance

**ZIP-INFERENCE-BACKENDS-CANDLE-T01.** Unsupported GPU build cannot claim qualified GPU execution.
