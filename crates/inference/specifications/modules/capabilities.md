# Qualified backend support declaration

**ZIP-INFERENCE-CAPABILITIES-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/capabilities.rs`

## Required implementation behavior

Report supported formats, modalities, context, quantization and cancellation behavior by version and device. Unknown claims deny mandatory capability.

## Decision and ownership

Intersect measured modality, format, quantization, device, context and termination features for one adapter build. Keep unsupported and unknown separate in evidence and invalidate cached claims on version change.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Advertise,
    Unavailable,
    UnsupportedCancellation,
}
pub(crate) fn require_features(
    known: bool,
    qualified: bool,
    needs_cancel: bool,
    can_cancel: bool,
) -> Decision {
    if !known || !qualified {
        return Decision::Unavailable;
    }
    if needs_cancel && !can_cancel {
        return Decision::UnsupportedCancellation;
    }
    Decision::Advertise
}
#[test]
fn check_require_features() {
    assert_eq!(
        require_features(true, true, true, true),
        Decision::Advertise
    );
    assert_eq!(
        require_features(true, true, true, false),
        Decision::UnsupportedCancellation
    );
}
```

## Acceptance

**ZIP-INFERENCE-CAPABILITIES-T01.** Adapter advertising no cancellation cannot pass task requiring it.
