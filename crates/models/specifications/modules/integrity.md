# Streaming model integrity

**ZIP-MODELS-INTEGRITY-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/integrity.rs`

## Required implementation behavior

Verify expected bytes and shard digests under admitted memory/storage bounds. No model handle before all required assets verified.

## Decision and ownership

Read bounded chunks through the approved SHA-256 port. Compare exact length including trailing bytes and digest independently per unique shard. Remaining counts unchecked required shards. Invoke only after all earlier shards have verified.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Verified,
    LengthMismatch,
    ChecksumMismatch,
    Continue,
}
pub(crate) fn verify_shard(
    expected_bytes: u64,
    actual_bytes: u64,
    digest_matches: bool,
    remaining_shards: u64,
) -> Decision {
    if expected_bytes != actual_bytes {
        return Decision::LengthMismatch;
    }
    if !digest_matches {
        return Decision::ChecksumMismatch;
    }
    if remaining_shards != 0 {
        return Decision::Continue;
    }
    Decision::Verified
}
#[test]
fn check_verify_shard() {
    assert_eq!(verify_shard(8, 8, true, 0), Decision::Verified);
    assert_eq!(verify_shard(8, 8, false, 0), Decision::ChecksumMismatch);
    assert_eq!(verify_shard(8, 7, true, 0), Decision::LengthMismatch);
    assert_eq!(verify_shard(8, 8, true, 1), Decision::Continue);
}
```

## Acceptance

**ZIP-MODELS-INTEGRITY-T01.** Single-byte divergence and incomplete shard each block readiness.
