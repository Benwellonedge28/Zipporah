# Bounded network retry policy

**ZIP-NETWORKING-RETRY-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/retry.rs`

## Required implementation behavior

Retry only qualified safe reads or proven-absent idempotent writes. Respect configured attempts, server delay and remaining deadline.

## Acceptance

**ZIP-NETWORKING-RETRY-T01.** HTTP timeout after write dispatch routes to reconciliation.

## Proposed decision port

For writes require proven absence and a stable idempotency key before a retry. Otherwise return Unknown on ambiguous dispatch. Require remaining attempts and fit the larger delay strictly inside residual time. Recheck scope after waiting.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the retry predicate. Run the full scenario separately against the owning adapter.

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
    fn next_delay(
        &mut self,
        safe_read: bool,
        absent: bool,
        idempotent: bool,
        remaining: u32,
        backoff_ms: u64,
        server_ms: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn retry_boundary() {
    let check = |read: bool, absent: bool, stable: bool| read || (absent && stable);
    assert!(check(true, true, false));
    assert!(!check(false, true, false));
}
```

## Service fixture

Ambiguous POST with two attempts left gives Unknown. A safe read with 5 ms left and server delay 5 gives Timeout.
