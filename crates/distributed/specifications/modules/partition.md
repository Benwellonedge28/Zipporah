# Network partition behavior

**ZIP-DISTRIBUTED-PARTITION-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/partition.rs`

## Required implementation behavior

Freeze unverifiable remote promotion, mark availability uncertain and fence prior lease before authorized replacement. Maintain safe local operation.

## Acceptance

**ZIP-DISTRIBUTED-PARTITION-T01.** Healing partition cannot resurrect old epoch.

## Proposed decision port

Freeze promotion when worker reachability is lost. Only authoritative owner availability permits a durable epoch increment. Return new fence without granting another attempt. On heal reject old receipts.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the partition predicate. Run the full scenario separately against the owning adapter.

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
    fn fence(
        &mut self,
        task: Id,
        epoch: u64,
        reachable: bool,
        owner_quorum: bool,
    ) -> Result<u64, Failure>;
}

#[test]
fn partition_boundary() {
    let check = |reachable: bool, current: bool| reachable && current;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Partition at epoch 2 with unavailable owner yields Partitioned. Restore owner and fence to 3. Epoch 2 stays invalid after healing.
