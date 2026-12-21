# Scoped KV-cache accounting

**ZIP-INFERENCE-MEMORY-KV-CACHE-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/memory/kv_cache.rs`

## Required implementation behavior

Bind cached state to session, model/tokenizer, slot and grant. Resize under admitted limit and remove on scope invalidation. Serve no cross-scope entries.

## Decision and ownership

Key by session, model and tokenizer digests, slot generation and grant epoch. Fence and clear invalidated entries before reuse. Charge resize deltas before growth and release the old buffer after confirmed replacement.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Reuse,
    Revoke,
    Miss,
    OutOfMemory,
}
pub(crate) fn reuse_kv(
    grant_live: bool,
    session_matches: bool,
    pair_matches: bool,
    slot_matches: bool,
    requested_bytes: u64,
    cap_bytes: u64,
) -> Decision {
    if !grant_live {
        return Decision::Revoke;
    }
    if !session_matches || !pair_matches || !slot_matches {
        return Decision::Miss;
    }
    if requested_bytes > cap_bytes {
        return Decision::OutOfMemory;
    }
    Decision::Reuse
}
#[test]
fn check_reuse_kv() {
    assert_eq!(reuse_kv(true, true, true, true, 8, 8), Decision::Reuse);
    assert_eq!(reuse_kv(false, true, true, true, 8, 8), Decision::Revoke);
    assert_eq!(reuse_kv(true, true, false, true, 8, 8), Decision::Miss);
}
```

## Acceptance

**ZIP-INFERENCE-MEMORY-KV-CACHE-T01.** A revoked session or changed tokenizer cannot reuse cache.
