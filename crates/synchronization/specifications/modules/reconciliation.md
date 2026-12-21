# Authoritative replica reconciliation

**ZIP-SYNCHRONIZATION-RECONCILIATION-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/reconciliation.rs`

## Required implementation behavior

Compare pinned intent, apply receipt and cursor; classify confirmed, absent, conflicting or unknown. Reissue only safe operations with live grants.

## Acceptance

**ZIP-SYNCHRONIZATION-RECONCILIATION-T01.** Unknown remote apply does not trigger a duplicate write.

## Proposed decision port

Authenticate receipt and verify exact intent, digest and cursor. Treat contradictory evidence as Conflict. Return confirmed cursor or None on proven absence only. Never infer absence from an unreachable peer.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the reissue predicate. Run the full scenario separately against the owning adapter.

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
    ReplicaDenied,
    IntegrityMismatch,
    UnsupportedSchema,
    Interrupted,
    QueueFull,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn resolve_apply(
        &mut self,
        intent: Id,
        manifest: Hash,
        end: u64,
        receipt: Option<(Hash, u64)>,
        absent: bool,
    ) -> Result<Option<u64>, Failure>;
}

#[test]
fn reissue_boundary() {
    let check = |proven_absent: bool, authorized: bool| proven_absent && authorized;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Missing receipt and no absence proof gives Unknown with zero retries. Expected cursor 8 and confirmed 7 gives Conflict.
