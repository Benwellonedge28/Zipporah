# Recovery stage boundary

**ZIP-STORAGE-RECOVERY-MOD-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/recovery/mod.rs`

## Required implementation behavior

Expose journal and reconciliation only after compatible metadata open. Recovery owns no user-facing filesystem access outside the affected store.

## Decision and failure order

Fence writers before inspecting selector and journal. Validate root identity, schema and receipt coverage before dispatch. An invalid selector requires RecoveryRequired. Keep uncertain scopes closed while unrelated validated reads proceed.

## Decision contract

Enumerate only the fenced root and compare the latest journal watermark to receipt coverage for the requested scope. Permit recovery inspection on incomplete coverage. Never initialize a replacement or activate a writer as an error fallback.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    fenced: bool,
    selector_valid: bool,
    compatible: bool,
    coverage_complete: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    InvalidLease,
    InvalidSchema,
    RecoveryRequired,
}
#[derive(Debug, Eq, PartialEq)]
struct ResumeAffectedScope;
fn decide(
    Observation {
        fenced,
        selector_valid,
        compatible,
        coverage_complete,
    }: Observation,
) -> Result<ResumeAffectedScope, StorageError> {
    if !fenced {
        return Err(StorageError::InvalidLease);
    }
    if !selector_valid {
        return Err(StorageError::RecoveryRequired);
    }
    if !compatible {
        return Err(StorageError::InvalidSchema);
    }
    if !coverage_complete {
        return Err(StorageError::RecoveryRequired);
    }
    Ok(ResumeAffectedScope)
}
#[test]
fn decisions() {
    let valid = Observation {
        fenced: true,
        selector_valid: true,
        compatible: true,
        coverage_complete: true,
    };
    assert_eq!(decide(valid), Ok(ResumeAffectedScope));
    assert_eq!(
        decide(Observation {
            fenced: false,
            ..valid
        }),
        Err(StorageError::InvalidLease)
    );
    assert_eq!(
        decide(Observation {
            selector_valid: false,
            ..valid
        }),
        Err(StorageError::RecoveryRequired)
    );
    assert_eq!(
        decide(Observation {
            compatible: false,
            ..valid
        }),
        Err(StorageError::InvalidSchema)
    );
    assert_eq!(
        decide(Observation {
            coverage_complete: false,
            ..valid
        }),
        Err(StorageError::RecoveryRequired)
    );
}
```

## Acceptance

**ZIP-STORAGE-RECOVERY-MOD-T01.** Startup never auto-reinitializes a corrupt store.

Start with an incomplete selected root and a valid previous root. Reject automatic fallback or initialization and preserve both for governed recovery.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_007_restore` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
