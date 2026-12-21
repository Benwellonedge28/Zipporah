# Research provider negotiation

**ZIP-RESEARCH-PROVIDERS-MOD-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/providers/mod.rs`

## Required implementation behavior

Select qualified local/documentation/repository/academic/web adapter while respecting scope and format. Unsupported stays unavailable.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersModDecision { fn select(&self, requested: Key, qualified: &[Key]) -> core::result::Result<Key, Fault>; }`

Match the exact requested kind and format against currently scoped adapters. Missing kind is SourceUnavailable. Never walk adjacent provider kinds on failure.

## Acceptance

**ZIP-RESEARCH-PROVIDERS-MOD-T01.** Missing documentation adapter does not activate web fallback.

Only web is registered. Request documentation and expect SourceUnavailable with no web calls.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_mod_case() {
    assert_eq!(["web"].into_iter().find(|k| *k == "docs"), None);
}
```
