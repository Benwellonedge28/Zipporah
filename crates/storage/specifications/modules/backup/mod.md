# Backup authority boundary

**ZIP-STORAGE-BACKUP-MOD-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/backup/mod.rs`

## Required implementation behavior

Expose snapshot, restore and verification as separate ports. Creating a backup does not authorize transfer or activation of restored data.

## Decision and failure order

Validate capture, export, verification and activation authority separately. A manifest proves neither permission nor current selector ownership. Recheck the expected epoch under the installation fence before activation.

## Acceptance

**ZIP-STORAGE-BACKUP-MOD-T01.** A backup grant cannot replace the active database selector.

Submit a valid archive with capture-only authority. Verify no selector write and no epoch advance. Repeat with activation authority and stale epoch.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_007_restore` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

See the [disk test procedure](../../../../../contracts/acceptance/storage/disk/README.md) for the process interruption cases, exact observations and limits of the single-object fixture.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
