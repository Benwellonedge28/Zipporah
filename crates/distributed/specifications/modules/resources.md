# Node-local capacity budgets

**ZIP-DISTRIBUTED-RESOURCES-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/resources.rs`

## Required implementation behavior

Pin capacity revision and admissible units per node, enforce separate finite leases and note unknown bounds. Do not aggregate unrelated pools by default.

## Acceptance

**ZIP-DISTRIBUTED-RESOURCES-T01.** Advertised total differs from enforceable capacity and latter limits placement.

## Proposed decision port

Within one node capacity revision subtract prior reservations from the smaller known limit. Reject unknown enforcement and overcommit. Reserve each dimension atomically and return reserved bytes.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the capacity predicate. Run the full scenario separately against the owning adapter.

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
    fn reserve(
        &mut self,
        node: Id,
        revision: u64,
        advertised_bytes: u64,
        enforceable_bytes: Option<u64>,
        demand_bytes: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn capacity_boundary() {
    let check =
        |advertised: u64, enforceable: u64, demand: u64| demand <= advertised.min(enforceable);
    assert!(check(2, 3, 1));
    assert!(!check(1, 2, 3));
}
```

## Service fixture

Advertise 16 bytes with 8 enforceable. Demand 9 gives CapacityExceeded even if another node has 1 free.
