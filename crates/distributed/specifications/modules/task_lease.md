# Scoped fenced task lease

**ZIP-DISTRIBUTED-TASK-LEASE-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/task_lease.rs`

## Required implementation behavior

Bind owner, node, assignment, exact payload digest, capacity, expiry and monotonic epoch. Admission and result acceptance revalidate live lease.

## Acceptance

**ZIP-DISTRIBUTED-TASK-LEASE-T01.** Cross-node or expired lease cannot promote artifacts.

## Proposed decision port

Compare all identity, manifest and reservation fields to the active owner row, then check current epoch and strict owner expiry. Return the active epoch without extending it.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the lease predicate. Run the full scenario separately against the owning adapter.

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
    fn validate_lease(
        &mut self,
        owner: Id,
        assignment: Id,
        node: Id,
        task: Id,
        epoch: u64,
        capacity: Id,
        payload: Hash,
        expires_ms: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn lease_boundary() {
    let check = |same_node: bool, now: u64, expires: u64| same_node && now < expires;
    assert!(check(true, 1, 2));
    assert!(!check(true, 2, 1));
}
```

## Service fixture

Lease for A offered by B gives LeaseLost. At exact expiry the correct worker gets Expired.
