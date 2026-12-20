# Digest and reference validation

**ZIP-STORAGE-INTEGRITY-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/integrity.rs`

## Required implementation behavior

verify_object(expected: ObjectRef, reader: BoundedReader) -> Result<VerifiedObject, StorageError>. Charge bytes and reject wrong digest, length or trailing bytes. Use streaming hashing and do not expose verified handle prematurely.

## Decision and failure order

Check the declared length against admission before reading. Track consumed bytes with checked addition. Require exact length and end of stream before final digest comparison. Truncation, surplus and mismatch are Corrupt with distinct internal reasons. A read fault is Io.

## Acceptance

**ZIP-STORAGE-INTEGRITY-T01.** Corrupt byte, truncation, extra byte and valid object fixtures produce distinct outcomes as designed.

Feed a valid object in one-byte chunks, then remove one byte, append one byte and flip one byte in separate runs. Only the valid input can yield a verified handle.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
