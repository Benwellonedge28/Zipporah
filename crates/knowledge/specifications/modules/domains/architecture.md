# Architecture graph semantics

**ZIP-KNOWLEDGE-DOMAINS-ARCHITECTURE-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/domains/architecture.rs`

## Required implementation behavior

Represent component, dependency, ownership and design decisions with pinned sources. Validate relation direction for dependency edges.

## Decision contract

Implement `fn dependency(&mut self, consumer: &Node, provider: &Node, decision: &Fact) -> Result<Edge, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require component endpoints in the same graph. Direct dependencies from consumer to provider. Keep proposed decisions outside the observed projection until approved for the exact revision.

## Acceptance

**ZIP-KNOWLEDGE-DOMAINS-ARCHITECTURE-T01.** A proposed decision does not replace active graph facts.

With live A to B and proposed B to A expect the original live direction and a separate candidate.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_dependency() {
    let live = |approved: bool| if approved { ("B", "A") } else { ("A", "B") };
    assert_eq!(live(false), ("A", "B"));
}
```
