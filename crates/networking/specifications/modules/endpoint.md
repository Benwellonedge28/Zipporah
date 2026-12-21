# Canonical endpoint validation

**ZIP-NETWORKING-ENDPOINT-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/endpoint.rs`

## Required implementation behavior

Parse scheme, host and port using qualified parser. Reject userinfo, ambiguous hosts, invalid normalization and destinations outside the approved routed scope.

## Acceptance

**ZIP-NETWORKING-ENDPOINT-T01.** Equivalent hosts normalize consistently and prohibited target remains denied.

## Proposed decision port

Use the qualified URL parser once. Require an approved scheme, unambiguous host, no userinfo and an allowed port. Lowercase the ASCII DNS name, canonicalize IP literals, materialize default port and compare the whole origin to routes. Return the canonical origin digest.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the host predicate. Run the full scenario separately against the owning adapter.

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
    fn normalize(&mut self, raw: &str, routes: Hash) -> Result<Hash, Failure>;
}

#[test]
fn host_boundary() {
    let check = |raw: &str, approved: &str| raw.eq_ignore_ascii_case(approved);
    assert!(check("A", "a"));
    assert!(!check("A", "B"));
}
```

## Service fixture

https://A.example and https://a.example:443 match. A userinfo prefix yields Invalid before resolution.
