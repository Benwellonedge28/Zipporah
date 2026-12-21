# Bounded similarity computation

**ZIP-SEARCH-SEMANTIC-SIMILARITY-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/semantic/similarity.rs`

## Required implementation behavior

Use negotiated metric with compatible vectors, checked finite operations and stable tie-breaker. Report unsupported zero-vector cases per metric.

## Decision contract

Implement `fn cosine(&mut self, a: &Vector, b: &Vector) -> Result<f64, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate identical qualified schemas first. Accumulate dot and squared norms in index order using finite f64 arithmetic. Reject zero norm or any nonfinite intermediate before division.

## Acceptance

**ZIP-SEARCH-SEMANTIC-SIMILARITY-T01.** Undefined relevance never enters results as a plausible score.

Compare [1,0] and [0,1] for zero similarity. Substitute [0,0] and require Invalid with no score.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_cosine() {
    let norm = |v: [f64; 2]| v[0].hypot(v[1]);
    assert_eq!(norm([0., 0.]), 0.);
    assert_eq!(norm([1., 0.]), 1.);
}
```
