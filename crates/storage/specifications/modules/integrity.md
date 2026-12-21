# Digest and reference validation

**ZIP-STORAGE-INTEGRITY-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/integrity.rs`

## Required implementation behavior

verify_object(expected: ObjectRef, reader: BoundedReader) -> Result<VerifiedObject, StorageError>. Charge bytes and reject wrong digest, length or trailing bytes. Use streaming hashing and do not expose verified handle prematurely.

## Decision and failure order

Check the declared length against admission before reading. Track consumed bytes with checked addition. Require exact length and end of stream before final digest comparison. Truncation, surplus and mismatch are Corrupt with distinct internal reasons. A read fault is Io.

## Decision contract

Stop at the expected length and require a separately budgeted EOF probe before finalizing. A trailing byte, short read and digest mismatch are distinct internal observations. All yield Corrupt without leaking bytes to an unauthorized caller.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    expected: u64,
    admitted: u64,
    observed: u64,
    digest_matches: bool,
    eof: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Corrupt,
    Quota,
}
#[derive(Debug, Eq, PartialEq)]
struct IssueVerifiedHandle;
fn decide(
    Observation {
        expected,
        admitted,
        observed,
        digest_matches,
        eof,
    }: Observation,
) -> Result<IssueVerifiedHandle, StorageError> {
    if expected > admitted {
        return Err(StorageError::Quota);
    }
    if observed != expected {
        return Err(StorageError::Corrupt);
    }
    if !eof {
        return Err(StorageError::Corrupt);
    }
    if !digest_matches {
        return Err(StorageError::Corrupt);
    }
    Ok(IssueVerifiedHandle)
}
#[test]
fn decisions() {
    let valid = Observation {
        expected: 12,
        admitted: 12,
        observed: 12,
        digest_matches: true,
        eof: true,
    };
    assert_eq!(decide(valid), Ok(IssueVerifiedHandle));
    assert_eq!(
        decide(Observation {
            admitted: 11,
            ..valid
        }),
        Err(StorageError::Quota)
    );
    assert_eq!(
        decide(Observation {
            observed: 11,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
    assert_eq!(
        decide(Observation {
            eof: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
    assert_eq!(
        decide(Observation {
            digest_matches: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
}
```

## Acceptance

**ZIP-STORAGE-INTEGRITY-T01.** Corrupt byte, truncation, extra byte and valid object fixtures produce distinct outcomes as designed.

Feed a valid object in one-byte chunks, then remove one byte, append one byte and flip one byte in separate runs. Only the valid input can yield a verified handle.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.
