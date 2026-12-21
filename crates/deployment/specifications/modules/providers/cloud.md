# Explicit cloud deployment adapter

**ZIP-DEPLOYMENT-PROVIDERS-CLOUD-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/providers/cloud.rs`

## Required implementation behavior

Require exact tenant/region/service, artifact and effect permission; reconcile ambiguous scopes and spend constraints. No default cloud activation.

## Local decision v1

Check the granted tenant, region and service at the stage adapter. Require an explicit promotion capability for activation and current cost admission for either step. A denied tuple cannot be redirected to a default account.

Apply the [component boundary and evidence rules](../../../DESIGN.md#local-decision-boundary) before invoking `route`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Budget,
    Denied,
}
use Reject::*;

pub(crate) fn route(
    allowed: (u64, u64, u64),
    actual: (u64, u64, u64),
    promotion: bool,
    can_promote: bool,
    held: bool,
) -> Result<(), Reject> {
    if allowed != actual || promotion && !can_promote {
        return Err(Denied);
    }
    if !held {
        return Err(Budget);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(route((1, 2, 3), (1, 2, 3), true, false, true), Err(Denied));
    assert_eq!(route((1, 2, 3), (1, 2, 3), false, false, true), Ok(()));
    assert_eq!(
        route((1, 2, 3), (1, 2, 3), false, false, false),
        Err(Budget)
    );
}
```

## Acceptance

**ZIP-DEPLOYMENT-PROVIDERS-CLOUD-T01.** Cloud permission for staging cannot authorize production promotion.
