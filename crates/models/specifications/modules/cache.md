# Model cache accounting

**ZIP-MODELS-CACHE-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/cache.rs`

## Required implementation behavior

Key immutable weight/tokenizer artifacts by digest and scope. Track size, last use and pins; capacity uses resource policy. Verify reads before activation.

## Decision and ownership

Look up by scope and content digest. Protect the candidate from eviction while rechecking length and digest. Increment pin and last-use revision together. On pressure drain zero-pin entries by oldest use then digest.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Pin,
    Denied,
    Quarantine,
    Overflow,
}
pub(crate) fn cache_hit(same_scope: bool, digest_valid: bool, pins: u64) -> Decision {
    if !same_scope {
        return Decision::Denied;
    }
    if !digest_valid {
        return Decision::Quarantine;
    }
    if pins == u64::MAX {
        return Decision::Overflow;
    }
    Decision::Pin
}
#[test]
fn check_cache_hit() {
    assert_eq!(cache_hit(true, true, 0), Decision::Pin);
    assert_eq!(cache_hit(true, false, 0), Decision::Quarantine);
}
```

## Acceptance

**ZIP-MODELS-CACHE-T01.** Cache hit with corrupted bytes cannot return qualified model.
