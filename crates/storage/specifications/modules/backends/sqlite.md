# Optional relational adapter

**ZIP-STORAGE-BACKENDS-SQLITE-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/backends/sqlite.rs`

## Required implementation behavior

Map logical keys to binary values using parameterized statements. Configure one writer and qualified durability mode. Transactions stage all state/outbox/receipt writes; unavailable guarantees disable writes.

## Decision and failure order

Bind encoded keys as binary values. Check effective durability and locking settings before accepting writes. A busy writer respects the admitted deadline. Roll back the complete transaction on constraint failure. Classify ambiguous commit separately from lock contention.

## Acceptance

**ZIP-STORAGE-BACKENDS-SQLITE-T01.** Exercise contention, rollback on constraint failure, byte-order key scans and cross-backend conformance.

Force a uniqueness violation after staging a record. Verify no visible outbox or receipt. Compare unsigned binary ordering across the 255 to 256 boundary.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_010_key_order` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
