# Durable owner-side distributed checkpoint

**ZIP-DISTRIBUTED-CHECKPOINT-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/checkpoint.rs`

## Required implementation behavior

Record attempt, artifact/digest, progress and epoch in owner storage, rejecting stale/unverified updates. Node cache is not authority.

## Acceptance

**ZIP-DISTRIBUTED-CHECKPOINT-T01.** Worker restart cannot replace latest owner checkpoint.

## Proposed decision port

Validate owner epoch and verified progress before comparing the expected next sequence. Commit the checkpoint and evidence reference together. Never reset sequence from worker state.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the checkpoint predicate. Run the full scenario separately against the owning adapter.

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
    NoEligibleNode,
    LeaseLost,
    RemoteResultInvalid,
    Partitioned,
    MembershipDenied,
    CapacityExceeded,
    Expired,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn advance(
        &mut self,
        task: Id,
        epoch: u64,
        sequence: u64,
        evidence: Hash,
    ) -> Result<u64, Failure>;
}

#[test]
fn checkpoint_boundary() {
    let check = |last: u64, next: u64| last.checked_add(1) == Some(next);
    assert!(check(1, 2));
    assert!(!check(1, 3));
}
```

## Service fixture

Owner at 10 rejects restarted worker sequence 1 as Stale. Sequence 11 with verified evidence advances once.
