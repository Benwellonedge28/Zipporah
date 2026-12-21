# Scoped server deployment

**ZIP-DEPLOYMENT-PROVIDERS-SERVER-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/providers/server.rs`

## Required implementation behavior

Bind authenticated target and activation receipt; verify approved stage, transfer and health checks before promotion.

## Local decision v1

Compare the authenticated endpoint fingerprint before sending payload bytes. Require a matching remote staging slot, then verify the digest receipt and health under the same identity before promotion.

Apply the [component boundary and evidence rules](../../../DESIGN.md#local-decision-boundary) before invoking `transfer`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    WrongPeer,
    WrongStage,
}
use Reject::*;

pub(crate) fn transfer(
    expected: [u8; 32],
    peer: [u8; 32],
    stage: u64,
    accepted: u64,
) -> Result<(), Reject> {
    if expected != peer {
        return Err(WrongPeer);
    }
    if accepted != stage {
        return Err(WrongStage);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(transfer([1; 32], [2; 32], 7, 7), Err(WrongPeer));
    assert_eq!(transfer([1; 32], [1; 32], 7, 8), Err(WrongStage));
    assert_eq!(transfer([1; 32], [1; 32], 7, 7), Ok(()));
}
```

## Acceptance

**ZIP-DEPLOYMENT-PROVIDERS-SERVER-T01.** Wrong server identity receives no package.
