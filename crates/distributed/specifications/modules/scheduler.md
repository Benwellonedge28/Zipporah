# Revision-checked remote claim

**ZIP-DISTRIBUTED-SCHEDULER-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/scheduler.rs`

## Required implementation behavior

Choose ready reviewed task, obtain admitted node lease and claim under current epoch. Compensate unused reservations only after proof.

## Acceptance

**ZIP-DISTRIBUTED-SCHEDULER-T01.** Two coordinators racing cannot issue independently valid epochs for the same task.

## Proposed decision port

The [scheduler](../../../scheduler/DESIGN.md) first persists durable attempt intent and its attempt epoch. Resources then grants a reservation bound to that attempt and authorized node. Scheduler commits the claim by compare-and-swap. The owner links the committed claim and reservation to a distinct remote task fence before dispatch. Never equate the scheduler epoch with the remote fence. After interruption reconcile both records by attempt and reservation ID before retrying. Reject stale results, changed node capability and expired leases. A partition leaves submitted work unresolved.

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
    use std::sync::atomic::{AtomicU64, Ordering};
    let owner = AtomicU64::new(8);
    let claim = |expected: u64, attempt: u64, reserved_for: u64, live: bool| {
        if !live || attempt != reserved_for {
            return None;
        }
        let next = expected.checked_add(1)?;
        owner
            .compare_exchange(expected, next, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| next)
    };
    assert_eq!(claim(8, 4, 3, true), None);
    assert_eq!(claim(8, 4, 4, false), None);
    let mut outcomes = std::thread::scope(|s| {
        let a = s.spawn(|| claim(8, 4, 4, true));
        let b = s.spawn(|| claim(8, 4, 4, true));
        [a.join().unwrap(), b.join().unwrap()]
    });
    outcomes.sort();
    assert_eq!(outcomes, [None, Some(9)]);
    assert_eq!(claim(8, 4, 4, true), None);
}
```

## Service fixture

Two claims at epoch 8 produce one epoch 9 and one Stale. Only the winner dispatches.
