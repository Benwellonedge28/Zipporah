# Provider adapter facade

**ZIP-PROVIDERS-LIB-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/lib.rs`

## Required implementation behavior

Expose qualified manifests, registry and request ports. Adapters activate explicitly. Linking makes no provider calls.

## Decision and ownership

Inject configuration, security and networking during activation. Metadata linking performs no I/O.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    BindPorts,
    MetadataOnly,
    ProviderMissing,
    Unavailable,
}
pub(crate) fn compose(enabled: bool, qualified: bool, requested: bool) -> Decision {
    if !requested {
        return Decision::MetadataOnly;
    }
    if !enabled {
        return Decision::ProviderMissing;
    }
    if !qualified {
        return Decision::Unavailable;
    }
    Decision::BindPorts
}
#[test]
fn check_compose() {
    assert_eq!(compose(true, true, true), Decision::BindPorts);
    assert_eq!(compose(false, false, false), Decision::MetadataOnly);
    assert_eq!(compose(false, true, true), Decision::ProviderMissing);
}
```

## Acceptance

**ZIP-PROVIDERS-LIB-T01.** Offline metadata consumer has no outbound effects.
