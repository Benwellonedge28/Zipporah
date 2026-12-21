# Scope-aware retrieval cache

**ZIP-RESEARCH-CACHE-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/cache.rs`

## Required implementation behavior

Key source identity, revision, authorization and response class; TTL and byte cap follow configuration. No broadening scope via hits.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait CacheDecision { fn reuse(&self, entry: Key, stored_scope: Key, scope: Key, expires_ms: u64, now_ms: u64, bytes: u64) -> core::result::Result<bool, Fault>; }`

Authorize before lookup. Require identical source, revision, response class and policy from the entry record. Scope mismatch is ScopeDenied. Compare UTC epoch times strictly and miss on expiry. Enforce the byte bound before copying.

## Acceptance

**ZIP-RESEARCH-CACHE-T01.** Revoked or cross-scope cache entry cannot be returned.

Cross-workspace lookup of a fresh record yields ScopeDenied. At the exact expiry in scope return false.

Isolated predicate example for this fixture

```rust
#[test]
fn cache_case() {
    let hit = |scope: u8, now: u64| scope == 1 && now < 10;
    assert!(!hit(2, 1) && !hit(1, 10));
}
```
