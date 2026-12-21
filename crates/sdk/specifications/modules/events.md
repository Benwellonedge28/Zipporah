# Scoped cursor and event client

**ZIP-SDK-EVENTS-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/events.rs`

## Required implementation behavior

Validate stream identity, version and auth, page bounded events and handle gaps by explicit resnapshot.

## Local decision v1

Apply only a contiguous authenticated event. On gap or expiry discard pending deltas and request a scoped snapshot before advancing the cursor.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `resume`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn resume(stream: u64, actual: u64, cursor: u64, next: u64) -> bool {
    stream == actual && cursor.checked_add(1) == Some(next)
}
#[test]
fn example() {
    assert_eq!(resume(3, 3, 8, 9), true);
    assert_eq!(resume(3, 3, 8, 10), false);
}
```

## Acceptance

**ZIP-SDK-EVENTS-T01.** A stale/expired cursor cannot silently skip required events.
