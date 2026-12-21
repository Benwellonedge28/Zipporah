# Lease-safe unload

**ZIP-MODELS-UNLOADING-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/unloading.rs`

## Required implementation behavior

Stop new sessions, drain or cancel admitted users, release storage/device resources only after confirmed teardown. Respect active cache pins.

## Decision and ownership

Atomically fence new sessions. Wait for active users or issue authorized cancellation by deadline. Keep storage and device leases until final teardown evidence. Replaying confirmed release cannot credit the same bytes twice.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Release,
    BeginDrain,
    ModelPinned,
    Wait,
    RetainLease,
}
pub(crate) fn release(draining: bool, pins: u64, users: u64, confirmed: bool) -> Decision {
    if !draining {
        return Decision::BeginDrain;
    }
    if pins != 0 {
        return Decision::ModelPinned;
    }
    if users != 0 {
        return Decision::Wait;
    }
    if !confirmed {
        return Decision::RetainLease;
    }
    Decision::Release
}
#[test]
fn check_release() {
    assert_eq!(release(true, 0, 0, true), Decision::Release);
    assert_eq!(release(true, 1, 0, true), Decision::ModelPinned);
    assert_eq!(release(true, 0, 0, false), Decision::RetainLease);
}
```

## Acceptance

**ZIP-MODELS-UNLOADING-T01.** Pinned model cannot be unloaded during active admitted execution.
