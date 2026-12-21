# Durable apply cursor

**ZIP-SYNCHRONIZATION-CHECKPOINT-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/checkpoint.rs`

## Required implementation behavior

Commit applied delta and latest cursor/idempotency state in same storage transaction. Persist unknown outcome for inspection.

## Acceptance

**ZIP-SYNCHRONIZATION-CHECKPOINT-T01.** Crash after commit before reply resumes without reapplying.

## Proposed decision port

Within one storage transaction check replay identity, compare cursor and record the applied change set, cursor and receipt. Return target only after durable confirmation. On unknown commit reload the original key.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the commit predicate. Run the full scenario separately against the owning adapter.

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
    fn commit_cursor(
        &mut self,
        intent: Id,
        expected: u64,
        target: u64,
        manifest: Hash,
        changes: Hash,
    ) -> Result<u64, Failure>;
}

#[test]
fn commit_boundary() {
    let check = |current: u64, expected: u64| current == expected;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Crash before commit leaves cursor 4. Crash after commit to 6 and before reply returns 6 on replay with no second mutation.
