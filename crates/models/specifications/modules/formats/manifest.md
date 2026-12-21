# Portable manifest representation

**ZIP-MODELS-FORMATS-MANIFEST-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/formats/manifest.rs`

## Required implementation behavior

Decode version, canonical asset references, digests and constraints, rejecting unknown required fields. Verify exact signed bytes before trust.

## Decision and ownership

Decode only bounded metadata before trust. Reject absolute, empty, dot and parent segments, backslashes and conflicting normalized references. Bind each unique shard ID to its exact length and digest. Verify the original signed representation.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Accept,
    UnsupportedSchema,
    InvalidPath,
    Duplicate,
    Untrusted,
}
pub(crate) fn asset_entry(
    schema_known: bool,
    required_known: bool,
    safe_relative: bool,
    unique_id: bool,
    signed_bytes_verified: bool,
) -> Decision {
    if !schema_known || !required_known {
        return Decision::UnsupportedSchema;
    }
    if !safe_relative {
        return Decision::InvalidPath;
    }
    if !unique_id {
        return Decision::Duplicate;
    }
    if !signed_bytes_verified {
        return Decision::Untrusted;
    }
    Decision::Accept
}
#[test]
fn check_asset_entry() {
    assert_eq!(asset_entry(true, true, true, true, true), Decision::Accept);
    assert_eq!(
        asset_entry(true, true, false, true, true),
        Decision::InvalidPath
    );
    assert_eq!(
        asset_entry(true, true, true, false, true),
        Decision::Duplicate
    );
}
```

## Acceptance

**ZIP-MODELS-FORMATS-MANIFEST-T01.** Path traversal and conflicting shard identifiers are rejected.
