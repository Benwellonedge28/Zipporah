# Authoritative owner orchestration

**ZIP-DISTRIBUTED-COORDINATOR-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/coordinator.rs`

## Required implementation behavior

Maintain durable task ownership, issue/fence attempts, observe receipts and update authoritative state only under exact lease and evidence.

## Acceptance

**ZIP-DISTRIBUTED-COORDINATOR-T01.** Late remote receipt cannot advance a superseded task.

## Proposed decision port

Compare active attempt and worker, verify staged artifact lengths and digests plus required evidence. Commit accepted result and receipt at one owner revision and return that revision. Conflicting second result blocks.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the promote predicate. Run the full scenario separately against the owning adapter.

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
    fn promote(
        &mut self,
        node: Id,
        task: Id,
        epoch: u64,
        result: Hash,
        evidence: Hash,
    ) -> Result<u64, Failure>;
}

#[test]
fn promote_boundary() {
    let check = |epoch: u64, current: u64, verified: bool| epoch == current && verified;
    assert!(check(1, 1, true));
    assert!(!check(1, 2, true));
}
```

## Service fixture

Owner epoch 6 rejects epoch 5 as LeaseLost. Correct epoch with altered digest gives RemoteResultInvalid.
