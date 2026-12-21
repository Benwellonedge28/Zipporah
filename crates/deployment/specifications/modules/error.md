# Deployment failure vocabulary

**ZIP-DEPLOYMENT-ERROR-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/error.rs`

## Required implementation behavior

Distinguish integrity, missing qualification, denied approval, stale target, ambiguous apply, unhealthy rollout and rollback blocked.

## Local decision v1

Classify a lost transport reply only after checking the durable intent and matching target receipt. Preserve prior integrity and approval errors. Quarantine impossible combinations and query the provider for ambiguous applications.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `lost`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    AmbiguousApply,
    BeforeDispatch,
    Inconsistent,
}
use Reject::*;

pub(crate) fn lost(submitted: bool, receipt: Option<u64>) -> Result<u64, Reject> {
    match (submitted, receipt) {
        (true, Some(id)) => Ok(id),
        (true, None) => Err(AmbiguousApply),
        (false, None) => Err(BeforeDispatch),
        _ => Err(Inconsistent),
    }
}
#[test]
fn example() {
    assert_eq!(lost(true, None), Err(AmbiguousApply));
    assert_eq!(lost(false, None), Err(BeforeDispatch));
    assert_eq!(lost(true, Some(8)), Ok(8));
    assert_eq!(lost(false, Some(8)), Err(Inconsistent));
}
```

## Acceptance

**ZIP-DEPLOYMENT-ERROR-T01.** Timeout is not represented as definite absence.
