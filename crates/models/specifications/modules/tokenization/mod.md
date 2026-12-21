# Tokenizer adapter dispatch

**ZIP-MODELS-TOKENIZATION-MOD-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/tokenization/mod.rs`

## Required implementation behavior

Negotiate pinned tokenizer and vocabulary version. Do not infer tokenizer from text or model alias.

## Decision and ownership

Resolve exact tokenizer and vocabulary revisions from the verified manifest. Bind template and normalization rules to that pair. Missing evidence prevents admission and cannot be replaced with a character estimate.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Bind,
    Unavailable,
    Mismatch,
}
pub(crate) fn bind_tokenizer(
    tokenizer_known: bool,
    digest_matches: bool,
    vocabulary_matches: bool,
) -> Decision {
    if !tokenizer_known {
        return Decision::Unavailable;
    }
    if !digest_matches || !vocabulary_matches {
        return Decision::Mismatch;
    }
    Decision::Bind
}
#[test]
fn check_bind_tokenizer() {
    assert_eq!(bind_tokenizer(true, true, true), Decision::Bind);
    assert_eq!(bind_tokenizer(false, true, true), Decision::Unavailable);
}
```

## Acceptance

**ZIP-MODELS-TOKENIZATION-MOD-T01.** Unknown tokenizer cannot count input for admission.
