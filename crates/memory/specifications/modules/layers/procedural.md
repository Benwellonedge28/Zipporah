# Reviewed reusable procedure memory

**ZIP-MEMORY-LAYERS-PROCEDURAL-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/procedural.rs`

## Required implementation behavior

Bind procedure revision, applicable policy and test status. Proposals are data; no execution authority comes from stored instructions.

## Decision contract

Implement `fn recipe(&mut self, recipe: Key, revision: Key, policy: Key, test: Option<Key>) -> Result<Observation, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Match revision and policy to a verified test receipt. Label missing or stale tests as proposal. Return data only and never call an executor.

## Acceptance

**ZIP-MEMORY-LAYERS-PROCEDURAL-T01.** Unreviewed recipe does not dispatch an effect.

Supply an untested recipe requesting a write. Expect proposal status and zero dispatches.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_recipe() {
    let reviewed = |test: Option<u64>| test.is_some();
    assert!(!reviewed(None));
}
```
