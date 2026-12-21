# Durable staged rollout

**ZIP-DEPLOYMENT-ROLLOUT-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/rollout.rs`

## Required implementation behavior

Record intent and apply one approved stage under current revision and lease, observe health, then promote or pause. Reconcile ambiguous remote acknowledgment before retry.

## Local decision v1

Read attempted stages only, contiguous from zero. Preserve their indexes and receipts in the durable ledger. An absent health result freezes the matching stage without another apply. A verified prefix yields the next index. At plan length finish instead of dispatching.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `next`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Fenced,
    Reconcile,
    Unhealthy,
}
use Reject::*;

pub(crate) fn next(stages: &[Option<bool>], lease: bool) -> Result<usize, Reject> {
    if !lease {
        return Err(Fenced);
    }
    for v in stages {
        match v {
            Some(true) => (),
            Some(false) => return Err(Unhealthy),
            None => return Err(Reconcile),
        }
    }
    Ok(stages.len())
}
#[test]
fn example() {
    assert_eq!(next(&[Some(true), None], true), Err(Reconcile));
    assert_eq!(next(&[Some(true), Some(false)], true), Err(Unhealthy));
    assert_eq!(next(&[Some(true)], true), Ok(1));
    assert_eq!(next(&[], false), Err(Fenced));
}
```

## Acceptance

**ZIP-DEPLOYMENT-ROLLOUT-T01.** Partial rollout is reported with exact completed stages and no duplicate apply.
