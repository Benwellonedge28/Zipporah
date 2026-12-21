# Model qualification boundary

**ZIP-MODELS-EVALUATION-MOD-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/evaluation/mod.rs`

## Required implementation behavior

Route compatibility, benchmark and quality evaluation through pinned fixtures with real observations. Report not run explicitly.

## Decision and ownership

Run compatibility before dispatching a benchmark. Keep performance evidence distinct from quality review. A report includes actual outcomes and never infers a pass from the presence of metadata.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Report,
    Unsupported,
    NotRun,
    Incomplete,
    PendingReview,
}
pub(crate) fn evaluation(
    compatible: bool,
    executed: bool,
    has_measurements: bool,
    review_complete: bool,
) -> Decision {
    if !compatible {
        return Decision::Unsupported;
    }
    if !executed {
        return Decision::NotRun;
    }
    if !has_measurements {
        return Decision::Incomplete;
    }
    if !review_complete {
        return Decision::PendingReview;
    }
    Decision::Report
}
#[test]
fn check_evaluation() {
    assert_eq!(evaluation(true, true, true, true), Decision::Report);
    assert_eq!(evaluation(true, false, false, false), Decision::NotRun);
}
```

## Acceptance

**ZIP-MODELS-EVALUATION-MOD-T01.** Available model metadata alone does not satisfy tests.
