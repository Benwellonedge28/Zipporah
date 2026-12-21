# Manifest and lifecycle client

**ZIP-SDK-PLUGINS-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/plugins.rs`

## Required implementation behavior

Use negotiated plugin registry and approved install/activation operations, record actual status. No auto-install from discovered metadata.

## Local decision v1

Intersect negotiated capability, pinned registry qualification and live permission. Return unavailable for an unqualified plugin without invoking installation.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `dispatch`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn dispatch(version_ok: bool, qualified: bool, grant: bool) -> bool {
    version_ok && qualified && grant
}
#[test]
fn example() {
    assert_eq!(dispatch(true, true, true), true);
    assert_eq!(dispatch(true, false, true), false);
}
```

## Acceptance

**ZIP-SDK-PLUGINS-T01.** Unqualified plugin capability does not dispatch.
