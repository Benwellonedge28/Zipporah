# Scoped context cache

**ZIP-CONTEXT-CACHE-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/cache.rs`

## Required implementation behavior

Key by source pin, policy, auth scope, template and tokenizer. Expire or invalidate on relevant revision changes; never share confidential objects between scopes.

## Decision contract

Implement `fn reuse(&mut self, saved: &Binding, live: &Binding) -> Result<bool, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Match every binding component exactly, then revalidate expiry, content and permissions before reading any text. On mismatch evict under the old key and return false.

## Acceptance

**ZIP-CONTEXT-CACHE-T01.** Changed credential/authorization epoch does not reuse old broad context.

Hold snapshot fixed and advance epoch from 7 to 8. Require false and zero old payload reads.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_reuse() {
    let reusable = |old, new| old == new;
    assert!(!reusable(7, 8));
}
```
