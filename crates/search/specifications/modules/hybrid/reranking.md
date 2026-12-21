# Admitted rerank stage

**ZIP-SEARCH-HYBRID-RERANKING-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/hybrid/reranking.rs`

## Required implementation behavior

Rerank bounded authorized candidates with pinned scorer and results. No silent provider escalation on budget/failure.

## Decision contract

Implement `fn rerank(&mut self, scorer: Key, remote: bool, hits: &[Hit]) -> Result<Vec<Hit>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Filter and cap candidates before invoking a pinned scorer. Verify disclosure approval before external use. Require exactly one finite score per admitted identity and preserve deterministic ties.

## Acceptance

**ZIP-SEARCH-HYBRID-RERANKING-T01.** Remote-only scorer unavailable under offline scope.

With offline policy and only a remote scorer return Unavailable and zero transport calls.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_rerank() {
    let invoke = |remote: bool, offline: bool| !(remote && offline);
    assert!(!invoke(true, true));
}
```
