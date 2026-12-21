# Policy-bound network facade

**ZIP-NETWORKING-LIB-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/lib.rs`

## Required implementation behavior

Expose explicit transport, scoped endpoint and capability types. Import opens no listener, resolver or external connection.

## Acceptance

**ZIP-NETWORKING-LIB-T01.** Construction under offline policy emits no packets or DNS queries.

## Proposed decision port

Intersect configured adapter bits with compiled and qualified bits. Strip external bits offline and publish the remaining descriptor without constructing adapters.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the external predicate. Run the full scenario separately against the owning adapter.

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
    fn describe(&mut self, offline: bool, enabled: u32) -> Result<u32, Failure>;
}

#[test]
fn external_boundary() {
    let check = |online: bool, qualified: bool| online && qualified;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Offline with external bit 1 alone returns mask 0, resolver and listener counters both zero.
