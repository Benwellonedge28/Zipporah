# Transport failure vocabulary

**ZIP-NETWORKING-ERROR-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/error.rs`

## Required implementation behavior

Separate denied destination, offline, resolution, TLS, timeout, response truncation, rate limit and unknown effect. Redact credentials and unsafe destinations.

## Acceptance

**ZIP-NETWORKING-ERROR-T01.** Lost mutation response remains unknown, never assumed absent.

## Proposed decision port

For a dispatched mutation without definitive evidence select Unknown before classifying the observed transport fault. Otherwise return the observed code. Suppress raw request and destination fields.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the unknown predicate. Run the full scenario separately against the owning adapter.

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
    fn classify(
        &mut self,
        observed: Failure,
        mutating: bool,
        dispatched: bool,
        definitive: bool,
    ) -> Result<Failure, Failure>;
}

#[test]
fn unknown_boundary() {
    let check = |mutating: bool, sent: bool, confirmed: bool| mutating && sent && !confirmed;
    assert!(check(true, true, false));
    assert!(!check(true, false, true));
}
```

## Service fixture

POST sent then Timeout without receipt gives Unknown. An offline preflight stays Offline.
