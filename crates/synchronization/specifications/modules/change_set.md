# Ordered scoped delta

**ZIP-SYNCHRONIZATION-CHANGE-SET-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/change_set.rs`

## Required implementation behavior

Normalize and validate unique operations, source base and evidence. Any denied path or unsupported delete blocks apply instead of dropping operation.

## Acceptance

**ZIP-SYNCHRONIZATION-CHANGE-SET-T01.** Duplicate record ID with different payload conflicts.

## Proposed decision port

Inspect every tuple of record, payload digest and delete flag. Reject unauthorized deletes or paths as one batch. Collapse exact repeats by record while preserving source order. Different payload or action under one ID conflicts. Return unique count.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the changes predicate. Run the full scenario separately against the owning adapter.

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
    fn normalize(
        &mut self,
        base: u64,
        changes: &[(Id, Hash, bool)],
        allow_delete: bool,
    ) -> Result<u32, Failure>;
}

#[test]
fn changes_boundary() {
    let check = |same_id: bool, same_payload: bool| !same_id || same_payload;
    assert!(check(false, true));
    assert!(!check(true, false));
}
```

## Service fixture

Two entries with same key and different hashes give Conflict with no prefix applied. Repeating identical entries yields 1.
