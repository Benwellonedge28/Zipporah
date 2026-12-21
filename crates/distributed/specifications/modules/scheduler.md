# Revision-checked remote claim

**ZIP-DISTRIBUTED-SCHEDULER-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/scheduler.rs`

## Required implementation behavior

Choose ready reviewed task, obtain admitted node lease and claim under current epoch. Compensate unused reservations only after proof.

## Acceptance

**ZIP-DISTRIBUTED-SCHEDULER-T01.** Two coordinators racing cannot issue independently valid epochs for the same task.

## Proposed decision port

Check ready state and exact reservation. Compare and increment owner epoch in the same transaction as the claim. A loser releases only its proven unused reservation.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the claim predicate. Run the full scenario separately against the owning adapter.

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
    fn claim(
        &mut self,
        task: Id,
        node: Id,
        expected_epoch: u64,
        reservation: Id,
    ) -> Result<u64, Failure>;
}

#[test]
fn claim_boundary() {
    let check = |expected: u64, current: u64| expected == current;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Two claims at epoch 8 produce one epoch 9 and one Stale. Only the winner dispatches.
