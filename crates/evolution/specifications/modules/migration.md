# Reviewed evolution migration

**ZIP-EVOLUTION-MIGRATION-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/migration.rs`

## Required implementation behavior

Stage validated compatible changes, verify state and qualified recovery under explicit scope; retain baseline until evidence permits transition.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait MigrationDecision { fn stage(&self, schema: Key, supported: &[Key], recovery: Key, verified: bool) -> core::result::Result<Key, Fault>; }`

Check persisted schema membership before staging. Unknown schema yields Unsupported. Require a qualified recovery pin and verified staged state before returning the recovery key. Failed verification yields RecoveryBlocked. Keep the old generation.

## Acceptance

**ZIP-EVOLUTION-MIGRATION-T01.** Unknown persisted schema blocks activation.

Present schema V3 when only V1 and V2 are readable. Expect Unsupported and no selector change.

Isolated predicate example for this fixture

```rust
#[test]
fn migration_case() {
    assert!(![1, 2].contains(&3));
}
```
