# Exact fact evidence

**ZIP-KNOWLEDGE-PROVENANCE-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/provenance.rs`

## Required implementation behavior

Store immutable source path/span or object digest, extraction rule version and confidence. Surface missing or stale sources distinctly.

## Decision contract

Implement `fn verify(&mut self, evidence: &Evidence, source: &[u8], current: Key) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check revision and extraction rule before range bounds and digest. A missing object yields Incomplete. A present but rewritten revision yields Stale and cannot certify an active fact.

## Acceptance

**ZIP-KNOWLEDGE-PROVENANCE-T01.** Rewritten file invalidates old qualified fact.

Replace revision A by B with the same byte length. Require Stale for an A witness and no confirmed result.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_verify() {
    let current = |pinned, active| pinned == active;
    assert!(!current("A", "B"));
}
```
