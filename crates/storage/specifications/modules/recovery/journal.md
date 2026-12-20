# Durable pending operation log

**ZIP-STORAGE-RECOVERY-JOURNAL-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/recovery/journal.rs`

## Required implementation behavior

Persist intent ID, target revision, staged artifact refs and phase before externally visible transition. Enforce allowed phase edges and monotonic sequence. Unknown outcomes stay pending.

## Decision and failure order

Persist intent before submission and fence each append on prior sequence and operation identity. Advance from prepared to submitted to resolved. A pre-submission abort requires proof of no submission. Unknown stays submitted. Exact duplicate append is idempotent. Reject changed input under an existing identity.

## Acceptance

**ZIP-STORAGE-RECOVERY-JOURNAL-T01.** Crash after intent record preserves enough identity to distinguish commit from missing effect.

Crash between durable submission intent and provider response. Reopen twice, reconcile once and reject a changed digest. Verify no second effect or sequence gap.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_005_replay` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
