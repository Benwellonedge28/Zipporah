# Effective monotonic deadline

**ZIP-NETWORKING-TIMEOUT-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/timeout.rs`

## Required implementation behavior

Take the earliest operation, configured networking deadline and lease deadline. Budget DNS, connect, handshake, body and flush together.

## Acceptance

**ZIP-NETWORKING-TIMEOUT-T01.** A sequence of successful phases cannot extend the original deadline.

## Proposed decision port

Compute checked start plus configured duration then take the minimum with absolute caller and lease cutoffs. Store once and fail when the common monotonic clock reaches it. Never restart on phase transition.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the deadline predicate. Run the full scenario separately against the owning adapter.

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
    fn cutoff(
        &mut self,
        start_ms: u64,
        configured_ms: u64,
        caller_ms: u64,
        lease_ms: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn deadline_boundary() {
    let check = |now: u64, cutoff: u64| now < cutoff;
    assert!(check(1, 2));
    assert!(!check(2, 1));
}
```

## Service fixture

Start 10 plus 12, caller 30 and lease 20 gives 20. After DNS at 17 only 3 ms remain. At 20 return Timeout.
