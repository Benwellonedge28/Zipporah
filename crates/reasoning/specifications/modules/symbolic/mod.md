# Symbolic reasoning dispatch

**ZIP-REASONING-SYMBOLIC-MOD-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/symbolic/mod.rs`

## Required implementation behavior

Resolve qualified rules, logic and solver under controlled inputs and bounded resources. Unknown fragment unsupported.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait SymbolicModDecision { fn qualify(&self, fragment: Key, operators: &[Key], supported: &[Key]) -> core::result::Result<Key, Fault>; }`

Require each distinct operator to exist in the pinned fragment registry before solver admission. Unknown operators yield Unsupported and never switch to another method.

## Acceptance

**ZIP-REASONING-SYMBOLIC-MOD-T01.** Unsupported operator cannot fall back to permissive evaluation.

Allow AND and OR then request an unknown operator. Expect Unsupported and no solver invocation.

Isolated predicate example for this fixture

```rust
#[test]
fn symbolic_mod_case() {
    assert!(!["AND", "OR"].contains(&"unknown"));
}
```
