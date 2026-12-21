# Scoped vector index

**ZIP-SEARCH-SEMANTIC-INDEX-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/semantic/index.rs`

## Required implementation behavior

Separate model/dimension/scope generations, check access before candidate collection and report approximation parameters/truncation.

## Decision contract

Implement `fn neighbors(&mut self, manifest: &Manifest, query: &Vector, vectors: &[Vector], limit: u64) -> Result<Page, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Choose one scope, generation, model, dimension and metric partition before scanning. Use exact bounded scan in this profile and indicate any incomplete scan. Never pool incompatible candidates.

## Acceptance

**ZIP-SEARCH-SEMANTIC-INDEX-T01.** Incompatible embedding schemas never share a candidate set.

Supply a dimension 2 query with only dimension 3 stored. Require Incompatible with zero comparisons.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_neighbors() {
    let compare = |query, stored| query == stored;
    assert!(!compare(2, 3));
}
```
