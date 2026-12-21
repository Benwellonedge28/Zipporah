# Content-addressed layering

**ZIP-STORAGE-OBJECTS-MOD-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/objects/mod.rs`

## Required implementation behavior

Expose immutable object IDs, staging and verified open. Keep metadata activation separate from temporary bytes and never imply reference existence from a staged path.

## Decision and failure order

Keep staged pins distinct from committed object links. Lookup requires a scoped metadata reference in a committed view. Missing links are NotFound for an authorized reader. A live link to absent bytes is Corrupt and blocks the affected operation.

## Decision contract

Look up the exact reference in the caller snapshot. Count only reachable links at that generation. If a referenced object disappears, quarantine the affected record and report corruption without searching other tenants.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    authorized: bool,
    committed_links: u64,
    available: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Corrupt,
    InvalidLease,
    NotFound,
}
#[derive(Debug, Eq, PartialEq)]
struct OpenLinkedObject;
fn decide(
    Observation {
        authorized,
        committed_links,
        available,
    }: Observation,
) -> Result<OpenLinkedObject, StorageError> {
    if !authorized {
        return Err(StorageError::InvalidLease);
    }
    if committed_links == 0 {
        return Err(StorageError::NotFound);
    }
    if !available {
        return Err(StorageError::Corrupt);
    }
    Ok(OpenLinkedObject)
}
#[test]
fn decisions() {
    let valid = Observation {
        authorized: true,
        committed_links: 1,
        available: true,
    };
    assert_eq!(decide(valid), Ok(OpenLinkedObject));
    assert_eq!(
        decide(Observation {
            authorized: false,
            ..valid
        }),
        Err(StorageError::InvalidLease)
    );
    assert_eq!(
        decide(Observation {
            committed_links: 0,
            ..valid
        }),
        Err(StorageError::NotFound)
    );
    assert_eq!(
        decide(Observation {
            available: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
}
```

## Acceptance

**ZIP-STORAGE-OBJECTS-MOD-T01.** Attempt reading by an unpromoted reference and verify safe unavailable status.

Attempt lookup before promotion, after promotion and after linking. Only the last may succeed. Remove linked bytes in an isolated fixture and require Corrupt.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_001_publication` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

See the [disk test procedure](../../../../../contracts/acceptance/storage/disk/README.md) for the process interruption cases, exact observations and limits of the single-object fixture.
