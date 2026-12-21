# Scope-safe inference telemetry

**ZIP-INFERENCE-METRICS-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/metrics.rs`

## Required implementation behavior

Record observed tokens, duration, admitted/actual capacity and outcome using bounded labels; no prompts or private content. Audit separate.

## Decision and ownership

Project numeric token counts, elapsed monotonic milliseconds, peak bytes and finite outcome tags only. Discard extra fields including a PRIVATE canary before export. Never infer zero from a missing sample or substitute metrics for audit evidence.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Record,
    Redact,
    Drop,
    Unknown,
}
pub(crate) fn record_sample(
    allowed_fields: bool,
    labels: u64,
    max_labels: u64,
    observed: bool,
) -> Decision {
    if !allowed_fields {
        return Decision::Redact;
    }
    if labels > max_labels {
        return Decision::Drop;
    }
    if !observed {
        return Decision::Unknown;
    }
    Decision::Record
}
#[test]
fn check_record_sample() {
    assert_eq!(record_sample(true, 2, 2, true), Decision::Record);
    assert_eq!(record_sample(false, 2, 2, true), Decision::Redact);
}
```

## Acceptance

**ZIP-INFERENCE-METRICS-T01.** Synthetic prompt canary never appears in metrics export.
