# Verified model descriptor

**ZIP-MODELS-MODEL-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/model.rs`

## Required implementation behavior

Bind immutable ID, manifest/weight digests, format, tokenizer, availability and qualified capability. Ready requires verified content and approved compatibility.

## Decision and ownership

Join the immutable ID to its manifest digest, required weight set and tokenizer under one snapshot. Reject any absent or corrupted reference. Expose Ready only from an authorized committed record satisfying this check.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Eligible,
    Denied,
    MissingShard,
    Unverified,
    Unsupported,
}
pub(crate) fn readiness(
    complete: bool,
    verified: bool,
    compatible: bool,
    authorized: bool,
) -> Decision {
    if !authorized {
        return Decision::Denied;
    }
    if !complete {
        return Decision::MissingShard;
    }
    if !verified {
        return Decision::Unverified;
    }
    if !compatible {
        return Decision::Unsupported;
    }
    Decision::Eligible
}
#[test]
fn check_readiness() {
    assert_eq!(readiness(true, true, true, true), Decision::Eligible);
    assert_eq!(readiness(false, true, true, true), Decision::MissingShard);
}
```

## Acceptance

**ZIP-MODELS-MODEL-T01.** Model with missing shard remains unavailable.
