# Actual response representation

**ZIP-INFERENCE-RESPONSE-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/response.rs`

## Required implementation behavior

Distinguish complete, partial, failed and cancelled, with exact chunks and observed usage provenance. Reject invalid finish reason.

## Decision and ownership

Check the final marker against the observed chunk sequence and admitted finish vocabulary. Retain only the authorized prefix with its observed usage provenance. Unknown accounting blocks final settlement.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Complete,
    Cancelled,
    Partial,
    Failed,
    Reconcile,
}
pub(crate) fn finish(
    cancelled: bool,
    valid_reason: bool,
    terminal_seen: bool,
    has_prefix: bool,
    usage_known: bool,
) -> Decision {
    if cancelled {
        return Decision::Cancelled;
    }
    if !terminal_seen && has_prefix {
        return Decision::Partial;
    }
    if !terminal_seen || !valid_reason {
        return Decision::Failed;
    }
    if !usage_known {
        return Decision::Reconcile;
    }
    Decision::Complete
}
#[test]
fn check_finish() {
    assert_eq!(finish(false, true, true, true, true), Decision::Complete);
    assert_eq!(finish(false, true, false, true, true), Decision::Partial);
    assert_eq!(finish(false, false, true, true, true), Decision::Failed);
}
```

## Acceptance

**ZIP-INFERENCE-RESPONSE-T01.** Backend disconnect leaves prefix marked partial.
