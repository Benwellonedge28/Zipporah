# Embedded durable backend

**ZIP-STORAGE-BACKENDS-REDB-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/backends/redb.rs`

## Required implementation behavior

Use one qualified redb writer and versioned keyspace. Open known format read-only before obtaining write access. Transaction writes state, outbox and receipt in same durable commit. Batch and value limits enforced before calls.

## Decision and failure order

Open the existing format without creating tables. Validate compatibility and writer exclusivity before enabling writes. Commit record changes, references, outbox and receipt as one unit. A sync error after submission requires UnknownCommit unless abort is proven.

## Acceptance

**ZIP-STORAGE-BACKENDS-REDB-T01.** Power-loss fixture validates before/after commit atomicity and wrong schema denies modification.

Kill the writer on either side of the durability boundary. Reopen under a fresh fence. Compare receipts, event sequences and links as one set before retry.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_009_cancel` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

See the [disk test procedure](../../../../../contracts/acceptance/storage/disk/README.md) for the process interruption cases, exact observations and limits of the single-object fixture.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
