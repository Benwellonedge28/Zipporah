# Observed bounded health gate

**ZIP-DEPLOYMENT-HEALTH-CHECK-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/health_check.rs`

## Required implementation behavior

Probe authorized endpoints with qualified checks, declared thresholds and finite timeout. Pin target and stage identity to observations.

## Local decision v1

Provide exactly one observation per required named check in plan order. Use the approved threshold for each reading and discard mismatched target generations. A missing result blocks promotion even when other probes passed.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `gate`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Unavailable,
    Unhealthy,
}
use Reject::*;

pub(crate) fn gate(
    probes: &[Option<bool>],
    required: usize,
    elapsed_ms: u64,
    deadline_ms: u64,
) -> Result<(), Reject> {
    if elapsed_ms >= deadline_ms
        || required == 0
        || probes.len() != required
        || probes.contains(&None)
    {
        return Err(Unavailable);
    }
    if probes.contains(&Some(false)) {
        return Err(Unhealthy);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(gate(&[None], 1, 1, 5), Err(Unavailable));
    assert_eq!(gate(&[Some(false)], 1, 1, 5), Err(Unhealthy));
    assert_eq!(gate(&[Some(true)], 1, 1, 5), Ok(()));
}
```

## Acceptance

**ZIP-DEPLOYMENT-HEALTH-CHECK-T01.** Unreachable service cannot satisfy health gate.
