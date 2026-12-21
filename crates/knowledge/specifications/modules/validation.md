# Graph invariants and qualification

**ZIP-KNOWLEDGE-VALIDATION-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/validation.rs`

## Required implementation behavior

Check endpoint existence/type, scope, version, provenance and allowed relation semantics. Preserve rejected observations separately.

## Decision contract

Implement `fn validate(&mut self, snapshot: &Snapshot) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Build a unique node map before checking edge endpoints, domain rules and evidence. Quarantine invalid observations separately. Reject any proposed active graph with dangling references.

## Acceptance

**ZIP-KNOWLEDGE-VALIDATION-T01.** Orphan edge blocks activation.

Use only node A and an edge A to missing B. Expect InvalidRelation and unchanged active revision.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_validate() {
    let nodes = ["A"];
    assert!(!["A", "B"].iter().all(|k| nodes.contains(k)));
}
```
