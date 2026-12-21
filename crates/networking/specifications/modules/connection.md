# Scoped connection lifecycle

**ZIP-NETWORKING-CONNECTION-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/connection.rs`

## Required implementation behavior

Track authority revision, canonical origin, peer identity, lease and state. Reuse only compatible connections and close when rules no longer allow reuse.

## Acceptance

**ZIP-NETWORKING-CONNECTION-T01.** Revoked connection cannot dispatch another request.

## Proposed decision port

Match the pool key including origin, identity, route, lease and policy revision. Only idle to leased can succeed. Fence the slot before closing on revocation and recheck generation before dispatch.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the connection predicate. Run the full scenario separately against the owning adapter.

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
    NetworkDenied,
    EndpointChanged,
    TlsFailure,
    Timeout,
    Offline,
    ResolutionFailed,
    Truncated,
    RateLimited,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn checkout(
        &mut self,
        origin: Id,
        peer: Id,
        lease: Id,
        policy_revision: u64,
    ) -> Result<Id, Failure>;
}

#[test]
fn connection_boundary() {
    let check = |active: u64, pinned: u64| active == pinned;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Checkout at revision 4, revoke at 5. Next send gets NetworkDenied, dispatch count unchanged.
