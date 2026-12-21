# Authorized purge and reconciliation

**ZIP-MEMORY-FORGETTING-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/forgetting.rs`

## Required implementation behavior

Authorize exact scope, tombstone eligible records, invalidate indexes/caches and reconcile replicas under policy. Keep durable deletion state and blockers.

## Decision contract

Implement `fn purge(&mut self, ids: &[Key], generation: u64, request: Key) -> Result<u64, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check owner authority and holds. Atomically record tombstones, visibility fence and pending cleanup receipt before deleting projections. Resume cleanup by receipt after failure. Report blockers until every required replica confirms.

## Acceptance

**ZIP-MEMORY-FORGETTING-T01.** Crash halfway cannot restore tombstoned results.

Crash after fencing A but before deleting its posting. Restore and query A. Require no result, then resume the same request without a second fence.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_purge() {
    let disk = (5, true);
    let restored = disk;
    let visible = |posting| posting > restored.0 && !restored.1;
    assert!(!visible(4));
}
```
