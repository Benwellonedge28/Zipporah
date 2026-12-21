# Maintenance job states

**ZIP-MAINTENANCE-LIFECYCLE-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/lifecycle.rs`

## Required implementation behavior

Persist proposed, approved, staged, executing, verified, paused and unresolved with revision checks. Stop effect admission on revocation.

## Local decision v1

Allow proposed to approved, approved to staged, staged to executing and executing to verified only with matching evidence. Pause before dispatch on denial. Move uncertain submissions to unresolved until reconciliation, then resume from the proven stage under a new lease.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `advance`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Overflow,
    Revoked,
    Stale,
}
use Reject::*;

pub(crate) fn advance(expected: u64, current: u64, epoch: u64, live: u64) -> Result<u64, Reject> {
    if epoch != live {
        return Err(Revoked);
    }
    if current != expected {
        return Err(Stale);
    }
    current.checked_add(1).ok_or(Reject::Overflow)
}
#[test]
fn example() {
    assert_eq!(advance(1, 1, 2, 3), Err(Revoked));
    assert_eq!(advance(1, 2, 3, 3), Err(Stale));
    assert_eq!(advance(1, 1, 3, 3), Ok(2));
    assert_eq!(advance(u64::MAX, u64::MAX, 1, 1), Err(Overflow));
}
```

## Acceptance

**ZIP-MAINTENANCE-LIFECYCLE-T01.** Revoked maintenance job cannot start next step.
