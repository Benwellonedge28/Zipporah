# Deterministic ranked result fusion

**ZIP-SEARCH-HYBRID-FUSION-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/hybrid/fusion.rs`

## Required implementation behavior

Apply reviewed fusion algorithm/version to admitted channels, dedupe by scoped identity and retain rationale. Use stable ranking ties.

## Decision contract

Implement `fn fuse(&mut self, lexical: &[Hit], semantic: &[Hit], limit: u64) -> Result<Vec<Hit>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Within matching generation and scope sort each channel by score descending then stable key. Deduplicate per channel. Sum floor(1000000 / (60 + one-based rank)) per document with checked arithmetic. Sort totals descending then source and span ascending.

## Acceptance

**ZIP-SEARCH-HYBRID-FUSION-T01.** Source return order does not alter tied final ranking.

Use lexical A,B and semantic B,A with reversed scores. Require equal totals and A first regardless of arrival order.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_fuse() {
    let score = |a, b| 1000000 / (60 + a) + 1000000 / (60 + b);
    assert_eq!(score(1, 2), score(2, 1));
}
```
