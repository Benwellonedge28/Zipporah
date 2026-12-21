# Verified streaming reads

**ZIP-STORAGE-OBJECTS-BLOBS-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/objects/blobs.rs`

## Required implementation behavior

open(reference: ObjectRef, grant: ReadGrant, budget: ReadBudget) -> Result<BlobReader, StorageError>. Validate scope and existence; stream bounded bytes. Verification is final only after digest and expected length match.

## Decision and failure order

Check grant before existence. Hold the object pin through the last verified read. Treat partial data as provisional. Cancellation or early drop releases the pin and outstanding reservation without issuing a verification receipt.

## Decision contract

Open by committed scoped reference. The stream borrows a live pin, charges each chunk and passes the complete digest and EOF check to integrity. Return the final receipt once, consuming the reader. Release the pin on incomplete drop.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    read_grant: bool,
    pinned: bool,
    cancelled: bool,
    bytes_read: u64,
    expected: u64,
    verified: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Cancelled,
    Corrupt,
    InvalidLease,
    NotFound,
}
#[derive(Debug, Eq, PartialEq)]
struct FinishRead;
fn decide(
    Observation {
        read_grant,
        pinned,
        cancelled,
        bytes_read,
        expected,
        verified,
    }: Observation,
) -> Result<FinishRead, StorageError> {
    if !read_grant {
        return Err(StorageError::InvalidLease);
    }
    if !pinned {
        return Err(StorageError::NotFound);
    }
    if cancelled {
        return Err(StorageError::Cancelled);
    }
    if bytes_read != expected || !verified {
        return Err(StorageError::Corrupt);
    }
    Ok(FinishRead)
}
#[test]
fn decisions() {
    let valid = Observation {
        read_grant: true,
        pinned: true,
        cancelled: false,
        bytes_read: 8,
        expected: 8,
        verified: true,
    };
    assert_eq!(decide(valid), Ok(FinishRead));
    assert_eq!(
        decide(Observation {
            read_grant: false,
            ..valid
        }),
        Err(StorageError::InvalidLease)
    );
    assert_eq!(
        decide(Observation {
            pinned: false,
            ..valid
        }),
        Err(StorageError::NotFound)
    );
    assert_eq!(
        decide(Observation {
            cancelled: true,
            bytes_read: 4,
            ..valid
        }),
        Err(StorageError::Cancelled)
    );
    assert_eq!(
        decide(Observation {
            verified: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
}
```

## Acceptance

**ZIP-STORAGE-OBJECTS-BLOBS-T01.** Caller cancels halfway and receives no completed verification receipt.

Cancel after the first chunk and race a collector. Verify no removal while pinned, no completion receipt and exactly one release.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.
