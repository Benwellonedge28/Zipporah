# Opt-in provider configuration

**ZIP-PROVIDERS-MANIFEST-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/manifest.rs`

## Required implementation behavior

Pin capability and endpoint metadata, admitted limits and opaque credential refs. Reject unknown required fields and unqualified overrides.

## Decision and ownership

Reject duplicate keys before staging. Pin descriptor version and audience. Retain only opaque credential references.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Stage,
    Denied,
    Invalid,
    Budget,
    Unavailable,
}
pub(crate) fn validate(
    known_required: bool,
    raw_secret: bool,
    limits_known: bool,
    endpoint_qualified: bool,
) -> Decision {
    if raw_secret {
        return Decision::Denied;
    }
    if !known_required {
        return Decision::Invalid;
    }
    if !limits_known {
        return Decision::Budget;
    }
    if !endpoint_qualified {
        return Decision::Unavailable;
    }
    Decision::Stage
}
#[test]
fn check_validate() {
    assert_eq!(validate(true, false, true, true), Decision::Stage);
    assert_eq!(validate(true, true, true, true), Decision::Denied);
}
```

## Acceptance

**ZIP-PROVIDERS-MANIFEST-T01.** Manifest with raw credential is rejected.
