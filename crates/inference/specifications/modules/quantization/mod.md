# Quantization negotiation boundary

**ZIP-INFERENCE-QUANTIZATION-MOD-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/quantization/mod.rs`

## Required implementation behavior

Map qualified formats, compatibility and estimation. Never infer tensor layout or backend support from label.

## Decision and ownership

Resolve the parser, check compatibility, then estimate the required layout. Store the resulting evidence against the immutable model and backend tuple. Reject any revision change before loading.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    UnsupportedFormat,
    UnknownCapacity,
}
pub(crate) fn quantized_load(
    known_layout: bool,
    exact_support: bool,
    size_checked: bool,
) -> Decision {
    if !known_layout || !exact_support {
        return Decision::UnsupportedFormat;
    }
    if !size_checked {
        return Decision::UnknownCapacity;
    }
    Decision::Prepare
}
#[test]
fn check_quantized_load() {
    assert_eq!(quantized_load(true, true, true), Decision::Prepare);
    assert_eq!(
        quantized_load(false, true, true),
        Decision::UnsupportedFormat
    );
}
```

## Acceptance

**ZIP-INFERENCE-QUANTIZATION-MOD-T01.** Unknown quantization is rejected before model load.
