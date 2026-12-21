# Bounded SafeTensors validation

**ZIP-MODELS-FORMATS-SAFETENSORS-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/formats/safetensors.rs`

## Required implementation behavior

Validate header and tensor names/shapes/offset ranges, data length and disallowed overlap under configured bounds. Do not execute content.

## Decision and ownership

Bound the length-prefixed header before decoding. Check shape product times element width against span length. Sort by start then end and name. Begin at zero and require the last end to equal payload length.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Accept,
    Duplicate,
    Overlap,
    InvalidSpan,
}
pub(crate) fn span(
    unique_name: bool,
    previous_end_bytes: u64,
    start_bytes: u64,
    end_bytes: u64,
    data_bytes: u64,
) -> Decision {
    if !unique_name {
        return Decision::Duplicate;
    }
    if start_bytes < previous_end_bytes {
        return Decision::Overlap;
    }
    if start_bytes != previous_end_bytes || end_bytes < start_bytes || end_bytes > data_bytes {
        return Decision::InvalidSpan;
    }
    Decision::Accept
}
#[test]
fn check_span() {
    assert_eq!(span(true, 4, 4, 8, 8), Decision::Accept);
    assert_eq!(span(true, 4, 3, 8, 8), Decision::Overlap);
    assert_eq!(span(true, 4, 4, 9, 8), Decision::InvalidSpan);
}
```

## Acceptance

**ZIP-MODELS-FORMATS-SAFETENSORS-T01.** Overlapping or out-of-file spans cannot produce tensors.
