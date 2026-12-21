# Synced state boundary

**ZIP-SYNCHRONIZATION-LIB-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/lib.rs`

## Required implementation behavior

Expose manifests, replication and checkpoint ports; inject storage and transport. Offline use requires no background connection.

## Acceptance

**ZIP-SYNCHRONIZATION-LIB-T01.** Loading sync library starts no automatic sharing.

## Proposed decision port

Require both qualified ports to report replication readiness. Merely constructing the facade must not bind a stream or enumerate records.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the sync predicate. Run the full scenario separately against the owning adapter.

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
    fn describe(&mut self, storage_ready: bool, transport_ready: bool) -> Result<bool, Failure>;
}

#[test]
fn sync_boundary() {
    let check = |storage: bool, transport: bool| storage && transport;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Storage only returns false, zero background connections and zero inventory reads.
