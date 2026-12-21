# Reasoning service boundary

**ZIP-REASONING-LIB-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/lib.rs`

## Required implementation behavior

Expose typed problem, analysis and evidence ports without authority to execute effects.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait LibDecision { fn bind(&self, problem: Key, sources: &[Key]) -> core::result::Result<Key, Fault>; }`

Validate the scoped problem and referenced evidence metadata. Return the problem pin without materializing model or tool adapters. Empty evidence is allowed at construction.

## Acceptance

**ZIP-REASONING-LIB-T01.** Loading reasoner does not start tools or publish state.

Bind P with no evidence. Expect P and no execution or publication calls.

Isolated predicate example for this fixture

```rust
#[test]
fn lib_case() {
    let bind = |p: u8, refs: &[u8]| (p, refs.len());
    assert_eq!(bind(1, &[]), (1, 0));
}
```
