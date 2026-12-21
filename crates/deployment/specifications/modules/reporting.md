# Observed release report

**ZIP-DEPLOYMENT-REPORTING-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/reporting.rs`

## Required implementation behavior

Summarize artifact, accepted stages, failures/unknowns and evidence. Separate attempted, verified, failed and rolled-back status.

## Local decision v1

Count the latest mutually exclusive state for each planned stage at one revision. The remainder is unattempted or in progress. Publish the counts and evidence IDs alongside the completion flag. Never include reverted stages in the verified count.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `complete`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Inconsistent,
}
use Reject::*;

pub(crate) fn complete(
    total: usize,
    verified: usize,
    failed: usize,
    unknown: usize,
    rolled_back: usize,
) -> Result<bool, Reject> {
    let count = [verified, failed, unknown, rolled_back]
        .into_iter()
        .try_fold(0usize, usize::checked_add);
    if total == 0 || count.is_none_or(|n| n > total) {
        return Err(Inconsistent);
    }
    Ok(verified == total)
}
#[test]
fn example() {
    assert_eq!(complete(3, 2, 0, 1, 0), Ok(false));
    assert_eq!(complete(3, 3, 0, 0, 0), Ok(true));
    assert_eq!(complete(3, 3, 1, 0, 0), Err(Inconsistent));
}
```

## Acceptance

**ZIP-DEPLOYMENT-REPORTING-T01.** Incomplete rollout cannot appear as fully deployed.
