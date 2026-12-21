# Ollama adapter boundary

**ZIP-PROVIDERS-INFERENCE-OLLAMA-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/inference/ollama.rs`

## Required implementation behavior

Use explicitly approved local service and verified model/configuration. No automatic catalog download, implicit pull or hosted fallback.

## Decision and ownership

Resolve the alias once against the local catalog. Reject pull and hosted fallback instructions.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    UseLocal,
    Denied,
    Unavailable,
    Mismatch,
}
pub(crate) fn existing(
    approved_endpoint: bool,
    model_present: bool,
    digest_matches: bool,
) -> Decision {
    if !approved_endpoint {
        return Decision::Denied;
    }
    if !model_present {
        return Decision::Unavailable;
    }
    if !digest_matches {
        return Decision::Mismatch;
    }
    Decision::UseLocal
}
#[test]
fn check_existing() {
    assert_eq!(existing(true, true, true), Decision::UseLocal);
    assert_eq!(existing(true, false, false), Decision::Unavailable);
}
```

## Acceptance

**ZIP-PROVIDERS-INFERENCE-OLLAMA-T01.** Missing local model reports unavailable.
