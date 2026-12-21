# Stable provider identity

**ZIP-PROVIDERS-PROVIDER-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/provider.rs`

## Required implementation behavior

Bind name, qualified adapter/version, endpoint fingerprint, scope and advertised qualified capabilities. Endpoint change requires revalidation.

## Decision and ownership

Compare build and endpoint fingerprint before session reuse. Changes invalidate cached credentials and capabilities.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Reuse,
    Denied,
    Revalidate,
}
pub(crate) fn identity(same_adapter: bool, same_endpoint: bool, same_scope: bool) -> Decision {
    if !same_scope {
        return Decision::Denied;
    }
    if !same_adapter || !same_endpoint {
        return Decision::Revalidate;
    }
    Decision::Reuse
}
#[test]
fn check_identity() {
    assert_eq!(identity(true, true, true), Decision::Reuse);
    assert_eq!(identity(true, false, true), Decision::Revalidate);
}
```

## Acceptance

**ZIP-PROVIDERS-PROVIDER-T01.** Reused name cannot inherit old credentials or scope.
