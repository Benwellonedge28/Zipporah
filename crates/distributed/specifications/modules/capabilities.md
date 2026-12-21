# Qualified remote capability claims

**ZIP-DISTRIBUTED-CAPABILITIES-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/capabilities.rs`

## Required implementation behavior

Match exact protocol, target, platform and isolation capabilities with reviewed evidence. Reject unknown mandatory traits.

## Acceptance

**ZIP-DISTRIBUTED-CAPABILITIES-T01.** Unqualified platform is not assigned work requiring containment.

## Proposed decision port

Require an exact approved platform and protocol version. Check that every required trait is both advertised and independently qualified. Unknown mandatory bits exclude the node.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the traits predicate. Run the full scenario separately against the owning adapter.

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
    fn match_traits(
        &mut self,
        node: Id,
        required: u64,
        advertised: u64,
        qualified: u64,
        platform: Hash,
    ) -> Result<Id, Failure>;
}

#[test]
fn traits_boundary() {
    let check = |required: u64, qualified: u64| required & qualified == required;
    assert!(check(1, 3));
    assert!(!check(1, 2));
}
```

## Service fixture

Required isolation bit 4 advertised but absent from qualified mask gives NoEligibleNode.
