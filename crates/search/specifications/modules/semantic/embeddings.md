# Versioned embedding ingestion

**ZIP-SEARCH-SEMANTIC-EMBEDDINGS-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/semantic/embeddings.rs`

## Required implementation behavior

Bind source digest, model/tokenizer version, vector dimensions and authority. Validate shape and finite values before indexing.

## Decision contract

Implement `fn embed(&mut self, source: &Document, model: Key, tokenizer: Key, values: &[f32]) -> Result<Vector, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Authorize the source before invoking inference. Validate the exact approved model and tokenizer, source digest, dimension and every finite coordinate before sealing the vector.

## Acceptance

**ZIP-SEARCH-SEMANTIC-EMBEDDINGS-T01.** NaN, dimension mismatch and unauthorized source denied.

For dimension 2 reject [1,NaN] and [1]. With unauthorized source reject before inference even for [1,2].

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_embed() {
    let valid = |v: &[f32]| v.len() == 2 && v.iter().all(|x| x.is_finite());
    assert!(!valid(&[1., f32::NAN]) && !valid(&[1.]));
}
```
