# Hybrid search composition

**ZIP-SEARCH-HYBRID-MOD-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/hybrid/mod.rs`

## Required implementation behavior

Combine qualified lexical and semantic results only for matching scope/source generation. Missing optional capability remains explicit.

## Decision contract

Implement `fn combine(&mut self, left: &Page, right: Option<&Page>) -> Result<Page, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require matching scope, source generation and query before fusion. Mark lexical-only results degraded when semantic is optional and absent. Reject a present but stale channel.

## Acceptance

**ZIP-SEARCH-HYBRID-MOD-T01.** Mismatched generations cannot be fused as current results.

Provide generation 4 lexical and generation 3 semantic. Require StaleIndex. Omit optional semantic and require degraded lexical output.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_combine() {
    let compatible = |l, r| l == r;
    assert!(!compatible(4, 3));
}
```
