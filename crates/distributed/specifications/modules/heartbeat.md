# Liveness observations

**ZIP-DISTRIBUTED-HEARTBEAT-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/heartbeat.rs`

## Required implementation behavior

Validate node, epoch, sequence and freshness using qualified time. Bound reporting cadence through configuration. On expiry mark unavailable rather than claiming cleanup.

## Acceptance

**ZIP-DISTRIBUTED-HEARTBEAT-T01.** Lost heartbeat does not release resource reservation.

## Proposed decision port

Validate node and current lease, then require strictly increasing sequence and fresh owner-observed expiry. Record accepted sequence. Mark unavailable on silence and keep reservation separate from liveness.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the heartbeat predicate. Run the full scenario separately against the owning adapter.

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
    fn observe_beat(
        &mut self,
        node: Id,
        epoch: u64,
        sequence: u64,
        expires_ms: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn heartbeat_boundary() {
    let check = |sequence: u64, previous: u64| sequence > previous;
    assert!(check(2, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Beat 12 then 11 yields Stale. Pass expiry with 4 units held and observe all 4 still held.
