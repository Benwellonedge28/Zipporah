# Gemini adapter boundary

**ZIP-PROVIDERS-INFERENCE-GEMINI-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/inference/gemini.rs`

## Required implementation behavior

Validate qualified modality and request shape, model version and destination policy, and distinguish rejection from complete output.

## Decision and ownership

Check every part before transmission. A blocked candidate remains rejected even on a clean transport close.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Encode,
    Denied,
    Unsupported,
    Invalid,
}
pub(crate) fn parts(
    modality_supported: bool,
    shape_valid: bool,
    model_pinned: bool,
    destination_approved: bool,
) -> Decision {
    if !destination_approved {
        return Decision::Denied;
    }
    if !modality_supported {
        return Decision::Unsupported;
    }
    if !shape_valid || !model_pinned {
        return Decision::Invalid;
    }
    Decision::Encode
}
#[test]
fn check_parts() {
    assert_eq!(parts(true, true, true, true), Decision::Encode);
    assert_eq!(parts(false, true, true, true), Decision::Unsupported);
}
```

## Acceptance

**ZIP-PROVIDERS-INFERENCE-GEMINI-T01.** Unsupported modality rejects before data egress.
