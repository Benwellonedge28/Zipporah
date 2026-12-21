# Typed assignment client

**ZIP-SDK-ASSIGNMENTS-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/assignments.rs`

## Required implementation behavior

Expose scoped create/read/transition requests with IDs, revision guards and safe mutation receipts.

## Local decision v1

Permit a repeat only for a proven unsent command with a supported stable key. A lost response requires receipt reconciliation even for create.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `retry_create`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn retry_create(sent: bool, receipt: bool, idempotent: bool) -> bool {
    !sent && !receipt && idempotent
}
#[test]
fn example() {
    assert_eq!(retry_create(false, false, true), true);
    assert_eq!(retry_create(true, false, true), false);
}
```

## Acceptance

**ZIP-SDK-ASSIGNMENTS-T01.** Lost response requires reconciliation, not automatic second create.
