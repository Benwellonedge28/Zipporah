# Immutable UI projection

**ZIP-STUDIO-STATE-001 · v1.0 · Owner:** Studio maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `applications/studio/src/state.rs`

## Required implementation behavior

Own revisioned workspace view state, scoped selected item and pending approval receipt. Apply one reducer update per ordered event. Clear state on workspace switch.

## Local decision v1

Clear selection and approval state before incrementing the workspace generation. Drop mismatched events even when sequence numbers align. Then apply the contiguous event check.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `apply`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn apply(active: u64, event: u64, epoch: u64, event_epoch: u64) -> bool {
    active == event && epoch == event_epoch
}
#[test]
fn example() {
    assert_eq!(apply(3, 3, 1, 1), true);
    assert_eq!(apply(4, 3, 2, 1), false);
}
```

## Acceptance

**ZIP-STUDIO-STATE-T01.** Late event from previous workspace cannot expose data or update current state.
