# Verified streaming reads

**ZIP-STORAGE-OBJECTS-BLOBS-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/objects/blobs.rs`

## Required implementation behavior

open(reference: ObjectRef, grant: ReadGrant, budget: ReadBudget) -> Result<BlobReader, StorageError>. Validate scope and existence; stream bounded bytes. Verification is final only after digest and expected length match.

## Decision and failure order

Check grant before existence. Hold the object pin through the last verified read. Treat partial data as provisional. Cancellation or early drop releases the pin and outstanding reservation without issuing a verification receipt.

## Acceptance

**ZIP-STORAGE-OBJECTS-BLOBS-T01.** Caller cancels halfway and receives no completed verification receipt.

Cancel after the first chunk and race a collector. Verify no removal while pinned, no completion receipt and exactly one release.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
