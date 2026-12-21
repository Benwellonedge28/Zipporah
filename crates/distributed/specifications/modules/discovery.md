# Opt-in discovery input

**ZIP-DISTRIBUTED-DISCOVERY-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/discovery.rs`

## Required implementation behavior

Collect approved candidate advertisements under explicit network scope and bounds, then authenticate by separate membership rules.

## Acceptance

**ZIP-DISTRIBUTED-DISCOVERY-T01.** Observed node is not automatically eligible.

## Proposed decision port

Check authorized discovery source and response bound before verifying format and freshness. Deduplicate advert digests in source order. Count candidates separately from admitted members.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the enroll predicate. Run the full scenario separately against the owning adapter.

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
    fn observe(&mut self, source: Id, adverts: &[Hash], ceiling: u32) -> Result<u32, Failure>;
}

#[test]
fn enroll_boundary() {
    let check = |discovered: bool, authenticated: bool| discovered && authenticated;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Observe the same unregistered advert twice with cap 2. Count 1 and zero eligible members.
