# Per-chunk and final artifact integrity

**ZIP-SYNCHRONIZATION-INTEGRITY-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/integrity.rs`

## Required implementation behavior

Check sequence, length and digest for each numbered chunk and exact completed artifact digest before publish.

## Acceptance

**ZIP-SYNCHRONIZATION-INTEGRITY-T01.** Valid chunks in wrong order fail final verification.

## Proposed decision port

Require exact next index and declared length, verify the chunk digest then advance the staged sequence once. A repeat must match stored evidence before deduplication. Validate final concatenation against artifact digest separately.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the chunk predicate. Run the full scenario separately against the owning adapter.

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
    fn verify_chunk(
        &mut self,
        index: u64,
        expected_index: u64,
        declared_bytes: u64,
        bytes: &[u8],
        expected: Hash,
    ) -> Result<u64, Failure>;
}

#[test]
fn chunk_boundary() {
    let check = |index: u64, expected: u64| index == expected;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Deliver chunk 2 before 1. Return IntegrityMismatch with unchanged sequence. Repeating verified chunk 1 does not append twice.
