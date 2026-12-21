# Vector representation gate

**ZIP-SEARCH-SEMANTIC-VECTOR-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/semantic/vector.rs`

## Required implementation behavior

Validate qualified dimension, finite components and metric preconditions. No coercion between incompatible representations.

## Decision contract

Implement `fn validate_vector(&mut self, dimension: u32, coordinates: &[f32]) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require positive admitted dimension and exact coordinate count before touching elements. Check finite values and metric preconditions without padding or reshaping.

## Acceptance

**ZIP-SEARCH-SEMANTIC-VECTOR-T01.** Mismatched dimension rejects before matrix computation.

Pass three values for dimension 2. Require Incompatible before any matrix operation.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_validate_vector() {
    let valid = |dimension, v: &[f32]| dimension == v.len();
    assert!(!valid(2, &[1., 2., 3.]));
}
```
