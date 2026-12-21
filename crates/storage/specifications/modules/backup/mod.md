# Backup authority boundary

**ZIP-STORAGE-BACKUP-MOD-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/backup/mod.rs`

## Required implementation behavior

Expose snapshot, restore and verification as separate ports. Creating a backup does not authorize transfer or activation of restored data.

## Decision and failure order

Validate capture, export, verification and activation authority separately. A manifest proves neither permission nor current selector ownership. Recheck the expected epoch under the installation fence before activation.

## Decision contract

Run specifically for activation. A capture-only or export-only token fails the first check. Compare the verified manifest at the selector fence and hand the matching generation to restore. Keep the prior generation until explicit retirement.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    activation_grant: bool,
    verified: bool,
    expected_epoch: u64,
    actual_epoch: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Conflict,
    Corrupt,
    InvalidLease,
}
#[derive(Debug, Eq, PartialEq)]
struct PermitCutoverCheck;
fn decide(
    Observation {
        activation_grant,
        verified,
        expected_epoch,
        actual_epoch,
    }: Observation,
) -> Result<PermitCutoverCheck, StorageError> {
    if !activation_grant {
        return Err(StorageError::InvalidLease);
    }
    if !verified {
        return Err(StorageError::Corrupt);
    }
    if expected_epoch != actual_epoch {
        return Err(StorageError::Conflict);
    }
    Ok(PermitCutoverCheck)
}
#[test]
fn decisions() {
    let valid = Observation {
        activation_grant: true,
        verified: true,
        expected_epoch: 4,
        actual_epoch: 4,
    };
    assert_eq!(decide(valid), Ok(PermitCutoverCheck));
    assert_eq!(
        decide(Observation {
            activation_grant: false,
            ..valid
        }),
        Err(StorageError::InvalidLease)
    );
    assert_eq!(
        decide(Observation {
            verified: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
    assert_eq!(
        decide(Observation {
            actual_epoch: 5,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
}
```

## Acceptance

**ZIP-STORAGE-BACKUP-MOD-T01.** A backup grant cannot replace the active database selector.

Submit a valid archive with capture-only authority. Verify no selector write and no epoch advance. Repeat with activation authority and stale epoch.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_007_restore` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

See the [disk test procedure](../../../../../contracts/acceptance/storage/disk/README.md) for the process interruption cases, exact observations and limits of the single-object fixture.
