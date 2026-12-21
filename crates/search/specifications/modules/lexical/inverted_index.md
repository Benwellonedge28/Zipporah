# Scoped posting generation

**ZIP-SEARCH-LEXICAL-INVERTED-INDEX-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/lexical/inverted_index.rs`

## Required implementation behavior

Index term and positional records keyed by authorized dataset and snapshot. Rebuild or invalidate affected postings after changes.

## Decision contract

Implement `fn postings(&mut self, document: Key, tokens: &[Token]) -> Result<Vec<Posting>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Group tokens by normalized bytes in the scoped generation. Sort distinct positions by original byte offset. Remove every old posting for a changed document before inserting new ones.

## Acceptance

**ZIP-SEARCH-LEXICAL-INVERTED-INDEX-T01.** Deleted record is missing from new generation and retained only per policy.

Index a twice in A, delete A then rebuild. Require two initial positions and no A postings in the new generation.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_postings() {
    let mut postings = vec![("A", 0), ("A", 2)];
    postings.retain(|p| p.0 != "A");
    assert!(postings.is_empty());
}
```
