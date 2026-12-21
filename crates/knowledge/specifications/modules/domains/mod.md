# Ontology extension boundary

**ZIP-KNOWLEDGE-DOMAINS-MOD-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/domains/mod.rs`

## Required implementation behavior

Select qualified domain/version and validate common IDs, scope and evidence. Unsupported domain remains opaque.

## Decision contract

Implement `fn domain(&mut self, kind: Key, version: u16) -> Result<Domain, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Match both domain key and version against the admitted registry before interpreting fields. Unknown optional domains remain opaque. Reject required unsupported semantics.

## Acceptance

**ZIP-KNOWLEDGE-DOMAINS-MOD-T01.** Unknown domain does not map to privileged organization facts.

Load unknown optional domain X at version 9. Expect Opaque and no organizational facts. Mark required and expect Unsupported.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_domain() {
    let known = |kind, version| kind == "software" && version == 1;
    assert!(!known("X", 9));
}
```
