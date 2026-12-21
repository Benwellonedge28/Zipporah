# Embedded durable backend

**ZIP-STORAGE-BACKENDS-REDB-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/backends/redb.rs`

## Required implementation behavior

Use one qualified redb writer and versioned keyspace. Open known format read-only before obtaining write access. Transaction writes state, outbox and receipt in same durable commit. Batch and value limits enforced before calls.

## Decision and failure order

Open the existing format without creating tables. Validate compatibility and writer exclusivity before enabling writes. Commit record changes, references, outbox and receipt as one unit. A sync error after submission requires UnknownCommit unless abort is proven.

## Decision contract

The first three fields describe frozen admission at submission. Include receipt and outbox mutations in the operation count. Use one immediate transaction. If a submitted transaction lacks confirmation, reconcile even if the lease has since expired. Never retry with a new ID.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    schema: u64,
    writer_current: bool,
    operations: u64,
    cap: u64,
    submitted: bool,
    immediate_confirmed: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Cancelled,
    InvalidLease,
    InvalidSchema,
    Quota,
    UnknownCommit,
}
#[derive(Debug, Eq, PartialEq)]
struct AcceptReceipt;
fn decide(
    Observation {
        schema,
        writer_current,
        operations,
        cap,
        submitted,
        immediate_confirmed,
    }: Observation,
) -> Result<AcceptReceipt, StorageError> {
    if schema != 1 {
        return Err(StorageError::InvalidSchema);
    }
    if !writer_current {
        return Err(StorageError::InvalidLease);
    }
    if operations > cap {
        return Err(StorageError::Quota);
    }
    if !submitted {
        return Err(StorageError::Cancelled);
    }
    if !immediate_confirmed {
        return Err(StorageError::UnknownCommit);
    }
    Ok(AcceptReceipt)
}
#[test]
fn decisions() {
    let valid = Observation {
        schema: 1,
        writer_current: true,
        operations: 4,
        cap: 4,
        submitted: true,
        immediate_confirmed: true,
    };
    assert_eq!(decide(valid), Ok(AcceptReceipt));
    assert_eq!(
        decide(Observation {
            schema: 2,
            submitted: false,
            ..valid
        }),
        Err(StorageError::InvalidSchema)
    );
    assert_eq!(
        decide(Observation {
            writer_current: false,
            submitted: false,
            ..valid
        }),
        Err(StorageError::InvalidLease)
    );
    assert_eq!(
        decide(Observation {
            operations: 5,
            submitted: false,
            ..valid
        }),
        Err(StorageError::Quota)
    );
    assert_eq!(
        decide(Observation {
            submitted: false,
            ..valid
        }),
        Err(StorageError::Cancelled)
    );
    assert_eq!(
        decide(Observation {
            immediate_confirmed: false,
            ..valid
        }),
        Err(StorageError::UnknownCommit)
    );
}
```

## Acceptance

**ZIP-STORAGE-BACKENDS-REDB-T01.** Power-loss fixture validates before/after commit atomicity and wrong schema denies modification.

Kill the writer on either side of the durability boundary. Reopen under a fresh fence. Compare receipts, event sequences and links as one set before retry.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_009_cancel` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

See the [disk test procedure](../../../../../contracts/acceptance/storage/disk/README.md) for the process interruption cases, exact observations and limits of the single-object fixture.
