# Backend format compatibility

**ZIP-MODELS-COMPATIBILITY-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/compatibility.rs`

## Required implementation behavior

Intersect verified format/tokenizer, backend versions and resource requirements; return qualified support or typed gap. No inference based on filename.

## Decision and ownership

Compare verified tokenizer, format revision and exact tensor scheme to the backend matrix. Require one eligible device satisfying all resource dimensions before issuing a compatibility receipt.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Compatible,
    Mismatch,
    UnsupportedFormat,
    Unavailable,
    Budget,
}
pub(crate) fn compatible(
    verified_pair: bool,
    format_ok: bool,
    quantization_ok: bool,
    backend_ok: bool,
    capacity_ok: bool,
) -> Decision {
    if !verified_pair {
        return Decision::Mismatch;
    }
    if !format_ok || !quantization_ok {
        return Decision::UnsupportedFormat;
    }
    if !backend_ok {
        return Decision::Unavailable;
    }
    if !capacity_ok {
        return Decision::Budget;
    }
    Decision::Compatible
}
#[test]
fn check_compatible() {
    assert_eq!(
        compatible(true, true, true, true, true),
        Decision::Compatible
    );
    assert_eq!(
        compatible(true, true, false, true, true),
        Decision::UnsupportedFormat
    );
}
```

## Acceptance

**ZIP-MODELS-COMPATIBILITY-T01.** Unsupported quantization variant fails before loading weights.
