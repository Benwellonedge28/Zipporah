# Observed output quality

**ZIP-MODELS-EVALUATION-QUALITY-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/evaluation/quality.rs`

## Required implementation behavior

Bind criteria and model revision to actual fixture outputs, report uncertainty and distinguish automatic from reviewed checks.

## Decision and ownership

Join outputs by unique fixture ID and pinned model revision. Keep missing, indeterminate and human-judged cases separate. This decision requires every mandatory criterion to pass and preserves counts instead of rounding uncertainty away.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Pass,
    Mismatch,
    Incomplete,
    PendingReview,
    Failed,
}
pub(crate) fn score(
    fixture_matches: bool,
    expected: u64,
    observed: u64,
    passed: u64,
    review_required: bool,
    reviewed: bool,
) -> Decision {
    if !fixture_matches {
        return Decision::Mismatch;
    }
    if expected == 0 || observed != expected || passed > observed {
        return Decision::Incomplete;
    }
    if review_required && !reviewed {
        return Decision::PendingReview;
    }
    if passed != expected {
        return Decision::Failed;
    }
    Decision::Pass
}
#[test]
fn check_score() {
    assert_eq!(score(true, 2, 2, 2, true, true), Decision::Pass);
    assert_eq!(score(true, 2, 1, 1, false, false), Decision::Incomplete);
    assert_eq!(score(true, 2, 2, 2, true, false), Decision::PendingReview);
}
```

## Acceptance

**ZIP-MODELS-EVALUATION-QUALITY-T01.** Missing fixture output cannot produce passing quality score.
