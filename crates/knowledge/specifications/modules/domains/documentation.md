# Documentation knowledge links

**ZIP-KNOWLEDGE-DOMAINS-DOCUMENTATION-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/domains/documentation.rs`

## Required implementation behavior

Represent approved documents, requirements, tests and source refs with stable IDs and evidence scope.

## Decision contract

Implement `fn cite(&mut self, document: &Node, requirement: Key, witness: Option<&Evidence>) -> Result<Fact, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check approved revision, stable requirement identity and witness span. A missing or mismatched witness becomes an unverified finding. Only an exact verified reference supports the relation.

## Acceptance

**ZIP-KNOWLEDGE-DOMAINS-DOCUMENTATION-T01.** Broken citation produced as finding, not a confirmed fact.

Use approved doc D with witness beyond EOF. Require one finding and zero confirmed links.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_cite() {
    assert!("abc".get(2..5).is_none());
}
```
