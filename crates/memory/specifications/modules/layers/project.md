# Project-scoped memory

**ZIP-MEMORY-LAYERS-PROJECT-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/project.rs`

## Required implementation behavior

Pin project ID, actor and current membership, apply explicit approved retention and quota.

## Decision contract

Implement `fn admit_project(&mut self, project: Key, membership: Key, bytes: u64) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require actor and exact project membership, then check retention and reserve bytes under that project ledger. Recheck epoch before activation.

## Acceptance

**ZIP-MEMORY-LAYERS-PROJECT-T01.** Sibling project cannot read record despite reusing model.

Use a model shared across projects A and B to read A under B. Expect ScopeDenied and no quota debit.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_admit_project() {
    let permitted = |owner, project| owner == project;
    assert!(!permitted("A", "B"));
}
```
