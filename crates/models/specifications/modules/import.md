# Local staged model import

**ZIP-MODELS-IMPORT-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/import.rs`

## Required implementation behavior

Validate source scope and safe file identity, stage immutable assets, check all digests, format and license evidence, then register.

## Decision and ownership

Read through a scoped handle after byte admission. Copy to a private immutable stage while hashing. Recheck source identity and verify the staged set before publishing any registry references. Preserve the previous ready revision on failure.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    StageRecord,
    Denied,
    Stale,
    ChecksumMismatch,
    UnsupportedFormat,
    LicenseRestricted,
}
pub(crate) fn register_local(
    source_allowed: bool,
    same_file: bool,
    all_shards_valid: bool,
    format_ok: bool,
    license_ok: bool,
) -> Decision {
    if !source_allowed {
        return Decision::Denied;
    }
    if !same_file {
        return Decision::Stale;
    }
    if !all_shards_valid {
        return Decision::ChecksumMismatch;
    }
    if !format_ok {
        return Decision::UnsupportedFormat;
    }
    if !license_ok {
        return Decision::LicenseRestricted;
    }
    Decision::StageRecord
}
#[test]
fn check_register_local() {
    assert_eq!(
        register_local(true, true, true, true, true),
        Decision::StageRecord
    );
    assert_eq!(
        register_local(true, true, false, true, true),
        Decision::ChecksumMismatch
    );
}
```

## Acceptance

**ZIP-MODELS-IMPORT-T01.** Corrupt shard yields no ready registration.
