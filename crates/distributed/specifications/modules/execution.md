# Remote effect lifecycle

**ZIP-DISTRIBUTED-EXECUTION-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/execution.rs`

## Required implementation behavior

Persist dispatch intent, authorize data transfer, send bounded task payload, verify receipt and reconcile missing outcomes before retry.

## Acceptance

**ZIP-DISTRIBUTED-EXECUTION-T01.** Response loss retains unresolved effect rather than duplicating dispatch.

## Proposed decision port

Authorize transfer and persist unique intent before sending. Match authenticated response to intent, task and manifest. Return receipt ID only after recording it. Keep missing acknowledgments unresolved.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the resend predicate. Run the full scenario separately against the owning adapter.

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
    fn dispatch(&mut self, task: Id, epoch: u64, intent: Id, payload: Hash) -> Result<Id, Failure>;
}

#[test]
fn resend_boundary() {
    let check = |dispatched: bool, absent: bool| !dispatched || absent;
    assert!(check(false, true));
    assert!(!check(true, false));
}
```

## Service fixture

Drop the reply after a single send. Expect Unknown with one pending intent and no second send on reconnect.
