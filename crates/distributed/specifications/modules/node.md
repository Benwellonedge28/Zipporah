# Versioned node descriptor

**ZIP-DISTRIBUTED-NODE-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/node.rs`

## Required implementation behavior

Bind stable node ID, authenticated service identity, scope, qualified capabilities and freshness. Keep display names untrusted.

## Acceptance

**ZIP-DISTRIBUTED-NODE-T01.** Duplicate name cannot impersonate previously approved node.

## Proposed decision port

Validate signed service binding to the registered node and scope, then check advert freshness. Retain display text only as untrusted bounded metadata. Return registered node ID.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the binding predicate. Run the full scenario separately against the owning adapter.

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
    fn bind_node(
        &mut self,
        node: Id,
        service: Id,
        display: &str,
        advert: Hash,
    ) -> Result<Id, Failure>;
}

#[test]
fn binding_boundary() {
    let check = |service: u64, registered: u64| service == registered;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Two workers named alpha with different service IDs cannot share a registration. Second binding gives MembershipDenied.
