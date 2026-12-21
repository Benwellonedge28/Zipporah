# Versioned model manifest

**ZIP-MODELS-MANIFEST-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/manifest.rs`

## Required implementation behavior

Pin shard digest/length, formats, tokenizer, expected capabilities, license metadata and provenance. Validate schema before file access.

## Decision and ownership

Require nonempty shard list, name, revision, format, tokenizer, capability set, source, license and minimum hardware fields. Reject duplicate normalized paths. Sum asset lengths with checked arithmetic before opening any asset.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    ResolveAssets,
    UnsupportedSchema,
    Duplicate,
    Invalid,
    Budget,
}
pub(crate) fn validate_manifest(
    schema: u64,
    unique_paths: bool,
    all_digests: bool,
    metadata_complete: bool,
    total_bytes: u64,
    limit_bytes: u64,
) -> Decision {
    if schema != 1 {
        return Decision::UnsupportedSchema;
    }
    if !unique_paths {
        return Decision::Duplicate;
    }
    if !all_digests || !metadata_complete {
        return Decision::Invalid;
    }
    if total_bytes > limit_bytes {
        return Decision::Budget;
    }
    Decision::ResolveAssets
}
#[test]
fn check_validate_manifest() {
    assert_eq!(
        validate_manifest(1, true, true, true, 8, 8),
        Decision::ResolveAssets
    );
    assert_eq!(
        validate_manifest(1, false, true, true, 8, 8),
        Decision::Duplicate
    );
    assert_eq!(
        validate_manifest(2, true, true, true, 8, 8),
        Decision::UnsupportedSchema
    );
}
```

## Acceptance

**ZIP-MODELS-MANIFEST-T01.** Duplicate shard path and unknown schema reject before allocation.
