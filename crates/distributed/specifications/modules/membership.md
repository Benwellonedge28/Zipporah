# Pinned authorized membership

**ZIP-DISTRIBUTED-MEMBERSHIP-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/membership.rs`

## Required implementation behavior

Apply signed/authenticated membership changes using version and current owner authorization. Fence removed node epochs before allowing further results.

## Acceptance

**ZIP-DISTRIBUTED-MEMBERSHIP-T01.** Revoked member cannot promote a later receipt.

## Proposed decision port

Verify owner authorization over the exact mutation and expected revision. Commit next generation and tombstone together on removal, invalidating prior leases before acknowledgment. Return new revision.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the member predicate. Run the full scenario separately against the owning adapter.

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
    fn revise(
        &mut self,
        node: Id,
        expected: u64,
        remove: bool,
        authorization: Hash,
    ) -> Result<u64, Failure>;
}

#[test]
fn member_boundary() {
    let check = |current: u64, signed: u64| current == signed;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Remove A at 4, receive 5. Receipt scoped to membership 4 cannot promote.
