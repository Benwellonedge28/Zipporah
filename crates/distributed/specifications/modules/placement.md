# Authorized node selection

**ZIP-DISTRIBUTED-PLACEMENT-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/placement.rs`

## Required implementation behavior

Filter identity, locality, classification, policy, compatibility and available capacity before deterministic scoring.

## Acceptance

**ZIP-DISTRIBUTED-PLACEMENT-T01.** Faster but unapproved node is excluded.

## Proposed decision port

Build eligibility from authenticated identity, classification, locality, policy and compatible runtime. From eligible tuples of node, eligibility and free bytes, require sufficient capacity, prefer greatest remaining bytes then least node ID. Revalidate before reserving.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the placement predicate. Run the full scenario separately against the owning adapter.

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
    fn choose(
        &mut self,
        candidates: &[(Id, bool, u64)],
        required_bytes: u64,
    ) -> Result<Id, Failure>;
}

#[test]
fn placement_boundary() {
    let check = |eligible: bool, bytes: u64, demand: u64| eligible && bytes >= demand;
    assert!(check(true, 2, 1));
    assert!(!check(true, 1, 2));
}
```

## Service fixture

A denied with 20 bytes and B admitted with 8 for demand 7 selects B. Demand 9 gives NoEligibleNode.
