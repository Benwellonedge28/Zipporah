# Transactional graph durability

**ZIP-KNOWLEDGE-PERSISTENCE-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/persistence.rs`

## Required implementation behavior

Write nodes/edges, evidence and generation metadata together, verify snapshot refs and reconcile crash. Prune only under approved retention.

## Decision contract

Implement `fn commit(&mut self, expected: u64, staged: &Snapshot, receipt: Key) -> Result<u64, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Verify all objects and evidence durably present before atomically recording root, generation and receipt. Recover by receipt lookup before retry and discard unreachable staging only after readers release it.

## Acceptance

**ZIP-KNOWLEDGE-PERSISTENCE-T01.** Failed publish leaves no dangling active edge.

Lose the final object before publish. Require Corrupt and the prior root. Drop acknowledgement after publish and recover exactly one new generation.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_commit() {
    let root = |complete: bool| if complete { 5 } else { 4 };
    assert_eq!(root(false), 4);
}
```
