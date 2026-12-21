# Bounded subproblem graph

**ZIP-REASONING-DECOMPOSITION-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/decomposition.rs`

## Required implementation behavior

Split into typed subproblems with explicit assumptions, dependencies and finite budget. Reject cycles and hidden effects.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait DecompositionDecision { fn split(&self, problem: Key, depth: u64, depth_cap: u64, ancestors: &[Key], hidden_effect: bool) -> core::result::Result<u64, Fault>; }`

Check hidden effects and reject a repeated ancestor as InvalidProposal. Consume one depth level only below the cap. Emit explicit dependency references to child nodes under the same budget.

## Acceptance

**ZIP-REASONING-DECOMPOSITION-T01.** Recursive decomposition terminates on configured bound.

Depth 3 at cap 3 yields BudgetExhausted. A repeated parent at depth 1 yields InvalidProposal.

Isolated predicate example for this fixture

```rust
#[test]
fn decomposition_case() {
    let split = |depth: u64, child: u8| depth < 3 && ![1, 2].contains(&child);
    assert!(!split(3, 4) && !split(1, 1));
}
```
