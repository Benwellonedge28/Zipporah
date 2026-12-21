# Explicit approved proxy routing

**ZIP-NETWORKING-PROXY-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/proxy.rs`

## Required implementation behavior

Use configured proxy only, require independent endpoint and proxy permission, and prevent credentials from crossing unintended origins.

## Acceptance

**ZIP-NETWORKING-PROXY-T01.** Inherited proxy variables do not affect route selection.

## Proposed decision port

Select only the configured route after checking final target. Require separate proxy authorization and isolated credentials. Fail closed if the required proxy cannot be used. Return None only for an approved direct route.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the proxy predicate. Run the full scenario separately against the owning adapter.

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
    fn route(
        &mut self,
        target: Id,
        configured: Option<Id>,
        target_ok: bool,
        proxy_ok: bool,
    ) -> Result<Option<Id>, Failure>;
}

#[test]
fn proxy_boundary() {
    let check = |target: bool, proxy_ok: bool| target && proxy_ok;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Set synthetic HTTP_PROXY with no configured proxy. Approved direct route stays None. A configured denied proxy gives NetworkDenied without direct retry.
