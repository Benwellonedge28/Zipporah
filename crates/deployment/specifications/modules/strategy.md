# Bounded rollout strategy selection

**ZIP-DEPLOYMENT-STRATEGY-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/strategy.rs`

## Required implementation behavior

Select approved steps and health gates per target, resource and blast-radius policy. Unsupported strategy blocks rather than silently expanding reach.

## Local decision v1

Pin target membership and health gates separately for each ordered wave. Compare wave widths in targets against the exact approved sequence and current concurrency cap. A tighter cap requires replanning and renewed approval.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `waves`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Unsupported,
}
use Reject::*;

pub(crate) fn waves(approved: &[u32], requested: &[u32], cap: u32) -> Result<(), Reject> {
    if approved.is_empty() || approved != requested || requested.iter().any(|&n| n == 0 || n > cap)
    {
        Err(Unsupported)
    } else {
        Ok(())
    }
}
#[test]
fn example() {
    assert_eq!(waves(&[1, 3], &[4], 4), Err(Unsupported));
    assert_eq!(waves(&[1, 3], &[1, 3], 2), Err(Unsupported));
    assert_eq!(waves(&[1, 3], &[1, 3], 3), Ok(()));
}
```

## Acceptance

**ZIP-DEPLOYMENT-STRATEGY-T01.** A staged rollout cannot become all-at-once by fallback.
