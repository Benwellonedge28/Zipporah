# Tenant cache and index isolation

**ZIP-MEMORY-ISOLATION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/isolation.rs`

## Required implementation behavior

Key storage, snapshots, caches and access by exact scope; filter before dedupe or ranking. Apply policy to exports too.

## Decision contract

Implement `fn partition(&mut self, scope: &Scope, layer: Layer, digest: Key) -> Result<Key, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Compare full actor and namespace bindings before cache probes. Include workspace, layer, stable owner, epoch and content digest in the partition key. Apply the same check to exports.

## Acceptance

**ZIP-MEMORY-ISOLATION-T01.** Matching digest across tenants does not leak a shared cache hit.

Prime cache in tenant A. Query identical bytes from B. Expect no A hit and no shared hit counter.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_partition() {
    let cache = |tenant| (tenant, 7, "X");
    assert_ne!(cache("A"), cache("B"));
}
```
