# Pre-ranking filter enforcement

**ZIP-SEARCH-FILTERS-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/filters.rs`

## Required implementation behavior

Apply path/class/scope/retention filters before ranking, cache and snippets. Reject unknown required filter.

## Decision contract

Implement `fn eligible(&mut self, document: &Document, filter: &Filter) -> Result<bool, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate required predicates upfront. Intersect visibility, retention, normalized path and classification before any statistic or snippet is computed. Drop hidden candidates without recording their IDs.

## Acceptance

**ZIP-SEARCH-FILTERS-T01.** Hidden private document cannot influence top-k or returned metadata.

Add a private top-scoring document to a one-hit query. Require unchanged hit, score and continuation. Unknown required filter yields UnsupportedQuery.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_eligible() {
    let hits = [(1, true), (9, false)];
    assert_eq!(hits.iter().filter(|x| x.1).map(|x| x.0).max(), Some(1));
}
```
