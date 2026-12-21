# Scope-filtered source retrieval

**ZIP-CONTEXT-RETRIEVAL-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/retrieval.rs`

## Required implementation behavior

Resolve workspace and immutable source before search with bounded query. Filter candidates by authorized scope before ranking or using scores.

## Decision contract

Implement `fn select(&mut self, snapshot: Key, candidates: &[Item], max_items: u64) -> Result<Vec<Item>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Bind query to the pinned workspace snapshot. Require the search adapter to prefilter and verify each returned source again before scoring. Reject stale batches as a unit.

## Acceptance

**ZIP-CONTEXT-RETRIEVAL-T01.** Cross-workspace data never enters the result set.

Return A from W and B from V for workspace W. Only A reaches the scorer. A stale snapshot must yield Stale.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_select() {
    let v = ["W", "V"].into_iter().filter(|s| *s == "W").count();
    assert_eq!(v, 1);
}
```
