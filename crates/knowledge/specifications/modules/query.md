# Scoped graph search

**ZIP-KNOWLEDGE-QUERY-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/query.rs`

## Required implementation behavior

Authorize before matching or scoring, pin read generation and return bounded result plus cursor/partial status.

## Decision contract

Implement `fn matches(&mut self, snapshot: &Snapshot, pattern: Key, cursor: Option<Key>, limit: u64) -> Result<Page, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check cursor binding and scope before scanning. Filter vertices and both edge endpoints before matching, counting or scoring. Page authorized results in key order and mark budget exhaustion.

## Acceptance

**ZIP-KNOWLEDGE-QUERY-T01.** Hidden entity cannot affect visible result counts.

Query two visible and one private entity with limit 2. Require exactly two visible matches and no cursor caused by the hidden entity.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_matches() {
    let count = [true, false, true]
        .into_iter()
        .filter(|x| *x)
        .take(2)
        .count();
    assert_eq!(count, 2);
}
```
