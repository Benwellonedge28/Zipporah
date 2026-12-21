# Resumable maintenance recovery

**ZIP-MAINTENANCE-RECOVERY-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/recovery.rs`

## Required implementation behavior

Read durable intents, verify target revision and backup integrity, reconcile partial or uncertain updates and pause on unresolved conflicts.

## Local decision v1

After interruption inspect the selector. A still-active valid prior generation stays untouched. If the new generation is active, preserve a verified update or propose recovery from a verified compatible retained backup. Replace only under fresh restoration authority and revision comparison.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `recover`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Conflict,
    Unresolved,
}
use Reject::*;

pub(crate) fn recover(
    intent: u64,
    current: u64,
    verified_new: bool,
    backup: Option<u64>,
) -> Result<u64, Reject> {
    if intent != current {
        return Err(Conflict);
    }
    if verified_new {
        return Ok(current);
    }
    match backup {
        Some(old) if old != current => Ok(old),
        _ => Err(Unresolved),
    }
}
#[test]
fn example() {
    assert_eq!(recover(4, 4, false, Some(3)), Ok(3));
    assert_eq!(recover(4, 5, false, Some(3)), Err(Conflict));
    assert_eq!(recover(4, 4, true, Some(3)), Ok(4));
    assert_eq!(recover(4, 4, false, None), Err(Unresolved));
}
```

## Acceptance

**ZIP-MAINTENANCE-RECOVERY-T01.** Restart after interrupted update resumes or restores without overwriting valid state.
