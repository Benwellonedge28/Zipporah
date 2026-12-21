# Distribution license gate

**ZIP-MODELS-LICENSING-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/licensing.rs`

## Required implementation behavior

Track source license evidence, version, usage restrictions and unknown state. Permit local or export only under applicable documented policy and scope.

## Decision and ownership

Resolve license version and evidence against the requested operation, recipient, destination and jurisdiction policy. Treat an expired determination as unknown. Cache the decision only for that scope and policy revision.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    AllowUse,
    LicenseRestricted,
}
pub(crate) fn permitted(
    known: bool,
    policy_current: bool,
    exporting: bool,
    local_ok: bool,
    export_ok: bool,
) -> Decision {
    if !known || !policy_current {
        return Decision::LicenseRestricted;
    }
    if exporting && !export_ok {
        return Decision::LicenseRestricted;
    }
    if !exporting && !local_ok {
        return Decision::LicenseRestricted;
    }
    Decision::AllowUse
}
#[test]
fn check_permitted() {
    assert_eq!(
        permitted(true, true, false, true, false),
        Decision::AllowUse
    );
    assert_eq!(
        permitted(true, true, true, true, false),
        Decision::LicenseRestricted
    );
    assert_eq!(
        permitted(false, true, true, true, true),
        Decision::LicenseRestricted
    );
}
```

## Acceptance

**ZIP-MODELS-LICENSING-T01.** Unknown distribution terms block export independently of file integrity.
