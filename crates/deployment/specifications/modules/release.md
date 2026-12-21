# Reviewed release intent

**ZIP-DEPLOYMENT-RELEASE-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/release.rs`

## Required implementation behavior

Bind exact artifact, target, policy, schedule, evidence and effect key. Release status uses actual observed state, not compilation outcome.

## Local decision v1

Resolve the exact plan grant through governance. Release evidence includes policy and artifact verification beyond a successful build. Persist the returned operation and grant IDs with the full pinned plan before invoking stage one.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `intent`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Blocked,
    Denied,
}
use Reject::*;

pub(crate) fn intent(
    grant: Option<u64>,
    evidence: bool,
    window: bool,
    key: u64,
) -> Result<(u64, u64), Reject> {
    let Some(id) = grant else { return Err(Denied) };
    if !evidence || !window || key == 0 {
        return Err(Blocked);
    }
    Ok((key, id))
}
#[test]
fn example() {
    assert_eq!(intent(None, true, true, 9), Err(Denied));
    assert_eq!(intent(Some(4), true, false, 9), Err(Blocked));
    assert_eq!(intent(Some(4), true, true, 9), Ok((9, 4)));
}
```

## Acceptance

**ZIP-DEPLOYMENT-RELEASE-T01.** Production release cannot start from successful build alone.
