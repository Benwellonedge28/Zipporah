# Bounded listener lifecycle

**ZIP-SERVER-SERVER-001 · v1.0 · Owner:** Server maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `applications/server/src/server.rs`

## Required implementation behavior

Admit connections/requests, apply validated size and deadline before decode, route typed operations and record replies. Shutdown stops intake, drains with bounded grace and reconciles unknown status.

## Local decision v1

Check and reserve the slot atomically before decoding. Charge streamed bytes again and stop on overflow. A lost reply leaves the original receipt queryable.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `accept`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn accept(active: u64, cap: u64, bytes: u64, max_bytes: u64, draining: bool) -> bool {
    !draining && active < cap && bytes <= max_bytes
}
#[test]
fn example() {
    assert_eq!(accept(2, 3, 8, 8, false), true);
    assert_eq!(accept(3, 3, 8, 8, false), false);
}
```

## Acceptance

**ZIP-SERVER-SERVER-T01.** Concurrent requests above admission are denied and interrupted replies remain reconcilable.
