# Memory origin and confidence

**ZIP-MEMORY-PROVENANCE-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/provenance.rs`

## Required implementation behavior

Bind observation/summary to immutable evidence and transform versions. Distinguish generated claim from observed fact.

## Decision contract

Implement `fn derive(&mut self, inputs: &[Record], transform: Key, output: Key) -> Result<Observation, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require nonempty verified input references and reject dependency cycles. Bind the transform revision and label the result derived. Self references cannot witness the output.

## Acceptance

**ZIP-MEMORY-PROVENANCE-T01.** Summary cannot certify its own factual provenance.

Offer summary S as its only parent. Expect Invalid. Supply independent A and require derived status.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_derive() {
    let valid = |parent, output| parent != output;
    assert!(!valid("S", "S"));
}
```
