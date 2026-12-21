# Qualified reversible promotion

**ZIP-EVOLUTION-ROLLBACK-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/rollback.rs`

## Required implementation behavior

Require compatible previously verified state and distinct authority before rollback. Record actual effect and reconcile incomplete outcomes.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait RollbackDecision { fn restore(&self, target: Key, qualified: bool, compatible: bool, distinct_grant: bool, unresolved: bool) -> core::result::Result<Key, Fault>; }`

Require fresh rollback authority and compatible verified recovery material. Reject unresolved prior effects as RecoveryBlocked pending reconciliation. Return the exact target for normal deployment controls.

## Acceptance

**ZIP-EVOLUTION-ROLLBACK-T01.** Rollback without qualified recovery material remains blocked.

Supply a distinct grant but no verified recovery artifact. Expect RecoveryBlocked with the active selector unchanged.

Isolated predicate example for this fixture

```rust
#[test]
fn rollback_case() {
    let rollback = |grant: bool, verified: bool| grant && verified;
    assert!(!rollback(true, false));
}
```
