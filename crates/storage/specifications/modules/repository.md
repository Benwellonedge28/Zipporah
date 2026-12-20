# Typed record repository

**ZIP-STORAGE-REPOSITORY-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/repository.rs`

## Required implementation behavior

get(snapshot: &dyn ReadSnapshot, key: &LogicalKey) -> Result<Option<RecordEnvelope>, StorageError>. Validate table and record schema, then reference digest. Mutation builders emit version-checked entries for transaction.rs.

## Decision and failure order

Read under one snapshot. Validate namespace, type, version, bounded length and digest before exposing payload. A tombstone hides content while retaining its revision for comparisons. A missing precondition cannot recreate a tombstoned key.

## Acceptance

**ZIP-STORAGE-REPOSITORY-T01.** A stale expected revision yields conflict; a mismatched type does not expose opaque payload.

Tombstone at revision 3 and insert with Missing alongside an unrelated write. Verify Conflict with neither write, no new receipt and no event.

The [offline model](../../../../contracts/acceptance/storage/model.rs) exercises `fix_004_tombstone` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
