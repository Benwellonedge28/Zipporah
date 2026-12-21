# Qualified generic repository provider

**ZIP-PROVIDERS-REPOSITORIES-GENERIC-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/repositories/generic.rs`

## Required implementation behavior

Require verified repo identity, immutable commits, scoped effects and observe/reconcile adapters for supported operations.

## Decision and ownership

Require immutable base and head plus exact operation qualification. Never emulate writes through a generic transport.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    Mismatch,
    Unsupported,
}
pub(crate) fn mutation(
    identity_pinned: bool,
    write_supported: bool,
    can_observe: bool,
    can_reconcile: bool,
) -> Decision {
    if !identity_pinned {
        return Decision::Mismatch;
    }
    if !write_supported || !can_observe || !can_reconcile {
        return Decision::Unsupported;
    }
    Decision::Prepare
}
#[test]
fn check_mutation() {
    assert_eq!(mutation(true, true, true, true), Decision::Prepare);
    assert_eq!(mutation(true, false, true, true), Decision::Unsupported);
}
```

## Acceptance

**ZIP-PROVIDERS-REPOSITORIES-GENERIC-T01.** Unsupported remote mutation remains unavailable instead of assuming Git semantics.
