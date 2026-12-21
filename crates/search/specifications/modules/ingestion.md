# Scoped incremental ingestion

**ZIP-SEARCH-INGESTION-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/ingestion.rs`

## Required implementation behavior

Authorize source before tokenization/embedding, validate revision, bound resources and stage deterministic changes.

## Decision contract

Implement `fn ingest(&mut self, snapshot: Key, documents: &[Document]) -> Result<Manifest, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Authorize source bytes first, sort by stable ID, check extractor and revision then reserve each shard. Seal only after every admitted document has a verified outcome.

## Acceptance

**ZIP-SEARCH-INGESTION-T01.** Partial ingestion never becomes complete active index.

Cancel after the first of two required documents. Expect Cancelled and no promotable root.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_ingest() {
    let sealed = |count| count == 2;
    assert!(!sealed(1));
}
```
