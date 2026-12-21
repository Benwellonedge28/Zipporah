# Bounded reconnect and stream status

**ZIP-SDK-STREAMING-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/streaming.rs`

## Required implementation behavior

Honor negotiated sequence/cursor, application limits and cancellation; retries only for safe supported resumptions. Mark incomplete prefixes.

## Local decision v1

Count contiguous accepted frames. A disconnect without the terminal receipt preserves an incomplete prefix. Resume only under negotiated cursor support.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `complete`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn complete(count: u64, expected: u64, terminal: bool, cancelled: bool) -> bool {
    terminal && !cancelled && count == expected
}
#[test]
fn example() {
    assert_eq!(complete(8, 8, true, false), true);
    assert_eq!(complete(8, 8, false, false), false);
}
```

## Acceptance

**ZIP-SDK-STREAMING-T01.** Disconnect before end never yields completed result.
