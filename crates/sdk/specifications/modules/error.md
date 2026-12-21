# Client error representation

**ZIP-SDK-ERROR-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/error.rs`

## Required implementation behavior

Preserve typed remote/local error, unavailable capability, unknown effect, cancellation and corrupt fixture with redacted context.

## Local decision v1

On transport timeout keep a submitted request pending until authoritative status arrives. Preserve separate typed errors for unsent, corrupt and cancelled input.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `pending`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn pending(sent: bool, reply: bool) -> bool {
    sent && !reply
}
#[test]
fn example() {
    assert_eq!(pending(true, false), true);
    assert_eq!(pending(false, false), false);
}
```

## Acceptance

**ZIP-SDK-ERROR-T01.** Timeout after dispatch remains unknown.
