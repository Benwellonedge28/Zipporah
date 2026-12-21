# Verified resumable artifact exchange

**ZIP-DISTRIBUTED-ARTIFACT-TRANSFER-001 · v1.0 · Owner:** Distributed maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/distributed/src/artifact_transfer.rs`

## Required implementation behavior

Require exact digest, lengths, allowed class/destination and admitted bytes, stage chunks and verify completion before activation.

## Acceptance

**ZIP-DISTRIBUTED-ARTIFACT-TRANSFER-T01.** Interrupted resume cannot partially promote artifact.

## Proposed decision port

Authorize class and destination. Check exact next offset, end and chunk digest before staging. Return verified prefix length. Promote only after complete length and full digest validation.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the transfer predicate. Run the full scenario separately against the owning adapter.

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
    fn stage_part(
        &mut self,
        artifact: Hash,
        offset_bytes: u64,
        total_bytes: u64,
        part: &[u8],
        part_hash: Hash,
    ) -> Result<u64, Failure>;
}

#[test]
fn transfer_boundary() {
    let check = |complete: bool, digest_ok: bool| complete && digest_ok;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Interrupt at byte 4 of 8. Resume from 4 with matching digest. Wrong tail yields RemoteResultInvalid and no visible artifact.
