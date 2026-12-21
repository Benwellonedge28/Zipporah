# Qualified sampling controls

**ZIP-INFERENCE-SAMPLING-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/sampling.rs`

## Required implementation behavior

Validate temperature, seed, selection mode and backend semantics before generation. Reject unsupported values and record deterministic options only when qualified.

## Decision and ownership

Use finite nonnegative thousandths in this profile. Reject lossy conversions and unknown selection modes. Bind the supplied seed and backend revision to the request. Deterministic replay still requires independent qualification.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Apply,
    UnsupportedSampling,
    UnsupportedSeed,
}
pub(crate) fn options(
    temperature_milli: u64,
    max_milli: u64,
    seed_requested: bool,
    seed_supported: bool,
    mode_known: bool,
) -> Decision {
    if !mode_known || temperature_milli > max_milli {
        return Decision::UnsupportedSampling;
    }
    if seed_requested && !seed_supported {
        return Decision::UnsupportedSeed;
    }
    Decision::Apply
}
#[test]
fn check_options() {
    assert_eq!(options(500, 1000, true, true, true), Decision::Apply);
    assert_eq!(
        options(500, 1000, true, false, true),
        Decision::UnsupportedSeed
    );
}
```

## Acceptance

**ZIP-INFERENCE-SAMPLING-T01.** Unsupported seed cannot be silently treated as deterministic.
