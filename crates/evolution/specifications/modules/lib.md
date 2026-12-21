# Governed evolution facade

**ZIP-EVOLUTION-LIB-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/lib.rs`

## Required implementation behavior

Expose proposal, experiment and evaluation ports. Linking does not change code, policy or deployed state.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait LibDecision { fn bind(&self, policy: Key, baseline: Option<Key>) -> core::result::Result<Key, Fault>; }`

Bind metadata for proposal intake and defer baseline lookup until evaluation. Expose no activation handle.

## Acceptance

**ZIP-EVOLUTION-LIB-T01.** Proposal-only client starts no external effects.

Construct with policy P and no baseline. Expect P and zero repository or deployment calls.

Isolated predicate example for this fixture

```rust
#[test]
fn lib_case() {
    let bind = |p: u8, b: Option<u8>| (p, b);
    assert_eq!(bind(1, None), (1, None));
}
```
