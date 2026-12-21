# Versioned semantic definitions

**ZIP-KNOWLEDGE-ONTOLOGY-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/ontology.rs`

## Required implementation behavior

Define permitted node/edge kinds, domain/range and constraints, distinguishing unknown relation from invalid relation.

## Decision contract

Implement `fn classify(&mut self, relation: Key, from: Domain, to: Domain) -> Result<Status, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Resolve relation direction and allowed endpoint kinds under the pinned ontology. Unknown optional kinds stay candidate. Known but incompatible endpoints yield InvalidRelation.

## Acceptance

**ZIP-KNOWLEDGE-ONTOLOGY-T01.** An undeclared kind cannot acquire confirmed semantics.

Supply undeclared X for two software endpoints. Require Candidate and no confirmed link. Reverse a directed kind with incompatible types and expect InvalidRelation.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_classify() {
    let confirmed = |known: bool, valid: bool| known && valid;
    assert!(!confirmed(false, true));
}
```
