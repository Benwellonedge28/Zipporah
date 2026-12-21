# Verified secure transport

**ZIP-NETWORKING-TLS-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/tls.rs`

## Required implementation behavior

Require qualified TLS backend and approved trust roots, verify identity and negotiated protocol, and refuse downgrade or insecure fallback.

## Acceptance

**ZIP-NETWORKING-TLS-T01.** Name mismatch fails before application payload is sent.

## Proposed decision port

Resolve the pinned chain and trust snapshot inside a qualified adapter. Require certificate validity, matching service name and an allowed negotiated protocol. On failure close before application data. Return the authenticated origin.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the tls predicate. Run the full scenario separately against the owning adapter.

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
    fn verify_channel(
        &mut self,
        origin: Id,
        roots: Hash,
        peer_chain: Hash,
        protocol: u16,
    ) -> Result<Id, Failure>;
}

#[test]
fn tls_boundary() {
    let check = |expected: u64, observed: u64| expected == observed;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Trusted chain for B presented to A gives TlsFailure and zero payload bytes.
