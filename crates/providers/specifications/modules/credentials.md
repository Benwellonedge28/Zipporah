# Provider-bound secret references

**ZIP-PROVIDERS-CREDENTIALS-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/credentials.rs`

## Required implementation behavior

Resolve only opaque reference scoped to approved adapter, audience and operation. Never pass raw values to logs or configuration snapshots.

## Decision and ownership

Resolve through security inside the transport after redirect checks and omit tokens from evidence and diagnostics.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    ResolveOnce,
    Invalid,
    Denied,
}
pub(crate) fn credential(
    reference_only: bool,
    audience_matches: bool,
    operation_matches: bool,
    grant_live: bool,
) -> Decision {
    if !reference_only {
        return Decision::Invalid;
    }
    if !audience_matches || !operation_matches || !grant_live {
        return Decision::Denied;
    }
    Decision::ResolveOnce
}
#[test]
fn check_credential() {
    assert_eq!(credential(true, true, true, true), Decision::ResolveOnce);
    assert_eq!(credential(true, false, true, true), Decision::Denied);
}
```

## Acceptance

**ZIP-PROVIDERS-CREDENTIALS-T01.** Wrong destination cannot receive credential.
