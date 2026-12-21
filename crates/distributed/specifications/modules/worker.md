# Contained single task attempt

**ZIP-DISTRIBUTED-WORKER-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/worker.rs`

## Required implementation behavior

Verify owner, exact plan, lease and attempt epoch before spawn; capture actual output and teardown state. Never self-promote results.

## Acceptance

**ZIP-DISTRIBUTED-WORKER-T01.** Expired worker cannot write authoritative owner state.

## Proposed decision port

Verify lease and plan against owner before supervised spawn. Stop admission on expiry and capture output and teardown evidence locally. Return the result manifest for owner review only.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the worker predicate. Run the full scenario separately against the owning adapter.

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
    fn run_attempt(
        &mut self,
        owner: Id,
        task: Id,
        epoch: u64,
        plan: Hash,
        expires_ms: u64,
    ) -> Result<Hash, Failure>;
}

#[test]
fn worker_boundary() {
    let check = |now: u64, expires: u64| now < expires;
    assert!(check(1, 2));
    assert!(!check(2, 1));
}
```

## Service fixture

Attempt at expiry gives Expired with zero starts. Expiry during execution fences publication even if exit succeeds.
