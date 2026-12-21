# Gateway application composition

**ZIP-SERVER-MAIN-001 · v1.0 · Owner:** Server maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `applications/server/src/main.rs`

## Required implementation behavior

Load validated policy, runtime, listener, identity and resource ports before accepting connections. Bind loopback unless remote capability is approved and verified. Propagate startup failures.

## Local decision v1

Select loopback by default and reject startup without mandatory identity support. Verify the actual bound address and close mismatched listeners before accepting traffic.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `bind`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn bind(loopback: bool, auth: bool, remote_grant: bool, tls: bool) -> bool {
    auth && (loopback || remote_grant && tls)
}
#[test]
fn example() {
    assert!(bind(true, true, false, false));
    assert!(!bind(true, false, false, false));
    assert!(!bind(false, false, true, true));
    assert!(!bind(false, true, true, false));
    assert!(bind(false, true, true, true));
    assert_eq!(bind(false, true, false, true), false);
}
```

## Acceptance

**ZIP-SERVER-MAIN-T01.** Clean local start opens no public listener and fails closed for missing mandatory auth.
