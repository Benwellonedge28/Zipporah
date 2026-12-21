# Model durable state machine

**ZIP-MODELS-LIFECYCLE-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/lifecycle.rs`

## Required implementation behavior

Use Discovered, Staging, Verified, Ready, Draining, Removed and Failed. Activate only after qualified integrity/compatibility and required approvals.

## Decision and ownership

Stage remains private across cancellation. Revalidate cursor, owner, scope and manifest before resuming. Compare the stage generation inside the transaction that publishes Ready and replaces the active reference.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Ready,
    RetainStage,
    Stale,
    Quarantine,
    Unsupported,
    Denied,
}
pub(crate) fn activate(
    cancelled: bool,
    verified: bool,
    compatible: bool,
    approved: bool,
    staged_current: bool,
) -> Decision {
    if cancelled {
        return Decision::RetainStage;
    }
    if !staged_current {
        return Decision::Stale;
    }
    if !verified {
        return Decision::Quarantine;
    }
    if !compatible {
        return Decision::Unsupported;
    }
    if !approved {
        return Decision::Denied;
    }
    Decision::Ready
}
#[test]
fn check_activate() {
    assert_eq!(activate(false, true, true, true, true), Decision::Ready);
    assert_eq!(
        activate(true, true, true, true, true),
        Decision::RetainStage
    );
    assert_eq!(
        activate(false, false, true, true, true),
        Decision::Quarantine
    );
}
```

## Acceptance

**ZIP-MODELS-LIFECYCLE-T01.** Cancelled staging remains unavailable and recoverable.
