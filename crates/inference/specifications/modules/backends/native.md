# First-party native adapter boundary

**ZIP-INFERENCE-BACKENDS-NATIVE-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/backends/native.rs`

## Required implementation behavior

Declare implemented format and sampling features with safe Rust stages and actual observations. Unimplemented behavior stays unavailable.

## Decision and ownership

Match an observed conformance receipt to the exact safe Rust kernel revision. Synthetic probes cannot set observed. Until that receipt exists advertise the kernel as unavailable.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    Unavailable,
    UnsupportedFormat,
    UnsupportedSampling,
}
pub(crate) fn allow_kernel(
    implemented: bool,
    observed: bool,
    format_supported: bool,
    sampler_supported: bool,
) -> Decision {
    if !implemented || !observed {
        return Decision::Unavailable;
    }
    if !format_supported {
        return Decision::UnsupportedFormat;
    }
    if !sampler_supported {
        return Decision::UnsupportedSampling;
    }
    Decision::Prepare
}
#[test]
fn check_allow_kernel() {
    assert_eq!(allow_kernel(true, true, true, true), Decision::Prepare);
    assert_eq!(allow_kernel(true, false, true, true), Decision::Unavailable);
}
```

## Acceptance

**ZIP-INFERENCE-BACKENDS-NATIVE-T01.** A simulated success or stub cannot qualify a feature.
