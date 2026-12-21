# Typed workflow client

**ZIP-SDK-WORKFLOWS-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/workflows.rs`

## Required implementation behavior

Validate graph/schema and exact execution request; privilege and generated effects require server authority.

## Local decision v1

Compare validated schema capability masks before submitting an immutable graph. Missing bits return unsupported without scheduling. The server checks every resulting effect.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `available`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn available(required: u32, offered: u32, valid: bool) -> bool {
    valid && required & offered == required
}
#[test]
fn example() {
    assert_eq!(available(3, 7, true), true);
    assert_eq!(available(3, 1, true), false);
}
```

## Acceptance

**ZIP-SDK-WORKFLOWS-T01.** Unsupported workflow feature reports unavailable.
