# Semantic pipeline boundary

**ZIP-SEARCH-SEMANTIC-MOD-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/semantic/mod.rs`

## Required implementation behavior

Resolve versioned embedding, vector and similarity components. Respect allowed egress and budget before generating vectors.

## Decision contract

Implement `fn provider(&mut self, model: Key, local: bool, remote_allowed: bool) -> Result<Key, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Resolve an admitted local embedding provider first. If absent, require live egress and destination permission before invoking a remote provider. Signal Unavailable to optional hybrid fallback.

## Acceptance

**ZIP-SEARCH-SEMANTIC-MOD-T01.** Missing local model cannot trigger unapproved external embedding.

No local model and offline policy must return Unavailable and zero remote submissions.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_provider() {
    let available = |local: bool, egress: bool| local || egress;
    assert!(!available(false, false));
}
```
