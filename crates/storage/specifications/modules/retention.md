# Pinned generation protection

**ZIP-STORAGE-RETENTION-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/retention.rs`

## Required implementation behavior

plan_prune(cutoff: Timestamp, view: ReferenceSnapshot) -> Result<PrunePlan, StorageError>. Filter retained/pinned/reachable objects first. Recheck generation and references before delete; partial deletion yields per-item cleanup receipt.

## Decision and failure order

Under the object gate recheck generation, grace, links, pins and retention holds. Mark deleting before unlinking. A later link must fail. Sync the directory before recording completion. On interruption retain the marker for reconciliation.

## Acceptance

**ZIP-STORAGE-RETENTION-T01.** An object pinned after plan is not deleted; expired unreferenced object is collected only after configured grace.

Run both link-first and mark-first interleavings. Crash after unlink before directory sync. Verify recovery records completion only after durable absence.

The [offline model](../../../../contracts/acceptance/storage/model.rs) exercises `fix_003_collection` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
