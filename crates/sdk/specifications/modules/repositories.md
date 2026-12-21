# Pinned repository client

**ZIP-SDK-REPOSITORIES-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/repositories.rs`

## Required implementation behavior

Require stable repository ID and revision for review, support writes only as scoped typed requests with reconcile fields.

## Local decision v1

Compare the exact reviewed snapshot and freshly resolved head under the pinned repository ID. Submit with the same expected head and conflict on drift.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `push`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn push(reviewed: [u8; 32], head: [u8; 32], scope: bool) -> bool {
    scope && reviewed == head
}
#[test]
fn example() {
    assert_eq!(push([3; 32], [3; 32], true), true);
    assert_eq!(push([3; 32], [2; 32], true), false);
}
```

## Acceptance

**ZIP-SDK-REPOSITORIES-T01.** Old approval for different reviewed head cannot push.
