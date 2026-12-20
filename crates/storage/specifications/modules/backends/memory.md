# Deterministic in-memory backend

**ZIP-STORAGE-BACKENDS-MEMORY-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/backends/memory.rs`

## Required implementation behavior

Maintain immutable generations and one writer; commit validates revision and swaps complete state. Advertise no disk durability and refuse production persistence capability.

## Decision and failure order

Capture an immutable generation under a short read guard. Validate and construct the entire successor under the single writer. Publish only after all checks succeed. Retain the previous view while readers hold it and charge retained generations to the admitted budget.

## Acceptance

**ZIP-STORAGE-BACKENDS-MEMORY-T01.** Snapshot stays stable concurrent with commit. Crash durability gate rejects this backend.

Hold a snapshot through a successful commit and a rejected stale write. Compare both generations and verify the failed write allocates no event sequence.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_006_snapshot` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
