# Bounded generation session

**ZIP-INFERENCE-SESSION-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/session.rs`

## Required implementation behavior

Bind request, verified model, provider, epoch, resource envelope and cancellation handle. Reuse requires matching revisions and permitted cache scope.

## Decision and ownership

Compare immutable request, model and tokenizer, provider generation, policy epoch and lease. Hold a dedicated cancellation handle per session. On mismatch drain the old handle before considering replacement.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Reuse,
    Stale,
    Mismatch,
}
pub(crate) fn reuse(
    same_request: bool,
    same_model: bool,
    same_provider: bool,
    same_epoch: bool,
    lease_live: bool,
) -> Decision {
    if !same_epoch || !lease_live {
        return Decision::Stale;
    }
    if !same_request || !same_model || !same_provider {
        return Decision::Mismatch;
    }
    Decision::Reuse
}
#[test]
fn check_reuse() {
    assert_eq!(reuse(true, true, true, true, true), Decision::Reuse);
    assert_eq!(reuse(true, true, true, false, true), Decision::Stale);
    assert_eq!(reuse(true, false, true, true, true), Decision::Mismatch);
}
```

## Acceptance

**ZIP-INFERENCE-SESSION-T01.** Old session cannot accept new request under changed identity or policy.
