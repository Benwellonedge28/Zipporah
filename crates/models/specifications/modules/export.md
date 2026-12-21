# Scoped model export

**ZIP-MODELS-EXPORT-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/export.rs`

## Required implementation behavior

Verify license permits destination/use, pin exact digest and stage bounded manifest and assets. Require separately approved destination.

## Decision and ownership

Preflight total manifest and asset bytes, then copy from pinned handles into private destination staging. Recheck destination generation, license and digest set at publication. Reconcile a lost acknowledgement by export identity.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    PublishOnce,
    LicenseRestricted,
    Denied,
    Mismatch,
}
pub(crate) fn publish(
    license_known: bool,
    distribution_allowed: bool,
    destination_live: bool,
    pin_valid: bool,
    stage_verified: bool,
) -> Decision {
    if !license_known || !distribution_allowed {
        return Decision::LicenseRestricted;
    }
    if !destination_live {
        return Decision::Denied;
    }
    if !pin_valid || !stage_verified {
        return Decision::Mismatch;
    }
    Decision::PublishOnce
}
#[test]
fn check_publish() {
    assert_eq!(publish(true, true, true, true, true), Decision::PublishOnce);
    assert_eq!(
        publish(false, true, true, true, true),
        Decision::LicenseRestricted
    );
    assert_eq!(publish(true, true, false, true, true), Decision::Denied);
}
```

## Acceptance

**ZIP-MODELS-EXPORT-T01.** Unknown model license cannot be exported.
