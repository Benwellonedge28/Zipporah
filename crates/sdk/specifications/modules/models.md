# Verified model client

**ZIP-SDK-MODELS-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/models.rs`

## Required implementation behavior

Request scoped registry/availability info and admitted actions under qualified version. Treat unknown readiness separately.

## Local decision v1

Missing metadata yields unknown availability and no download. Require a separate authenticated install request to change registry state.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `activate`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn activate(known: bool, ready: bool, requested: bool) -> bool {
    known && ready && requested
}
#[test]
fn example() {
    assert_eq!(activate(true, true, true), true);
    assert_eq!(activate(false, false, true), false);
}
```

## Acceptance

**ZIP-SDK-MODELS-T01.** Missing model metadata never triggers implicit download.
