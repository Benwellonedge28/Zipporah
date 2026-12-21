# Local telemetry facade

**ZIP-OBSERVABILITY-LIB-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/lib.rs`

## Required implementation behavior

Expose typed diagnostics, trace, metric and health ports. External export is opt-in and scoped.

## Local decision v1

Construction accepts an optional qualified exporter descriptor. Linking supplies no explicit activation and cannot open a session.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `enable`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn enable(explicit: bool, adapter: bool) -> bool {
    explicit && adapter
}
#[test]
fn example() {
    assert_eq!(enable(true, true), true);
    assert_eq!(enable(false, true), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-LIB-T01.** Import creates no network exporter.
