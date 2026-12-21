# Immutable file payload adapter

**ZIP-STORAGE-BACKENDS-FILESYSTEM-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/backends/filesystem.rs`

## Required implementation behavior

Store objects in an admitted rooted directory; create private same-volume staging files, verify and sync before atomic promotion. No domain transaction is implemented by filename rename alone.

## Decision and failure order

Reserve space and create a private sibling before streaming. Under the digest gate verify an existing target before reuse. Losing the no-replace race requires reopening the winner under the same protection domain. Fence publication on directory sync failure.

## Decision contract

Run after streaming the length and digest. A target that already exists counts only after a fresh verified read under the pin. A missing directory barrier leaves an orphan candidate. Keep it unreachable and rescan under a new fence before retry.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    verified: bool,
    file_synced: bool,
    existing: bool,
    same_object: bool,
    directory_synced: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Corrupt,
    Io,
    RecoveryRequired,
}
#[derive(Debug, Eq, PartialEq)]
struct PinPromoted;
fn decide(
    Observation {
        verified,
        file_synced,
        existing,
        same_object,
        directory_synced,
    }: Observation,
) -> Result<PinPromoted, StorageError> {
    if !verified {
        return Err(StorageError::Corrupt);
    }
    if !file_synced {
        return Err(StorageError::Io);
    }
    if existing && !same_object {
        return Err(StorageError::Corrupt);
    }
    if !directory_synced {
        return Err(StorageError::RecoveryRequired);
    }
    Ok(PinPromoted)
}
#[test]
fn decisions() {
    let valid = Observation {
        verified: true,
        file_synced: true,
        existing: false,
        same_object: true,
        directory_synced: true,
    };
    assert_eq!(decide(valid), Ok(PinPromoted));
    assert_eq!(
        decide(Observation {
            verified: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
    assert_eq!(
        decide(Observation {
            file_synced: false,
            ..valid
        }),
        Err(StorageError::Io)
    );
    assert_eq!(
        decide(Observation {
            existing: true,
            same_object: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
    assert_eq!(
        decide(Observation {
            directory_synced: false,
            ..valid
        }),
        Err(StorageError::RecoveryRequired)
    );
}
```

## Acceptance

**ZIP-STORAGE-BACKENDS-FILESYSTEM-T01.** Interrupt before rename and validate no active metadata reference appears; concurrent equal digest converges.

Inject a corrupt winner between staging and promotion. Expect Corrupt, preserve existing bytes and create no link. Repeat with a valid winner and verify one physical target.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_002_duplicate` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

See the [disk test procedure](../../../../../contracts/acceptance/storage/disk/README.md) for the process interruption cases, exact observations and limits of the single-object fixture.
