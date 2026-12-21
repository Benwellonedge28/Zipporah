# Checked resource estimate

**ZIP-INFERENCE-QUANTIZATION-ESTIMATION-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/quantization/estimation.rs`

## Required implementation behavior

Compute bytes and overhead from validated tensor dimensions and qualified layout. Reject overflow, unknown layout and unsupported required precision.

## Decision and ownership

Validate each dimension and checked-multiply into the element count. This profile admits whole blocks only. Sum encoded block bytes plus layout overhead using checked arithmetic before passing the aggregate to admission.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Fits,
    Malformed,
    Overflow,
    OutOfMemory,
}
pub(crate) fn layout_size(
    elements: u64,
    block_elements: u64,
    block_bytes: u64,
    overhead_bytes: u64,
    limit_bytes: u64,
) -> Decision {
    if elements == 0 || block_elements == 0 || block_bytes == 0 || elements % block_elements != 0 {
        return Decision::Malformed;
    }
    if (elements / block_elements)
        .checked_mul(block_bytes)
        .and_then(|n| n.checked_add(overhead_bytes))
        .is_none()
    {
        return Decision::Overflow;
    }
    if elements / block_elements * block_bytes + overhead_bytes > limit_bytes {
        return Decision::OutOfMemory;
    }
    Decision::Fits
}
#[test]
fn check_layout_size() {
    assert_eq!(layout_size(8, 4, 2, 1, 5), Decision::Fits);
    assert_eq!(layout_size(7, 4, 2, 1, 5), Decision::Malformed);
    assert_eq!(layout_size(u64::MAX, 1, 2, 0, 9), Decision::Overflow);
}
```

## Acceptance

**ZIP-INFERENCE-QUANTIZATION-ESTIMATION-T01.** Malformed dimensions cannot overflow into small admitted allocation.
