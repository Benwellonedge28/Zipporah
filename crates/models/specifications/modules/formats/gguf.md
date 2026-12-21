# Bounded GGUF metadata validation

**ZIP-MODELS-FORMATS-GGUF-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/formats/gguf.rs`

## Required implementation behavior

Use qualified parser, validate header/version, tensor dimensions, byte offsets and declared types with checked arithmetic. Reject unsupported quantization.

## Decision and ownership

Validate magic, version and bounded tensor count. Reject zero dimensions. Checked-multiply dimensions and encoding block size. Convert aligned offsets to absolute file coordinates with checked addition before testing each span.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Inspect,
    UnsupportedFormat,
    InvalidSpan,
}
pub(crate) fn tensor_span(
    version_ok: bool,
    scheme_ok: bool,
    offset_bytes: u64,
    length_bytes: u64,
    file_bytes: u64,
) -> Decision {
    if !version_ok || !scheme_ok {
        return Decision::UnsupportedFormat;
    }
    if length_bytes == 0
        || offset_bytes
            .checked_add(length_bytes)
            .is_none_or(|end| end > file_bytes)
    {
        return Decision::InvalidSpan;
    }
    Decision::Inspect
}
#[test]
fn check_tensor_span() {
    assert_eq!(tensor_span(true, true, 4, 4, 8), Decision::Inspect);
    assert_eq!(
        tensor_span(true, true, u64::MAX, 2, 8),
        Decision::InvalidSpan
    );
}
```

## Acceptance

**ZIP-MODELS-FORMATS-GGUF-T01.** Malformed offset or overflow returns typed invalid data without allocation over budget.
