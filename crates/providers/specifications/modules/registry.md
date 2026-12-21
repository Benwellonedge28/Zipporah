# Versioned provider registry

**ZIP-PROVIDERS-REGISTRY-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/registry.rs`

## Required implementation behavior

Register approved adapters by stable ID/version, enforce quotas and retain immutable activation receipt. No implicit external registration.

## Decision and ownership

Compare descriptor digest under a registry fence. Record activation with revision. Replay consumes no slot.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Insert,
    Denied,
    Conflict,
    Replay,
    Budget,
}
pub(crate) fn activate(
    authorized: bool,
    exists: bool,
    same_revision: bool,
    slots: u64,
) -> Decision {
    if !authorized {
        return Decision::Denied;
    }
    if exists && !same_revision {
        return Decision::Conflict;
    }
    if exists {
        return Decision::Replay;
    }
    if slots == 0 {
        return Decision::Budget;
    }
    Decision::Insert
}
#[test]
fn check_activate() {
    assert_eq!(activate(true, false, false, 1), Decision::Insert);
    assert_eq!(activate(true, true, false, 1), Decision::Conflict);
}
```

## Acceptance

**ZIP-PROVIDERS-REGISTRY-T01.** Conflicting versions cannot silently replace reviewed provider.
