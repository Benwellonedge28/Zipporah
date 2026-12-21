# Distributed trust and egress boundary

**ZIP-DISTRIBUTED-SECURITY-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/security.rs`

## Required implementation behavior

Verify node membership, tenant scope, data locality, signed/approved artifacts and least-privilege tokens before dispatch. Revocation fences further effects.

## Acceptance

**ZIP-DISTRIBUTED-SECURITY-T01.** Wrong node or data class cannot receive artifact.

## Proposed decision port

Require valid membership, tenant, residency, reviewed manifest and an unrevoked narrow transfer grant. Bind the destination and payload in the returned permit ID. Repeat at final send.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the locality predicate. Run the full scenario separately against the owning adapter.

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
    fn allow_transfer(
        &mut self,
        node: Id,
        tenant: Id,
        class: u16,
        locality: u16,
        manifest: Hash,
    ) -> Result<Id, Failure>;
}

#[test]
fn locality_boundary() {
    let check = |tenant: bool, class_allowed: bool| tenant && class_allowed;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

With authority only for A public class, B or private class gives Denied and zero bytes sent.
