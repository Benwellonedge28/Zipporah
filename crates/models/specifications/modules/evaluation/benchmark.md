# Qualified benchmark execution

**ZIP-MODELS-EVALUATION-BENCHMARK-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/evaluation/benchmark.rs`

## Required implementation behavior

Pin model/backend/device, prompt fixture and seed, run under resource lease and capture exact usage and elapsed metrics.

## Decision and ownership

Key benchmark runs by host, device, model digest, backend build, prompt fixture, seed and profile. Keep raw usage and monotonic duration with each observation. Do not pool changed keys.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Compare,
    Denied,
    SeparateRun,
    Unmeasured,
}
pub(crate) fn sample(
    same_device: bool,
    same_fixture: bool,
    same_model: bool,
    lease_live: bool,
    elapsed_ms: u64,
) -> Decision {
    if !lease_live {
        return Decision::Denied;
    }
    if !same_device || !same_fixture || !same_model {
        return Decision::SeparateRun;
    }
    if elapsed_ms == 0 {
        return Decision::Unmeasured;
    }
    Decision::Compare
}
#[test]
fn check_sample() {
    assert_eq!(sample(true, true, true, true, 5), Decision::Compare);
    assert_eq!(sample(false, true, true, true, 5), Decision::SeparateRun);
}
```

## Acceptance

**ZIP-MODELS-EVALUATION-BENCHMARK-T01.** Changed device requires separate benchmark provenance.
