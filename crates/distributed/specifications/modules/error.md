# Distributed execution failures

**ZIP-DISTRIBUTED-ERROR-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/error.rs`

## Required implementation behavior

Distinguish rejected membership, stale epoch, expired lease, unavailable capability, partition, bad artifact and uncertain effect.

## Acceptance

**ZIP-DISTRIBUTED-ERROR-T01.** A partition never implies remote task definitely failed.

## Proposed decision port

Classify lost connectivity before remote acceptance as Partitioned. If work was dispatched and no receipt is available, report Unknown and retain the intent. Do not infer task failure or free capacity.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the uncertainty predicate. Run the full scenario separately against the owning adapter.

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
    fn classify_partition(
        &mut self,
        dispatched: bool,
        receipt: Option<Id>,
        reachable: bool,
    ) -> Result<Failure, Failure>;
}

#[test]
fn uncertainty_boundary() {
    let check = |dispatched: bool, confirmed: bool| dispatched && !confirmed;
    assert!(check(true, false));
    assert!(!check(false, true));
}
```

## Service fixture

Dispatch once, lose contact without receipt. Expect Unknown with a retained reservation. A disconnected peer before dispatch yields Partitioned.
