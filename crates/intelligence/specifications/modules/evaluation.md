# Outcome qualification

**ZIP-INTELLIGENCE-EVALUATION-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/evaluation.rs`

## Required implementation behavior

Evaluate exact policy/requirements with observed evidence and explicit uncertainty. Scoring is advisory and cannot satisfy effect approval.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait EvaluationDecision { fn assess(&self, criteria: Key, required: u64, observed: u64, score_bps: u16) -> core::result::Result<bool, Fault>; }`

Check score within 0 to 10000 basis points. Compare required and observed evidence bit sets for the pinned criteria. Return completeness only. No score carries effect authority.

## Acceptance

**ZIP-INTELLIGENCE-EVALUATION-T01.** High score without mandatory evidence remains blocked.

Score 10000 with required bits 3 and observed bits 1 gives false.

Isolated predicate example for this fixture

```rust
#[test]
fn evaluation_case() {
    let ok = |seen: u64, bps: u16| seen & 3 == 3 && bps <= 10000;
    assert!(!ok(1, 10000));
}
```
