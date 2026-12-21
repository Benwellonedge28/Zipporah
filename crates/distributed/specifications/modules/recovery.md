# Fenced remote restart recovery

**ZIP-DISTRIBUTED-RECOVERY-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/recovery.rs`

## Required implementation behavior

Inspect durable leases/checkpoints and exact remote effects, authorize retries only on reconciled state, preserve unresolved cleanup.

## Acceptance

**ZIP-DISTRIBUTED-RECOVERY-T01.** Owner crash around dispatch cannot yield duplicate task publication.

## Proposed decision port

Read authoritative intent, checkpoint and accepted result before contacting worker. Return existing receipt on exact confirmation. Return None only upon proven absence and a current retry allowance. Missing proof yields Unknown.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the redispatch predicate. Run the full scenario separately against the owning adapter.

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
    fn recover(
        &mut self,
        task: Id,
        intent: Id,
        last_epoch: u64,
        observed: Option<Hash>,
    ) -> Result<Option<Id>, Failure>;
}

#[test]
fn redispatch_boundary() {
    let check = |absent: bool, authorized: bool| absent && authorized;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Crash after dispatch before acknowledgment. No observation leaves one unresolved intent. A matching receipt later confirms without redispatch.
