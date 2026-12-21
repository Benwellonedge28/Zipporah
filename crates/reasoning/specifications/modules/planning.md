# Advisory plan proposal

**ZIP-REASONING-PLANNING-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/planning.rs`

## Required implementation behavior

Order candidate steps and expected evidence under constraints; mark unknown steps and required approvals. Plan cannot dispatch itself.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait PlanningDecision { fn next_step(&self, steps: &[(Key,bool,bool)]) -> core::result::Result<Option<(Key,bool)>, Fault>; }`

From tuples of step, dependencies met and verified, select the smallest ready step key. Pair it with a review-required flag for unverified work. None means no ready step. All execution authority stays external.

## Acceptance

**ZIP-REASONING-PLANNING-T01.** Unverified action requires separate gate.

Ready unverified step A precedes blocked B. Return Some((A,true)) and no dispatch.

Isolated predicate example for this fixture

```rust
#[test]
fn planning_case() {
    let ready = [("A", true, false), ("B", false, true)]
        .into_iter()
        .filter(|s| s.1)
        .map(|s| (s.0, !s.2))
        .min();
    assert_eq!(ready, Some(("A", true)));
}
```
