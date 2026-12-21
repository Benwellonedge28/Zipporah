# Typed graph relationship

**ZIP-KNOWLEDGE-RELATIONSHIP-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/relationship.rs`

## Required implementation behavior

Bind relation kind, source/target IDs, scope, valid version and evidence/confidence. Both endpoints must authorize edge exposure.

## Decision contract

Implement `fn link(&mut self, from: &Node, to: &Node, kind: Key, evidence: &Evidence) -> Result<Edge, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate shared revision and relation constraints. Intersect endpoint and evidence visibility before exposing any link metadata. Preserve the least certain evidence status.

## Acceptance

**ZIP-KNOWLEDGE-RELATIONSHIP-T01.** A private endpoint hides the edge from unauthorized traversal.

Connect public A to private B. An A-only reader sees neither edge nor degree increase.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_link() {
    let visible = |a: bool, b: bool| a && b;
    assert!(!visible(true, false));
}
```
