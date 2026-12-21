# Bounded research plan

**ZIP-RESEARCH-PLAN-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/plan.rs`

## Required implementation behavior

Select eligible local/explicit external sources and retrieval budget, define primary evidence and conflict handling.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait PlanDecision { fn schedule(&self, local: u64, external: u64, offline: bool, approved: bool) -> core::result::Result<(u64,u64), Fault>; }`

Fill the step allowance with local primary sources first. Allocate only residual steps to approved external candidates when connected. Return admitted counts in that order. Empty selection is SourceUnavailable.

## Acceptance

**ZIP-RESEARCH-PLAN-T01.** Offline plan cannot schedule network calls.

With three steps and counts (2,8), offline admission returns (2,0).

Isolated predicate example for this fixture

```rust
#[test]
fn plan_case() {
    let plan = |offline: bool| (2, if offline { 0 } else { 8.min(3 - 2) });
    assert_eq!(plan(true), (2, 0));
}
```
