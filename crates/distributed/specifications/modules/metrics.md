# Bounded cluster telemetry

**ZIP-DISTRIBUTED-METRICS-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/metrics.rs`

## Required implementation behavior

Export counters, admitted/observed resource and partition state under scoped redaction and bounded dimensions. Audit receipts stay authoritative.

## Acceptance

**ZIP-DISTRIBUTED-METRICS-T01.** Worker payload and credentials never appear in metric labels.

## Proposed decision port

Map only registered bounded categories. Accumulate checked increments per category. Suppress unknown dimensions and keep credentials, worker names, task IDs and payloads outside labels. Telemetry cannot acknowledge work.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the counter predicate. Run the full scenario separately against the owning adapter.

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
    NoEligibleNode,
    LeaseLost,
    RemoteResultInvalid,
    Partitioned,
    MembershipDenied,
    CapacityExceeded,
    Expired,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn count(&mut self, category: u16, previous: u64, delta: u64) -> Result<u64, Failure>;
}

#[test]
fn counter_boundary() {
    let check = |previous: u64, delta: u64| previous.checked_add(delta).is_some();
    assert!(check(1, 2));
    assert!(!check(1, u64::MAX));
}
```

## Service fixture

Registered count 3 plus 2 gives 5. An unknown label gives Invalid without emitting a sample or changing receipts.
