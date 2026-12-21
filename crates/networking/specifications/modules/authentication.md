# Audience-bound peer authentication

**ZIP-NETWORKING-AUTHENTICATION-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/authentication.rs`

## Required implementation behavior

Verify peer identity, issuer, required proof and audience against configured trust. Resolve own credential reference within the admitted adapter only.

## Acceptance

**ZIP-NETWORKING-AUTHENTICATION-T01.** Wrong audience cannot authenticate to a new origin.

## Proposed decision port

Check issuer against the pinned trust revision, validate proof and expiry using the security port, then require exact audience and channel binding before obtaining a scoped credential handle. Return authenticated peer identity only.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the peer predicate. Run the full scenario separately against the owning adapter.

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
    fn bind_peer(
        &mut self,
        peer: Id,
        issuer: Id,
        audience: Id,
        origin: Id,
        proof: Hash,
    ) -> Result<Id, Failure>;
}

#[test]
fn peer_boundary() {
    let check = |audience: u64, origin: u64| audience == origin;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Use a valid A proof on B. Expect NetworkDenied and zero credential resolutions.
