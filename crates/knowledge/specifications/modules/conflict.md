# Contradictory fact resolution

**ZIP-KNOWLEDGE-CONFLICT-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/conflict.rs`

## Required implementation behavior

Preserve competing scoped evidence, source quality and reviewed resolution, keeping unknown if unresolved. No automatic overwrite by latest timestamp.

## Decision contract

Implement `fn resolve(&mut self, claims: &[Fact], approval: Option<Key>) -> Result<Vec<Fact>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Group by subject and predicate within the snapshot. Retain each incompatible object and evidence set as disputed until reviewed resolution names an exact input set. Preserve superseded records.

## Acceptance

**ZIP-KNOWLEDGE-CONFLICT-T01.** Conflicting evidence remains visible and does not become one confirmed claim.

Observe A owns X and B exclusively owns X at later time. Expect two disputed claims and zero confirmed owners.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_resolve() {
    let disputed = |a, b| a != b;
    assert!(disputed("A", "B"));
}
```
