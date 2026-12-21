# Changed-content update

**ZIP-SEARCH-INCREMENTAL-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/incremental.rs`

## Required implementation behavior

Diff source revisions, stage updated/deleted records and publish atomically, guard old cursors by generation.

## Decision contract

Implement `fn delta(&mut self, base: &Manifest, changes: &[Document], removed: &[Key]) -> Result<Manifest, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require disjoint unique changes and removals. Delete postings and vectors for old identities before replacement. Stage a new generation and fence prior cursors at promotion.

## Acceptance

**ZIP-SEARCH-INCREMENTAL-T01.** Removed record cannot reappear via stale cursor.

Delete A at generation 8. After promotion require CursorExpired for generation 7 and no A in a fresh query.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_delta() {
    let cursor = |generation| generation == 8;
    assert!(!cursor(7));
}
```
