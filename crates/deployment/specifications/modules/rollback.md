# Separately governed rollback

**ZIP-DEPLOYMENT-ROLLBACK-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/rollback.rs`

## Required implementation behavior

Verify compatible known-good artifact, current target and applicable scope. Reconcile unknown results and preserve prior receipts.

## Local decision v1

Hold the failed generation for inspection. Require a signed prior version whose reader supports current persisted state and a distinct rollback grant. Check status of all outstanding applies before issuing a new rollback intent.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `restore`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Blocked,
    Denied,
    Reconcile,
}
use Reject::*;

pub(crate) fn restore(
    known_good: Option<u64>,
    schema_ok: bool,
    granted: bool,
    pending: bool,
) -> Result<u64, Reject> {
    if !granted {
        return Err(Denied);
    }
    if pending {
        return Err(Reconcile);
    }
    match known_good {
        Some(v) if schema_ok => Ok(v),
        _ => Err(Blocked),
    }
}
#[test]
fn example() {
    assert_eq!(restore(Some(1), false, true, false), Err(Blocked));
    assert_eq!(restore(Some(1), true, true, true), Err(Reconcile));
    assert_eq!(restore(Some(1), true, true, false), Ok(1));
}
```

## Acceptance

**ZIP-DEPLOYMENT-ROLLBACK-T01.** Incompatible previous release cannot be activated by automatic rollback.
