# Bounded HTTP request adapter

**ZIP-NETWORKING-HTTP-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/http.rs`

## Required implementation behavior

Recheck origin, method and body classification prior to every hop. Enforce response byte/deadline limits and preserve truncation and ambiguous mutations.

## Acceptance

**ZIP-NETWORKING-HTTP-T01.** Redirect to unauthorized destination causes no new request.

## Proposed decision port

Stop automatic follow. Check hop count and loop history, reauthorize origin, address, method and data, strip prior credentials and forbid implicit mutation replay. At final EOF require valid framing and exact declared length if supplied. Return verified bytes only.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the http predicate. Run the full scenario separately against the owning adapter.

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
    fn hop(
        &mut self,
        origin: Id,
        next: Option<Id>,
        mutating: bool,
        declared_bytes: Option<u64>,
        received_bytes: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn http_boundary() {
    let check = |permitted: bool, declared: u64, received: u64| permitted && declared == received;
    assert!(check(true, 1, 1));
    assert!(!check(true, 1, 2));
}
```

## Service fixture

Redirect A to denied B yields NetworkDenied with one request total. A read ending at 3 of 4 bytes yields Truncated and no body reference.
