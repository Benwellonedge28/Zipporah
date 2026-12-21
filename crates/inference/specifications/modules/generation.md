# Cooperative generation loop

**ZIP-INFERENCE-GENERATION-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/generation.rs`

## Required implementation behavior

Validate input encoding, start under lease, emit bounded sequence and stop on configured output ceiling, cancellation or backend end. Retain real stop reason.

## Decision and ownership

Validate the encoded prefix once and poll cancellation before each bounded step. Debit each accepted token before emission. At coincident backend end and cap retain the backend reason. Never request another token after a stop.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    RequestToken,
    Cancel,
    InvalidUsage,
    BackendStop,
    OutputLimit,
}
pub(crate) fn next_step(
    cancelled: bool,
    backend_end: bool,
    emitted_tokens: u64,
    max_tokens: u64,
) -> Decision {
    if cancelled {
        return Decision::Cancel;
    }
    if emitted_tokens > max_tokens {
        return Decision::InvalidUsage;
    }
    if backend_end {
        return Decision::BackendStop;
    }
    if emitted_tokens == max_tokens {
        return Decision::OutputLimit;
    }
    Decision::RequestToken
}
#[test]
fn check_next_step() {
    assert_eq!(next_step(false, false, 2, 3), Decision::RequestToken);
    assert_eq!(next_step(false, false, 3, 3), Decision::OutputLimit);
    assert_eq!(next_step(true, false, 3, 3), Decision::Cancel);
}
```

## Acceptance

**ZIP-INFERENCE-GENERATION-T01.** Tokens generated at output limit do not trigger unbounded continuation.
