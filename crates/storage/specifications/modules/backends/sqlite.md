# Optional relational adapter

**ZIP-STORAGE-BACKENDS-SQLITE-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/backends/sqlite.rs`

## Required implementation behavior

Map logical keys to binary values using parameterized statements. Configure one writer and qualified durability mode. Transactions stage all state/outbox/receipt writes; unavailable guarantees disable writes.

## Decision and failure order

Bind encoded keys as binary values. Check effective durability and locking settings before accepting writes. A busy writer respects the admitted deadline. Roll back the complete transaction on constraint failure. Classify ambiguous commit separately from lock contention.

## Decision contract

Bind keys as BLOBs in unsigned lexicographic order. A lock timeout occurs before the write. A failed constraint requires confirmed rollback. An ambiguous rollback or lost commit acknowledgement instead enters reconciliation under the transaction ID.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    qualified: bool,
    lock_wait_ms: u64,
    deadline_ms: u64,
    constraint_ok: bool,
    commit_known: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Conflict,
    DeadlineExceeded,
    UnknownCommit,
    Unsupported,
}
#[derive(Debug, Eq, PartialEq)]
struct AcceptTransaction;
fn decide(
    Observation {
        qualified,
        lock_wait_ms,
        deadline_ms,
        constraint_ok,
        commit_known,
    }: Observation,
) -> Result<AcceptTransaction, StorageError> {
    if !qualified {
        return Err(StorageError::Unsupported);
    }
    if lock_wait_ms >= deadline_ms {
        return Err(StorageError::DeadlineExceeded);
    }
    if !constraint_ok {
        return Err(StorageError::Conflict);
    }
    if !commit_known {
        return Err(StorageError::UnknownCommit);
    }
    Ok(AcceptTransaction)
}
#[test]
fn decisions() {
    let valid = Observation {
        qualified: true,
        lock_wait_ms: 2,
        deadline_ms: 3,
        constraint_ok: true,
        commit_known: true,
    };
    assert_eq!(decide(valid), Ok(AcceptTransaction));
    assert_eq!(
        decide(Observation {
            qualified: false,
            ..valid
        }),
        Err(StorageError::Unsupported)
    );
    assert_eq!(
        decide(Observation {
            lock_wait_ms: 3,
            ..valid
        }),
        Err(StorageError::DeadlineExceeded)
    );
    assert_eq!(
        decide(Observation {
            constraint_ok: false,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            commit_known: false,
            ..valid
        }),
        Err(StorageError::UnknownCommit)
    );
}
```

## Acceptance

**ZIP-STORAGE-BACKENDS-SQLITE-T01.** Exercise contention, rollback on constraint failure, byte-order key scans and cross-backend conformance.

Force a uniqueness violation after staging a record. Verify no visible outbox or receipt. Compare unsigned binary ordering across the 255 to 256 boundary.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_010_key_order` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
