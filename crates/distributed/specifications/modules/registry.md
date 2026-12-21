# Active node registry

**ZIP-DISTRIBUTED-REGISTRY-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/registry.rs`

## Required implementation behavior

Index stable IDs and latest authenticated generations; reject stale or conflicting adverts. Preserve unavailable status for unqualified capabilities.

## Acceptance

**ZIP-DISTRIBUTED-REGISTRY-T01.** Older advertisement cannot revive removed capability.

## Proposed decision port

Compare authenticated generation with latest entry including removal tombstones. Reject lower generations and equal generations with different bytes. An exact replay returns current generation without refreshing expiry.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the advert predicate. Run the full scenario separately against the owning adapter.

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
    fn install_advert(&mut self, node: Id, generation: u64, advert: Hash) -> Result<u64, Failure>;
}

#[test]
fn advert_boundary() {
    let check = |offered: u64, stored: u64| offered > stored;
    assert!(check(2, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

After generation 8 removes GPU, replay generation 7 advertising GPU. Expect Stale and unchanged capabilities.
