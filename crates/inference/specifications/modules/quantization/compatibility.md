# Backend quantization gate

**ZIP-INFERENCE-QUANTIZATION-COMPATIBILITY-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/quantization/compatibility.rs`

## Required implementation behavior

Verify exact model format, scheme, backend version and device support. Blended or unknown support remains unqualified.

## Decision and ownership

Look up the full qualification tuple for every tensor encoding. Require all members of a mixed layout to have measured support on the selected device. CPU-only evidence cannot satisfy GPU placement.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Qualified,
    UnsupportedFormat,
    Unavailable,
    UnsupportedDevice,
}
pub(crate) fn scheme_match(
    format_ok: bool,
    scheme_ok: bool,
    build_ok: bool,
    device_ok: bool,
) -> Decision {
    if !format_ok || !scheme_ok {
        return Decision::UnsupportedFormat;
    }
    if !build_ok {
        return Decision::Unavailable;
    }
    if !device_ok {
        return Decision::UnsupportedDevice;
    }
    Decision::Qualified
}
#[test]
fn check_scheme_match() {
    assert_eq!(scheme_match(true, true, true, true), Decision::Qualified);
    assert_eq!(
        scheme_match(true, true, true, false),
        Decision::UnsupportedDevice
    );
}
```

## Acceptance

**ZIP-INFERENCE-QUANTIZATION-COMPATIBILITY-T01.** CPU support does not imply same scheme is qualified on GPU.
