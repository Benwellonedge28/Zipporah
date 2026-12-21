# Independent deployment approval

**ZIP-DEPLOYMENT-APPROVAL-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/approval.rs`

## Required implementation behavior

Bind owner authority, target, exact artifact, effects and expiry. Revalidate at dispatch and preserve auditable decision.

## Local decision v1

Hash the reviewed target, artifact, policy revision and ordered effects together through the verification port. Compare against a freshly resolved tuple at dispatch. Expiry is exclusive in authority-clock seconds. Record a new review on any drift.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `review`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Denied,
    Stale,
}
use Reject::*;

pub(crate) fn review(
    now_s: u64,
    expiry_s: u64,
    reviewed: [u8; 32],
    current: [u8; 32],
    owner: bool,
) -> Result<(), Reject> {
    if !owner {
        return Err(Denied);
    }
    if now_s >= expiry_s || reviewed != current {
        return Err(Stale);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(review(4, 5, [1; 32], [1; 32], true), Ok(()));
    assert_eq!(review(5, 5, [1; 32], [1; 32], true), Err(Stale));
    assert_eq!(review(4, 5, [1; 32], [2; 32], true), Err(Stale));
    assert_eq!(review(4, 5, [1; 32], [1; 32], false), Err(Denied));
}
```

## Acceptance

**ZIP-DEPLOYMENT-APPROVAL-T01.** Expired or stale review is denied before production operation.
