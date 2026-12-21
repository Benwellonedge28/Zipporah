# Model lifecycle errors

**ZIP-MODELS-ERROR-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/error.rs`

## Required implementation behavior

Separate invalid identity, unsupported format, failed integrity, ambiguous download, denied license, unavailable device and revoked scope. Preserve safe IDs.

## Decision and ownership

Preserve invalid identity and unsupported format at decode and device unavailability at load. Classify content only under a current grant. An ambiguous transfer requires a cursor lookup and checksum failure isolates the asset.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Verified,
    Denied,
    LicenseRestricted,
    Reconcile,
    ChecksumMismatch,
}
pub(crate) fn transfer_error(
    authorized: bool,
    license_ok: bool,
    hash_ok: bool,
    outcome_known: bool,
) -> Decision {
    if !authorized {
        return Decision::Denied;
    }
    if !license_ok {
        return Decision::LicenseRestricted;
    }
    if !outcome_known {
        return Decision::Reconcile;
    }
    if !hash_ok {
        return Decision::ChecksumMismatch;
    }
    Decision::Verified
}
#[test]
fn check_transfer_error() {
    assert_eq!(transfer_error(true, true, true, true), Decision::Verified);
    assert_eq!(
        transfer_error(true, true, false, true),
        Decision::ChecksumMismatch
    );
}
```

## Acceptance

**ZIP-MODELS-ERROR-T01.** Digest mismatch cannot be reported as a usable model.
