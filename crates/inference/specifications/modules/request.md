# Inference request DTO

**ZIP-INFERENCE-REQUEST-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/request.rs`

## Required implementation behavior

Pin inputs, model/tokenizer, output schema, modality, deadline, seed where supported and admitted token limit. Validate required values strictly.

## Decision and ownership

Bind input artifact digests, model and tokenizer, modality, schema, seed, token ceilings and deadline to the approved request. Compare after canonical decoding and before opening a generation session.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    CountInput,
    Denied,
    Invalid,
    Expired,
    ContextLimit,
}
pub(crate) fn approved_request(
    envelope_matches: bool,
    encoding_ok: bool,
    remaining_ms: u64,
    output_tokens: u64,
) -> Decision {
    if !envelope_matches {
        return Decision::Denied;
    }
    if !encoding_ok {
        return Decision::Invalid;
    }
    if remaining_ms == 0 {
        return Decision::Expired;
    }
    if output_tokens == 0 {
        return Decision::ContextLimit;
    }
    Decision::CountInput
}
#[test]
fn check_approved_request() {
    assert_eq!(approved_request(true, true, 1, 8), Decision::CountInput);
    assert_eq!(approved_request(false, true, 1, 8), Decision::Denied);
}
```

## Acceptance

**ZIP-INFERENCE-REQUEST-T01.** Changed request arguments invalidate exact match with approved envelope.
