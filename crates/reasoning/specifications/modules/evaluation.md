# Observed evidence scoring

**ZIP-REASONING-EVALUATION-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/evaluation.rs`

## Required implementation behavior

Score only against explicit reviewed criteria, preserve shortcomings and distinguish observations from model inference.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait EvaluationDecision { fn total(&self, criteria: Key, scores: &[Option<i64>]) -> core::result::Result<i64, Fault>; }`

Follow reviewed mandatory criterion order. Reject a missing observation or empty set as MissingEvidence. Sum observed normalized integer points with checked addition. Keep model estimates separate.

## Acceptance

**ZIP-REASONING-EVALUATION-T01.** Evaluation without actual mandatory input remains blocked.

Scores 8 and None yield MissingEvidence. Scores 8 and -3 return 5.

Isolated predicate example for this fixture

```rust
#[test]
fn evaluation_case() {
    let sum = |s: [Option<i64>; 2]| s.into_iter().try_fold(0i64, |a, b| a.checked_add(b?));
    assert_eq!(sum([Some(8), None]), None);
}
```
