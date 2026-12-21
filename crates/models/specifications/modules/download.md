# Resumable admitted model download

**ZIP-MODELS-DOWNLOAD-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/download.rs`

## Required implementation behavior

Authorize origin and byte budget, persist expected digest/length and validator, stage private partial bytes. Revalidate range and ETag before resume; verify before promotion.

## Decision and ownership

Pin origin, strong ETag, total length, immutable digest and file identity. Rehash the recorded prefix and require exact Content-Range start and total. On restart isolate the old object and create a new empty stage at offset zero. Sync bytes before advancing the cursor. Verify the entire file before publication.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Append,
    Denied,
    RestartFresh,
    Quarantine,
    Verify,
}
pub(crate) fn resume(
    origin_allowed: bool,
    validator_matches: bool,
    prefix_valid: bool,
    range_matches: bool,
    partial_bytes: u64,
    expected_bytes: u64,
) -> Decision {
    if !origin_allowed {
        return Decision::Denied;
    }
    if !validator_matches || !range_matches {
        return Decision::RestartFresh;
    }
    if !prefix_valid || partial_bytes > expected_bytes {
        return Decision::Quarantine;
    }
    if partial_bytes == expected_bytes {
        return Decision::Verify;
    }
    Decision::Append
}
#[test]
fn check_resume() {
    assert_eq!(resume(true, true, true, true, 4, 8), Decision::Append);
    assert_eq!(
        resume(true, false, true, true, 4, 8),
        Decision::RestartFresh
    );
    assert_eq!(resume(true, true, false, true, 4, 8), Decision::Quarantine);
    assert_eq!(resume(true, true, true, true, 8, 8), Decision::Verify);
}
```

## Acceptance

**ZIP-MODELS-DOWNLOAD-T01.** Changed ETag invalidates partial file and never reaches Ready without full verification.
