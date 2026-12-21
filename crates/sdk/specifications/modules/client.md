# Versioned scoped API client

**ZIP-SDK-CLIENT-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/client.rs`

## Required implementation behavior

Negotiate transport, identity and capabilities; configure finite time/body/queue limits and enforce scope per request. No hidden remote provider.

## Local decision v1

The fixture supports the prior v1.0 peer for the base feature set. Reject a required newer minor or missing capability before submission. Offline mode must make zero external calls.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `connect`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn connect(online: bool, major: u16, minor: u16, required_minor: u16) -> bool {
    online && major == 1 && minor >= required_minor
}
#[test]
fn example() {
    assert_eq!(connect(true, 1, 0, 0), true);
    assert_eq!(connect(false, 1, 0, 0), false);
}
```

## Acceptance

**ZIP-SDK-CLIENT-T01.** Offline configuration produces no external connection.
