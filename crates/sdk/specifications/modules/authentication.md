# Explicit authentication adapter

**ZIP-SDK-AUTHENTICATION-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/authentication.rs`

## Required implementation behavior

Resolve qualified credential for audience and scope only within selected client transport, keep raw secrets out of logs/state.

## Local decision v1

Only the selected transport resolves the opaque handle. Discard temporary credentials on return and expose only an authentication category on failure.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `resolve`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn resolve(audience: u64, target: u64, credential_ref: Option<u64>) -> bool {
    audience == target && credential_ref.is_some()
}
#[test]
fn example() {
    assert_eq!(resolve(1, 1, Some(8)), true);
    assert_eq!(resolve(1, 2, Some(8)), false);
}
```

## Acceptance

**ZIP-SDK-AUTHENTICATION-T01.** Client config and errors contain no bundled or raw tokens.
