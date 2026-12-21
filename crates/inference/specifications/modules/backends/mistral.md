# Mistral adapter contract

**ZIP-INFERENCE-BACKENDS-MISTRAL-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/backends/mistral.rs`

## Required implementation behavior

Negotiate exact model/backend config and qualified features; map actual usage and completion. Do not infer support from name alone.

## Decision and ownership

Index qualification by model digest, runtime revision, quantization and device. Count template overhead inside context. Preserve the observed stop reason and usage even on failure.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    Mismatch,
    UnsupportedFormat,
    ContextLimit,
}
pub(crate) fn mistral_session(
    model_matches: bool,
    scheme_supported: bool,
    context_tokens: u64,
    max_tokens: u64,
) -> Decision {
    if !model_matches {
        return Decision::Mismatch;
    }
    if !scheme_supported {
        return Decision::UnsupportedFormat;
    }
    if context_tokens > max_tokens {
        return Decision::ContextLimit;
    }
    Decision::Prepare
}
#[test]
fn check_mistral_session() {
    assert_eq!(mistral_session(true, true, 4, 8), Decision::Prepare);
    assert_eq!(
        mistral_session(true, false, 4, 8),
        Decision::UnsupportedFormat
    );
    assert_eq!(mistral_session(true, true, 9, 8), Decision::ContextLimit);
}
```

## Acceptance

**ZIP-INFERENCE-BACKENDS-MISTRAL-T01.** Unsupported model context or quantization fails before generation.
