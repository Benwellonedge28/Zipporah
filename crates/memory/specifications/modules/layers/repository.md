# Pinned repository memory

**ZIP-MEMORY-LAYERS-REPOSITORY-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/repository.rs`

## Required implementation behavior

Bind stable repository ID, revision and evidence, invalidating stale observations according to policy.

## Decision contract

Implement `fn resolve_repo(&mut self, repository: Key, revision: Key, record: &Record) -> Result<bool, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Compare stable repository key before revision. Return false for stale evidence and deny an unrelated repository irrespective of its display name.

## Acceptance

**ZIP-MEMORY-LAYERS-REPOSITORY-T01.** Renamed repo retains stable identity but reused display name does not.

Rename A and keep its pinned revision. Expect true. Assign the old name to B and deny B access.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_resolve_repo() {
    let matches = |id, _name: &str| id == 1;
    assert!(matches(1, "new") && !matches(2, "old"));
}
```
