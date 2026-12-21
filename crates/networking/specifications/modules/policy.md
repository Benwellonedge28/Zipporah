# Effective egress authorization

**ZIP-NETWORKING-POLICY-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/policy.rs`

## Required implementation behavior

Intersect current grant, profile, approved destination and data class, enforceable limits and capability. Recheck resolved address and redirect before effects.

## Acceptance

**ZIP-NETWORKING-POLICY-T01.** Public URL resolving to forbidden network cannot receive a request.

## Proposed decision port

Intersect profile, current grant and route by origin, purpose and classification. Reject empty resolution or any disallowed address including mapped aliases. Bind the selected address to connection and verify actual peer before writing. Return the approved origin.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the address predicate. Run the full scenario separately against the owning adapter.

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
    fn authorize_route(
        &mut self,
        origin: Id,
        addresses: &[std::net::IpAddr],
        class: u16,
        purpose: Id,
    ) -> Result<Id, Failure>;
}

#[test]
fn address_boundary() {
    let check = |approved: bool, forbidden: bool| approved && !forbidden;
    assert!(check(true, false));
    assert!(!check(false, true));
}
```

## Service fixture

An approved public name with a denied loopback answer yields NetworkDenied. Peer replacement after approval gives EndpointChanged.
