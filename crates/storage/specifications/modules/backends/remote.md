# Optional remote storage adapter

**ZIP-STORAGE-BACKENDS-REMOTE-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/backends/remote.rs`

## Required implementation behavior

Negotiate scope, capability, durability and conditional mutations before use. Require explicit egress per workspace and classify unknown acknowledgements by durable operation ID. Avoid relying on enumeration of eventually consistent listings for confirmation.

## Decision and failure order

Require fresh scope and egress admission before resolving the endpoint. Verify conditional write and read consistency guarantees. After timeout query the exact operation identity. A stale listing or rewound history cannot prove absence.

## Decision contract

Resolve only an approved endpoint. A reply means a verified durable acknowledgement. Otherwise require a direct read at the scoped operation key and compare its input fingerprint. Absence after timeout leaves the operation unresolved, including when listing reports an empty prefix.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    egress: bool,
    conditional: bool,
    consistent_read: bool,
    reply: bool,
    exact_receipt: bool,
    same_input: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Conflict,
    InvalidLease,
    UnknownCommit,
    Unsupported,
}
#[derive(Debug, Eq, PartialEq)]
struct UseExactReceipt;
fn decide(
    Observation {
        egress,
        conditional,
        consistent_read,
        reply,
        exact_receipt,
        same_input,
    }: Observation,
) -> Result<UseExactReceipt, StorageError> {
    if !egress {
        return Err(StorageError::InvalidLease);
    }
    if !conditional || !consistent_read {
        return Err(StorageError::Unsupported);
    }
    if !reply && !exact_receipt {
        return Err(StorageError::UnknownCommit);
    }
    if !same_input {
        return Err(StorageError::Conflict);
    }
    Ok(UseExactReceipt)
}
#[test]
fn decisions() {
    let valid = Observation {
        egress: true,
        conditional: true,
        consistent_read: true,
        reply: false,
        exact_receipt: true,
        same_input: true,
    };
    assert_eq!(decide(valid), Ok(UseExactReceipt));
    assert_eq!(
        decide(Observation {
            egress: false,
            ..valid
        }),
        Err(StorageError::InvalidLease)
    );
    assert_eq!(
        decide(Observation {
            conditional: false,
            ..valid
        }),
        Err(StorageError::Unsupported)
    );
    assert_eq!(
        decide(Observation {
            exact_receipt: false,
            ..valid
        }),
        Err(StorageError::UnknownCommit)
    );
    assert_eq!(
        decide(Observation {
            same_input: false,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
}
```

## Acceptance

**ZIP-STORAGE-BACKENDS-REMOTE-T01.** Lost acknowledgement triggers exact-key reconciliation; offline mode emits no network request.

Return an empty listing and a matching point receipt, then an unavailable point read. Require committed then unresolved outcomes with no duplicate submission.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_005_replay` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
