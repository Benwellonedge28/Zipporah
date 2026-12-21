# Qualified revision lookup

**ZIP-MODELS-REGISTRY-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/registry.rs`

## Required implementation behavior

Index immutable model revisions and verified readiness by scope. Reject shadowed identifiers and stale epoch. Register only after admission checks.

## Decision and ownership

Enforce a unique scope and immutable ID index. Compare the manifest and provenance digest before replaying a previous receipt. Insert metadata and its index in one revision-checked transaction.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Insert,
    Denied,
    Stale,
    Conflict,
    Replay,
}
pub(crate) fn register(
    allowed: bool,
    current_epoch: bool,
    exists: bool,
    same_binding: bool,
) -> Decision {
    if !allowed {
        return Decision::Denied;
    }
    if !current_epoch {
        return Decision::Stale;
    }
    if exists && !same_binding {
        return Decision::Conflict;
    }
    if exists {
        return Decision::Replay;
    }
    Decision::Insert
}
#[test]
fn check_register() {
    assert_eq!(register(true, true, false, false), Decision::Insert);
    assert_eq!(register(true, true, true, false), Decision::Conflict);
    assert_eq!(register(true, true, true, true), Decision::Replay);
}
```

## Acceptance

**ZIP-MODELS-REGISTRY-T01.** Multiple candidates under same immutable ID cannot replace reviewed metadata.
