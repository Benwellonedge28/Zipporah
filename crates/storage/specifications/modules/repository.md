# Typed record repository

**ZIP-STORAGE-REPOSITORY-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/repository.rs`

## Required implementation behavior

get(snapshot: &dyn ReadSnapshot, key: &LogicalKey) -> Result<Option<RecordEnvelope>, StorageError>. Validate table and record schema, then reference digest. Mutation builders emit version-checked entries for transaction.rs.

## Decision and failure order

Read under one snapshot. Validate namespace, type, version, bounded length and digest before exposing payload. A tombstone hides content while retaining its revision for comparisons. A missing precondition cannot recreate a tombstoned key.

## Decision contract

For a read, handle absence and tombstones before decoding. Validate the envelope under the snapshot and expose only the exact type. For mutation of a present record run this decision and retain the same expected revision for the atomic write check.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    table: u64,
    expected_table: u64,
    schema: u64,
    digest_ok: bool,
    expected_revision: u64,
    current_revision: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Conflict,
    Corrupt,
    InvalidSchema,
}
#[derive(Debug, Eq, PartialEq)]
struct BuildMutation;
fn decide(
    Observation {
        table,
        expected_table,
        schema,
        digest_ok,
        expected_revision,
        current_revision,
    }: Observation,
) -> Result<BuildMutation, StorageError> {
    if table != expected_table || schema != 1 {
        return Err(StorageError::InvalidSchema);
    }
    if !digest_ok {
        return Err(StorageError::Corrupt);
    }
    if current_revision != expected_revision {
        return Err(StorageError::Conflict);
    }
    Ok(BuildMutation)
}
#[test]
fn decisions() {
    let valid = Observation {
        table: 3,
        expected_table: 3,
        schema: 1,
        digest_ok: true,
        expected_revision: 5,
        current_revision: 5,
    };
    assert_eq!(decide(valid), Ok(BuildMutation));
    assert_eq!(
        decide(Observation { table: 4, ..valid }),
        Err(StorageError::InvalidSchema)
    );
    assert_eq!(
        decide(Observation {
            digest_ok: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
    assert_eq!(
        decide(Observation {
            current_revision: 6,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
}
```

## Acceptance

**ZIP-STORAGE-REPOSITORY-T01.** A stale expected revision yields conflict; a mismatched type does not expose opaque payload.

Tombstone at revision 3 and insert with Missing alongside an unrelated write. Verify Conflict with neither write, no new receipt and no event.

The [offline model](../../../../contracts/acceptance/storage/model.rs) exercises `fix_004_tombstone` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
