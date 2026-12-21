# Reviewed memory consolidation

**ZIP-MEMORY-CONSOLIDATION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/consolidation.rs`

## Required implementation behavior

Merge only compatible scope, evidence and retention; store derivation with no loss of mandatory citations or history.

## Decision contract

Implement `fn merge(&mut self, records: &[Record], transform: Key) -> Result<Vec<Record>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Partition by exact audience, retention and evidence class. Preserve conflicting claims separately. A derived view retains ordered parents and the earliest expiry.

## Acceptance

**ZIP-MEMORY-CONSOLIDATION-T01.** Conflicting claims remain separately visible pending review.

Use opposite assertions on A and a duplicate supporting one. Expect two distinct claims with all evidence links.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_merge() {
    let mut claims = vec![false, true, true];
    claims.dedup();
    assert_eq!(claims, [false, true]);
}
```
