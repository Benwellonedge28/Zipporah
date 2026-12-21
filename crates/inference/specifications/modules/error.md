# Inference failure taxonomy

**ZIP-INFERENCE-ERROR-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/error.rs`

## Required implementation behavior

Separate incompatible model, device unavailable, budget/resource exhaustion, denied egress, cancelled, partial response and adapter failure.

## Decision and ownership

Preserve the original load error for incompatible device, format or exhausted capacity before streaming. At exit retain prefix length and cleanup state separately from the primary error. Accept Complete only with the response validator’s terminal proof.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Complete,
    Denied,
    Cancelled,
    Partial,
    AdapterFailure,
}
pub(crate) fn classify_exit(
    partial: bool,
    egress_denied: bool,
    cancelled: bool,
    adapter_failed: bool,
) -> Decision {
    if egress_denied {
        return Decision::Denied;
    }
    if cancelled {
        return Decision::Cancelled;
    }
    if partial {
        return Decision::Partial;
    }
    if adapter_failed {
        return Decision::AdapterFailure;
    }
    Decision::Complete
}
#[test]
fn check_classify_exit() {
    assert_eq!(
        classify_exit(false, false, false, false),
        Decision::Complete
    );
    assert_eq!(classify_exit(true, false, false, true), Decision::Partial);
    assert_eq!(classify_exit(true, true, false, true), Decision::Denied);
}
```

## Acceptance

**ZIP-INFERENCE-ERROR-T01.** Partial response cannot be converted to verified success.
