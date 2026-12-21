# Preserved divergent history

**ZIP-SYNCHRONIZATION-CONFLICT-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/conflict.rs`

## Required implementation behavior

Detect concurrent revisions and keep both approved variants plus source provenance. Require reviewed resolution policy for noncommutative changes.

## Acceptance

**ZIP-SYNCHRONIZATION-CONFLICT-T01.** Divergent records are not silently overwritten by timestamp.

## Proposed decision port

If local equals base select incoming. If incoming equals base or both heads agree keep local. Otherwise return local and the concurrent incoming digest and record both provenances. Only reviewed resolution may collapse the pair.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the divergent predicate. Run the full scenario separately against the owning adapter.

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
    fn classify_heads(
        &mut self,
        base: Hash,
        local: Hash,
        incoming: Hash,
    ) -> Result<(Hash, Option<Hash>), Failure>;
}

#[test]
fn divergent_boundary() {
    let check = |base: u64, local: u64, incoming: u64| {
        base != local && base != incoming && local != incoming
    };
    assert!(check(1, 2, 3));
    assert!(!check(1, 1, 2));
}
```

## Service fixture

Base A, local B and incoming C returns B with Some(C) even if C is newer. Equal B heads return B with None.
