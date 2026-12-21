# Maintenance failure vocabulary

**ZIP-MAINTENANCE-ERROR-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/error.rs`

## Required implementation behavior

Separate insufficient capacity, migration busy, unverified backup, denied cleanup, unsupported upgrade and recovery incomplete.

## Local decision v1

Apply the checks before interpreting upgrade compatibility. Invalid backup proof blocks dependent cleanup. On restart distinguish unsupported upgrades from unresolved recovery and report the original job reference.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `preflight`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Busy,
    Capacity,
    Denied,
    Unverified,
}
use Reject::*;

pub(crate) fn preflight(
    authorized: bool,
    space: bool,
    migrating: bool,
    restore: Option<bool>,
) -> Result<(), Reject> {
    if !authorized {
        return Err(Denied);
    }
    if migrating {
        return Err(Busy);
    }
    if !space {
        return Err(Capacity);
    }
    if restore != Some(true) {
        return Err(Unverified);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(preflight(true, true, false, None), Err(Unverified));
    assert_eq!(preflight(true, false, true, None), Err(Busy));
    assert_eq!(preflight(true, false, false, None), Err(Capacity));
    assert_eq!(preflight(false, true, false, None), Err(Denied));
    assert_eq!(preflight(true, true, false, Some(true)), Ok(()));
}
```

## Acceptance

**ZIP-MAINTENANCE-ERROR-T01.** A missing restore check never maps to safe cleanup.
