# Scoped performance measurement

**ZIP-MODELS-EVALUATION-PERFORMANCE-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/evaluation/performance.rs`

## Required implementation behavior

Record representative workload, observed throughput, memory and first-token latency with platform/version. Numeric guarantees require qualified evidence.

## Decision and ownership

For a completed sample report integer tokens per second as 1000 times tokens divided by elapsed milliseconds, rounded down. Preserve the raw ratio, first-token latency, workload digest, platform version and measured peak bytes.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Measure,
    SeparateRun,
    Invalid,
    Overflow,
}
pub(crate) fn throughput(
    same_platform: bool,
    same_profile: bool,
    tokens: u64,
    elapsed_ms: u64,
    first_ms: u64,
) -> Decision {
    if !same_platform || !same_profile {
        return Decision::SeparateRun;
    }
    if elapsed_ms == 0 || first_ms > elapsed_ms {
        return Decision::Invalid;
    }
    if tokens.checked_mul(1000).is_none() {
        return Decision::Overflow;
    }
    Decision::Measure
}
#[test]
fn check_throughput() {
    assert_eq!(throughput(true, true, 8, 100, 10), Decision::Measure);
    assert_eq!(throughput(true, false, 8, 100, 10), Decision::SeparateRun);
}
```

## Acceptance

**ZIP-MODELS-EVALUATION-PERFORMANCE-T01.** A measured value on one host cannot be advertised across different profiles.
