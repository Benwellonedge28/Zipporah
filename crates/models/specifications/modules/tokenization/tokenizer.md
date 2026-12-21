# Exact token accounting port

**ZIP-MODELS-TOKENIZATION-TOKENIZER-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/tokenization/tokenizer.rs`

## Required implementation behavior

Encode/decode under bounded input and approved template, verify tokenizer digest and enforce context envelope. Distinguish invalid bytes and token excess.

## Decision and ownership

Bound bytes before decoding. Verify the pinned tokenizer on both encode and decode. Stop the streaming counter at first excess and discard provisional output. Never silently truncate or replace invalid byte sequences.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Accept,
    Budget,
    Mismatch,
    InvalidEncoding,
    ContextLimit,
}
pub(crate) fn encode(
    digest_matches: bool,
    valid_input: bool,
    input_bytes: u64,
    max_bytes: u64,
    tokens: u64,
    context_tokens: u64,
) -> Decision {
    if input_bytes > max_bytes {
        return Decision::Budget;
    }
    if !digest_matches {
        return Decision::Mismatch;
    }
    if !valid_input {
        return Decision::InvalidEncoding;
    }
    if tokens > context_tokens {
        return Decision::ContextLimit;
    }
    Decision::Accept
}
#[test]
fn check_encode() {
    assert_eq!(encode(true, true, 8, 8, 4, 4), Decision::Accept);
    assert_eq!(encode(false, true, 8, 8, 4, 4), Decision::Mismatch);
    assert_eq!(encode(true, false, 8, 8, 4, 4), Decision::InvalidEncoding);
}
```

## Acceptance

**ZIP-MODELS-TOKENIZATION-TOKENIZER-T01.** Changing tokenizer invalidates a previously admitted request.
