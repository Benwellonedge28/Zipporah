# Validated client configuration

**ZIP-SDK-CONFIGURATION-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/configuration.rs`

## Required implementation behavior

Load bounded typed endpoint/profile schemas and opaque credential refs, reject unsafe fallback and unknown keys.

## Local decision v1

Reject unknown keys during decoding. Pin the exact local endpoint or authenticated remote origin. Invalid configuration stops client creation.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `endpoint`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn endpoint(known_fields: bool, local: bool, secure: bool, approved: bool) -> bool {
    known_fields && approved && (local || secure)
}
#[test]
fn example() {
    assert_eq!(endpoint(true, true, false, true), true);
    assert_eq!(endpoint(true, false, false, true), false);
}
```

## Acceptance

**ZIP-SDK-CONFIGURATION-T01.** Invalid endpoint cannot become default remote route.
