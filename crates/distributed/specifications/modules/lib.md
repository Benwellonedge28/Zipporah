# Distributed execution facade

**ZIP-DISTRIBUTED-LIB-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/lib.rs`

## Required implementation behavior

Expose node, task lease and coordinator ports. Remote execution remains opt-in and no discovery happens on import.

## Acceptance

**ZIP-DISTRIBUTED-LIB-T01.** Local consumers run without network initialization.

## Proposed decision port

Expose remote eligibility only if both predicates hold. Return a descriptor without binding transports or enumerating workers.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the mesh predicate. Run the full scenario separately against the owning adapter.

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
    fn describe(&mut self, opt_in: bool, qualified: bool) -> Result<bool, Failure>;
}

#[test]
fn mesh_boundary() {
    let check = |opted: bool, qualified: bool| opted && qualified;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

With opt-in false and qualified true return false, zero network initializations.
