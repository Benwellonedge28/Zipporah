# Recovery stage boundary

**ZIP-STORAGE-RECOVERY-MOD-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/recovery/mod.rs`

## Required implementation behavior

Expose journal and reconciliation only after compatible metadata open. Recovery owns no user-facing filesystem access outside the affected store.

## Decision and failure order

Fence writers before inspecting selector and journal. Validate root identity, schema and receipt coverage before dispatch. An invalid selector requires RecoveryRequired. Keep uncertain scopes closed while unrelated validated reads proceed.

## Acceptance

**ZIP-STORAGE-RECOVERY-MOD-T01.** Startup never auto-reinitializes a corrupt store.

Start with an incomplete selected root and a valid previous root. Reject automatic fallback or initialization and preserve both for governed recovery.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_007_restore` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
