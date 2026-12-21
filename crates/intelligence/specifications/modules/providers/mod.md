# Provider adapter registry

**ZIP-INTELLIGENCE-PROVIDERS-MOD-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/providers/mod.rs`

## Required implementation behavior

Resolve negotiated approved provider kind with typed contracts. Unsupported kind remains unavailable without fallback.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersModDecision { fn resolve(&self, kind: Key, enabled: &[(Key,Key)]) -> core::result::Result<Key, Fault>; }`

Select exactly one negotiated provider binding for the kind. No binding yields NoRoute. Duplicate bindings are Invalid. Resolution never starts a provider.

## Acceptance

**ZIP-INTELLIGENCE-PROVIDERS-MOD-T01.** Choosing nonexistent provider leaves other routes untouched.

Ask for kind X with only Y registered. Expect NoRoute and no Y initialization.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_mod_case() {
    assert_eq!(["Y"].into_iter().find(|p| *p == "X"), None);
}
```
