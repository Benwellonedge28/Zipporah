# Pinned loaded model cache

**ZIP-INFERENCE-MEMORY-MODEL-CACHE-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/memory/model_cache.rs`

## Required implementation behavior

Track digest, device/adapter, bytes and active handles, retain pins and verify release. Identity includes format and qualified capability.

## Decision and ownership

Match model digest, device, format, adapter build and capability revision. Increment under the same lock used to begin draining. Each session owns one release token. Refuse pressure eviction until the last token is settled.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Increment,
    Miss,
    Unavailable,
    Overflow,
}
pub(crate) fn pin_entry(key_matches: bool, draining: bool, pins: u64) -> Decision {
    if !key_matches {
        return Decision::Miss;
    }
    if draining {
        return Decision::Unavailable;
    }
    if pins == u64::MAX {
        return Decision::Overflow;
    }
    Decision::Increment
}
#[test]
fn check_pin_entry() {
    assert_eq!(pin_entry(true, false, 1), Decision::Increment);
    assert_eq!(pin_entry(true, true, 1), Decision::Unavailable);
    assert_eq!(pin_entry(true, false, u64::MAX), Decision::Overflow);
}
```

## Acceptance

**ZIP-INFERENCE-MEMORY-MODEL-CACHE-T01.** Session keeps its required model pinned during pressure.
