# Qualified transport dispatch

**ZIP-NETWORKING-TRANSPORT-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/transport.rs`

## Required implementation behavior

Choose adapter by approved scheme, negotiated capabilities and exact endpoint policy. Bind admitted bytes, time and connection scope before opening.

## Acceptance

**ZIP-NETWORKING-TRANSPORT-T01.** Unsupported transport cannot fall back to an unapproved scheme.

## Proposed decision port

Resolve one configured scheme mapping. Require every required feature in both bitsets and a qualified route with capacity. Return the selected adapter tag. Unsupported mappings never trigger alternate transport probes.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the scheme predicate. Run the full scenario separately against the owning adapter.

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
    fn select(
        &mut self,
        scheme: u16,
        permitted: u32,
        negotiated: u32,
        required: u32,
    ) -> Result<u16, Failure>;
}

#[test]
fn scheme_boundary() {
    let check = |needed: u64, negotiated: u64| needed & negotiated == needed;
    assert!(check(1, 3));
    assert!(!check(1, 2));
}
```

## Service fixture

Require mask 3 with negotiated mask 1. Expect Unsupported with zero opens even if another scheme supports 3.
