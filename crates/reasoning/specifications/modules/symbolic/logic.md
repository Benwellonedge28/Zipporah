# Typed pure expression evaluation

**ZIP-REASONING-SYMBOLIC-LOGIC-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/symbolic/logic.rs`

## Required implementation behavior

Evaluate approved deterministic operators under admitted bounds; distinguish true, false, unknown and invalid.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait SymbolicLogicDecision { fn conjunction(&self, left: Option<bool>, right: Option<bool>, valid: bool) -> core::result::Result<Option<bool>, Fault>; }`

Reject malformed operands as InvalidProposal. For valid inputs false dominates, two true inputs return true, and all remaining pairs yield None for unknown.

## Acceptance

**ZIP-REASONING-SYMBOLIC-LOGIC-T01.** Incomplete input does not coerce to false.

True and unknown give None. False and unknown give Some(false).

Isolated predicate example for this fixture

```rust
#[test]
fn symbolic_logic_case() {
    let and = |a: Option<bool>, b: Option<bool>| match (a, b) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    };
    assert_eq!(and(Some(true), None), None);
}
```
