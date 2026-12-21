# UI event and request supervisor

**ZIP-STUDIO-APPLICATION-001 · v1.0 · Owner:** Studio maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `applications/studio/src/application.rs`

## Required implementation behavior

Bound incoming actions, dispatch versioned gateway requests and reduce ordered replies. On gap request snapshot; do not reuse stale authorization or conflict state.

## Local decision v1

Ignore duplicate events and resnapshot on overflow or forward gap. Replace the entire projection and reconcile prior receipts before enabling another approval.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `contiguous`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn contiguous(current: u64, incoming: u64, overflow: bool) -> bool {
    !overflow && current.checked_add(1) == Some(incoming)
}
#[test]
fn example() {
    assert_eq!(contiguous(6, 7, false), true);
    assert_eq!(contiguous(6, 8, false), false);
}
```

## Acceptance

**ZIP-STUDIO-APPLICATION-T01.** Reconnect with a gap recovers exact projection without double approval.
