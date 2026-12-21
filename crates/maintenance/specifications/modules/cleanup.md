# Explicit scoped cleanup

**ZIP-MAINTENANCE-CLEANUP-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/cleanup.rs`

## Required implementation behavior

Require authorization, verify current retention and pins, pause during migration/low-disk recovery, and reconcile partial removals. No automatic destructive default.

## Local decision v1

Include unexpired recovery objects in the backup predicate. Treat unknown reachability as protected. The busy predicate includes migration and low space. Delete at most the checked candidate after revalidating under its object fence.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `prune`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Denied,
    Pause,
    Protected,
}
use Reject::*;

pub(crate) fn prune(
    grant: bool,
    pinned: bool,
    backup: bool,
    reachable: bool,
    busy: bool,
) -> Result<(), Reject> {
    if !grant {
        return Err(Denied);
    }
    if pinned || backup || reachable {
        return Err(Protected);
    }
    if busy {
        return Err(Pause);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(prune(true, true, false, false, false), Err(Protected));
    assert_eq!(prune(true, false, true, false, false), Err(Protected));
    assert_eq!(prune(false, false, false, false, false), Err(Denied));
    assert_eq!(prune(true, false, false, false, true), Err(Pause));
    assert_eq!(prune(true, false, false, false, false), Ok(()));
}
```

## Acceptance

**ZIP-MAINTENANCE-CLEANUP-T01.** Pinned artifact or required backup is never deleted.
