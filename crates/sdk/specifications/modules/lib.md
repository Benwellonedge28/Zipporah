# SDK facade

**ZIP-SDK-LIB-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/lib.rs`

## Required implementation behavior

Expose typed client/request/response helpers and scoped modules. Linking creates no provider/client credentials.

## Local decision v1

Keep import and configuration separate. Return an inert factory until an explicit endpoint binding exists. Configuration alone creates no credential or connection.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `configured`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn configured(endpoint: Option<u64>, explicit: bool) -> bool {
    endpoint.is_some() && explicit
}
#[test]
fn example() {
    assert_eq!(configured(Some(2), true), true);
    assert_eq!(configured(None, false), false);
}
```

## Acceptance

**ZIP-SDK-LIB-T01.** Import changes no configuration or network state.
