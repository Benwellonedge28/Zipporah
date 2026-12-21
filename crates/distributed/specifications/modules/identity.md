# Worker proof and audience

**ZIP-DISTRIBUTED-IDENTITY-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/identity.rs`

## Required implementation behavior

Verify qualified peer identity, nonce or channel binding, expiry and task-specific audience before using advertised status.

## Acceptance

**ZIP-DISTRIBUTED-IDENTITY-T01.** Another worker cannot reuse a task acceptance proof.

## Proposed decision port

Verify trusted proof over channel, node and task audience plus expiry. Consume the fresh nonce once under the identity fence and return the authenticated node.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the proof predicate. Run the full scenario separately against the owning adapter.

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
    fn authenticate(
        &mut self,
        node: Id,
        task: Id,
        channel: Hash,
        nonce: Id,
        proof: Hash,
    ) -> Result<Id, Failure>;
}

#[test]
fn proof_boundary() {
    let check = |channel: u64, bound: u64| channel == bound;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Proof for node A on B channel gives MembershipDenied. Reuse of an accepted nonce fails.
