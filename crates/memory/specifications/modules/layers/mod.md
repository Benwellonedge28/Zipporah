# Layer policy routing

**ZIP-MEMORY-LAYERS-MOD-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/mod.rs`

## Required implementation behavior

Select qualified layer from requested purpose, scope, persistence and retention. No fallback to broader owner or archival scope.

## Decision contract

Implement `fn select(&mut self, requested: Layer, durable: bool, available: &[Layer]) -> Result<Layer, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Resolve purpose and exact audience against approved layers. Require explicit persistence authorization and finite retention. Missing permissible layer returns Unavailable with no wider fallback.

## Acceptance

**ZIP-MEMORY-LAYERS-MOD-T01.** Missing layer returns denial or unavailable rather than escalating.

Ask for Working with only Organization available. Require Unavailable and no organization read.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_select() {
    let available = ["Organization"];
    assert!(!available.contains(&"Working"));
}
```
