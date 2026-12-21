# Policy-bound memory replication

**ZIP-MEMORY-SYNCHRONIZATION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/synchronization.rs`

## Required implementation behavior

Sync only authorized record/artifact scope and version, enforce egress and tombstones; reconcile conflicts and quota independently.

## Decision contract

Implement `fn apply(&mut self, replica: Key, incoming: &Record, deletion_floor: u64) -> Result<bool, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check replication grant and destination before transfer. Ignore updates at or below the deletion floor. Require explicit reviewed recreation after deletion and reconcile incompatible concurrent versions.

## Acceptance

**ZIP-MEMORY-SYNCHRONIZATION-T01.** A delayed replica cannot resurrect a tombstoned record.

Deliver generation 4 after tombstone 5. Expect false, unchanged floor and no resurrected posting.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_apply() {
    let apply = |generation| generation > 5;
    assert!(!apply(4));
}
```
