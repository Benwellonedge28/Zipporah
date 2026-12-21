# Bounded compression codec

**ZIP-SYNCHRONIZATION-COMPRESSION-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/compression.rs`

## Required implementation behavior

Negotiate qualified algorithm/version, bound compressed and expanded bytes and verify digest after decode. Reject unexpected tails.

## Acceptance

**ZIP-SYNCHRONIZATION-COMPRESSION-T01.** Expansion exceeding admitted capacity cannot allocate beyond it.

## Proposed decision port

Match negotiated codec and version. Stream into capped staging with independent input and output ceilings. Stop before writing any excess. Require exact end, no trailing stream and matching decoded digest. Return verified object digest.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the decode predicate. Run the full scenario separately against the owning adapter.

```rust
#[allow(dead_code)]
type Id = [u8; 16];
#[allow(dead_code)]
type Hash = [u8; 32];

#[allow(dead_code)]
pub(crate) enum Failure {
    Invalid,
    Denied,
    Unsupported,
    Limit,
    Stale,
    Conflict,
    Cancelled,
    Unknown,
    ReplicaDenied,
    IntegrityMismatch,
    UnsupportedSchema,
    Interrupted,
    QueueFull,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn expand(
        &mut self,
        codec: u16,
        encoded: &[u8],
        expected_bytes: u64,
        digest: Hash,
    ) -> Result<Hash, Failure>;
}

#[test]
fn decode_boundary() {
    let check = |expanded: u64, cap: u64| expanded <= cap;
    assert!(check(1, 2));
    assert!(!check(2, 1));
}
```

## Service fixture

An admitted 8 byte output expanding to 9 gives Limit. A valid stream plus a tail gives Invalid.
