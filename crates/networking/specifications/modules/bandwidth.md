# Bounded transfer accounting

**ZIP-NETWORKING-BANDWIDTH-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/bandwidth.rs`

## Required implementation behavior

Reserve transfer budget and charge actual bytes under approved limits; distinguish queued, sent and confirmed bytes. Bound retained response buffers.

## Acceptance

**ZIP-NETWORKING-BANDWIDTH-T01.** Two concurrent streams cannot spend the same final byte budget.

## Proposed decision port

In one pool transaction compare checked held plus spent plus requested to capacity. Return reserved bytes. Transfer confirmed sends to spent once, retain ambiguous sends as held until reconciled and release unused credit after teardown.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the bytes predicate. Run the full scenario separately against the owning adapter.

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
    fn reserve(
        &mut self,
        pool: Id,
        requested_bytes: u64,
        held_bytes: u64,
        spent_bytes: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn bytes_boundary() {
    let check =
        |held: u64, requested: u64, cap: u64| held.checked_add(requested).is_some_and(|n| n <= cap);
    assert!(check(1, 2, 3));
    assert!(!check(1, 3, 2));
}
```

## Service fixture

Two streams each request the last 7 bytes. One reserves 7 and one sees Limit. Confirm 4 and release 3, leaving 3 available.
