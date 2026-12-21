# Bounded disconnected intent queue

**ZIP-SYNCHRONIZATION-OFFLINE-QUEUE-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/offline_queue.rs`

## Required implementation behavior

Store immutable intent with expiry, scope and expected base, under configured item/byte bounds. Revalidate before any delayed transmission.

## Acceptance

**ZIP-SYNCHRONIZATION-OFFLINE-QUEUE-T01.** Expired or stale queued write does not run on reconnect.

## Proposed decision port

Charge immutable queue entry against both item and byte ceilings before insertion. Recheck scope, expiry and base before release to transport. Mark expired or superseded records ineligible without changing the remote cursor.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the queue predicate. Run the full scenario separately against the owning adapter.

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
    fn revalidate(
        &mut self,
        intent: Id,
        base: u64,
        expires_ms: u64,
        payload_bytes: u64,
        retained_bytes: u64,
    ) -> Result<Id, Failure>;
}

#[test]
fn queue_boundary() {
    let check = |now: u64, expiry: u64| now < expiry;
    assert!(check(1, 2));
    assert!(!check(2, 1));
}
```

## Service fixture

Reconnect at expiry 50 or with base 2 when target is 3. Send count remains zero. Exceeding queue capacity gives QueueFull.
