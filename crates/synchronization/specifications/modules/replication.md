# Scope-filtered bounded replication

**ZIP-SYNCHRONIZATION-REPLICATION-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/replication.rs`

## Required implementation behavior

Authorize peer and exact mutation set; stage verified data before durable apply. Enforce replay fencing and separate per-peer evidence.

## Acceptance

**ZIP-SYNCHRONIZATION-REPLICATION-T01.** Unauthorized data class does not enter transfer stream.

## Proposed decision port

Check every class against current peer and scope policy and fence the generation. Return a transfer permit bound to the complete manifest only after all checks pass. Record separate evidence per peer.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the replica predicate. Run the full scenario separately against the owning adapter.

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
    fn permit_batch(
        &mut self,
        peer: Id,
        generation: u64,
        manifest: Hash,
        classes: &[u16],
    ) -> Result<Id, Failure>;
}

#[test]
fn replica_boundary() {
    let check = |classes: u64, approved: u64| classes & approved == classes;
    assert!(check(1, 3));
    assert!(!check(1, 2));
}
```

## Service fixture

Peer approved for class 1 receives a batch with classes 1 and 2. Expect ReplicaDenied and zero transmitted bytes.
