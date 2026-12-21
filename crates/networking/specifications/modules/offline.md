# Offline policy enforcement

**ZIP-NETWORKING-OFFLINE-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/offline.rs`

## Required implementation behavior

Before resolver, or adapter startup, deny all external network actions if offline. Keep separately allowed local transport explicit.

## Acceptance

**ZIP-NETWORKING-OFFLINE-T01.** Synthetic offline request executes no DNS or outbound connect.

## Proposed decision port

Gate before resolver construction. External work while offline returns Offline even on a cache hit. Require independent explicit permission for local channels and recheck policy before handing off.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the dns predicate. Run the full scenario separately against the owning adapter.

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
    fn preflight(
        &mut self,
        offline: bool,
        external: bool,
        local_permit: bool,
    ) -> Result<(), Failure>;
}

#[test]
fn dns_boundary() {
    let check = |offline: bool, external: bool| !(offline && external);
    assert!(check(true, false));
    assert!(!check(true, true));
}
```

## Service fixture

External offline with a cached address gives Offline, zero lookups and zero connects. Local without permission gives NetworkDenied.
