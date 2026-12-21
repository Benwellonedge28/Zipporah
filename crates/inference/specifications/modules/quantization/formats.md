# Typed quantization format registry

**ZIP-INFERENCE-QUANTIZATION-FORMATS-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/quantization/formats.rs`

## Required implementation behavior

Represent exact version, tensor block or element shape, encoding and supported adapters. Validate metadata under bounded parser.

## Decision and ownership

Bound the header before parsing. Resolve the versioned encoding table and require matching block length, byte order and element precision. Reject ambiguous tags without guessing a default.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Decode,
    Budget,
    UnsupportedFormat,
    Malformed,
}
pub(crate) fn decode_layout(
    version_ok: bool,
    encoding_known: bool,
    block_elements: u64,
    header_bytes: u64,
    cap_bytes: u64,
) -> Decision {
    if header_bytes > cap_bytes {
        return Decision::Budget;
    }
    if !version_ok || !encoding_known {
        return Decision::UnsupportedFormat;
    }
    if block_elements == 0 {
        return Decision::Malformed;
    }
    Decision::Decode
}
#[test]
fn check_decode_layout() {
    assert_eq!(decode_layout(true, true, 8, 4, 4), Decision::Decode);
    assert_eq!(
        decode_layout(true, false, 8, 4, 4),
        Decision::UnsupportedFormat
    );
}
```

## Acceptance

**ZIP-INFERENCE-QUANTIZATION-FORMATS-T01.** Unsupported block/type fails decode without default interpretation.
