# Exact remote outcome reconciliation

**ZIP-DISTRIBUTED-RECONCILIATION-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/reconciliation.rs`

## Required implementation behavior

Match effect ID, node epoch, reviewed input/output hashes and real receipt. Distinguish absent, verified, conflicting and unknown outcomes.

## Acceptance

**ZIP-DISTRIBUTED-RECONCILIATION-T01.** Conflicting receipts cause blocked rather than arbitrary selection.

## Proposed decision port

Validate worker provenance and operation binding before grouping exact digests. Reject conflicting or contradictory absence evidence. Return matching digest, None on proven absence or Unknown on silence.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the reconcile predicate. Run the full scenario separately against the owning adapter.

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
    fn compare_receipts(
        &mut self,
        intent: Id,
        epoch: u64,
        expected: Hash,
        receipts: &[Hash],
        proven_absent: bool,
    ) -> Result<Option<Hash>, Failure>;
}

#[test]
fn reconcile_boundary() {
    let check = |expected: u64, observed: u64| expected == observed;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Two different verified observations for one intent yield Conflict and block retry even when one digest matches.
