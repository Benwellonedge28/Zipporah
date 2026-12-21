# Dependency graph semantics

**ZIP-KNOWLEDGE-DOMAINS-DEPENDENCIES-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/domains/dependencies.rs`

## Required implementation behavior

Represent resolved package/version and edge type including target/feature condition. Link to manifest/lock evidence.

## Decision contract

Implement `fn package(&mut self, manifest: Key, lock: Option<Key>, target: Key, features: &[Key]) -> Result<Fact, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Sort and deduplicate feature keys. Bind target and manifest to the resolved lock entry and retain dependency class. Missing lock evidence leaves an unresolved candidate.

## Acceptance

**ZIP-KNOWLEDGE-DOMAINS-DEPENDENCIES-T01.** Missing resolution remains candidate rather than confirmed package.

Use package P for target T with features y,x and no resolution. Require candidate P, sorted x,y and zero confirmed versions.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_package() {
    let resolved = |lock: Option<u64>| lock.is_some();
    assert!(!resolved(None));
}
```
