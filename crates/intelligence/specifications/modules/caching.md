# Scope-bound result cache

**ZIP-INTELLIGENCE-CACHING-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/caching.rs`

## Required implementation behavior

Key reviewed request, provider/model, policy, classification and context digest. Scope and permission revalidate on hit. Never cache unknown completion as success.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait CachingDecision { fn hit(&self, stored: Key, requested: Key, scope: Key, owner: Key, complete: bool) -> core::result::Result<bool, Fault>; }`

Bind the cache key to request, provider, model, policy, sensitivity and context. Require live read permission and identical workspace scope before key comparison. Only completed and validated responses can hit.

## Acceptance

**ZIP-INTELLIGENCE-CACHING-T01.** Identical text across confidential workspaces cannot share cached response.

Identical prompts in scopes X and Y yield ScopeDenied across workspaces. A matching incomplete entry returns false.

Isolated predicate example for this fixture

```rust
#[test]
fn caching_case() {
    let hit = |owner: u8, complete: bool| owner == 1 && complete;
    assert!(!hit(2, true) && !hit(1, false));
}
```
