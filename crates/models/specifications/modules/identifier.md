# Immutable model identity

**ZIP-MODELS-IDENTIFIER-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/identifier.rs`

## Required implementation behavior

Normalize provider, name, revision and content digest as typed identity. Alias resolution returns pinned immutable revision.

## Decision and ownership

Resolve aliases under one registry snapshot. Use provider ID, canonical provider-specific name, immutable revision and content digest as the key. Preserve case unless the pinned provider rules explicitly normalize it. A moved alias affects only future resolutions.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Pin,
    InvalidIdentity,
    Mismatch,
}
pub(crate) fn resolve(
    provider_known: bool,
    canonical_name: bool,
    immutable_revision: bool,
    digest_matches: bool,
) -> Decision {
    if !provider_known || !canonical_name {
        return Decision::InvalidIdentity;
    }
    if !immutable_revision || !digest_matches {
        return Decision::Mismatch;
    }
    Decision::Pin
}
#[test]
fn check_resolve() {
    assert_eq!(resolve(true, true, true, true), Decision::Pin);
    assert_eq!(resolve(true, true, true, false), Decision::Mismatch);
}
```

## Acceptance

**ZIP-MODELS-IDENTIFIER-T01.** Moving alias cannot replace weight digest of running assignment.
