# Bounded inferred edge generation

**ZIP-KNOWLEDGE-INFERENCE-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/inference.rs`

## Required implementation behavior

Apply qualified versioned rules to scoped snapshots with finite traversal and label derived edges with premises. Do not override observed facts.

## Decision contract

Implement `fn derive(&mut self, rule: Key, premises: &[Fact], max_steps: u64) -> Result<Vec<Fact>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require all premises visible and current. Apply a pinned rule in key order with visited-set and step accounting. Retain premise IDs on every derived result and invalidate on premise removal.

## Acceptance

**ZIP-KNOWLEDGE-INFERENCE-T01.** Derived edge loses qualification when source premise is invalidated.

Derive A to C via A to B and B to C. Retract B to C. Expect no qualified A to C after reindex.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_derive() {
    let derive = |ab: bool, bc: bool| ab && bc;
    assert!(derive(true, true) && !derive(true, false));
}
```
