# Storage crate wiring

**ZIP-STORAGE-LIB-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/lib.rs`

## Required implementation behavior

Expose storage backend, transactions, schema, object and backup ports. Own no global database. Backends activate only by qualified feature and selected profile.

## Decision and failure order

Construction registers no implicit backend. Only the composition root can supply a qualified profile, store identity and writer lease. Keep backend handles private. Importing a type must never acquire a lock or inspect an environment variable.

## Decision contract

Compose immutable capability descriptors only. A read-only profile requires no writer. Acquire any actual handles in the backend adapter after explicit activation. Dropping an unactivated facade performs no I/O.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    qualified: bool,
    explicit_profile: bool,
    writer_present: bool,
    requested_write: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    InvalidLease,
    Unsupported,
}
#[derive(Debug, Eq, PartialEq)]
struct BuildPorts;
fn decide(
    Observation {
        qualified,
        explicit_profile,
        writer_present,
        requested_write,
    }: Observation,
) -> Result<BuildPorts, StorageError> {
    if !qualified || !explicit_profile {
        return Err(StorageError::Unsupported);
    }
    if requested_write && !writer_present {
        return Err(StorageError::InvalidLease);
    }
    Ok(BuildPorts)
}
#[test]
fn decisions() {
    let valid = Observation {
        qualified: true,
        explicit_profile: true,
        writer_present: false,
        requested_write: false,
    };
    assert_eq!(decide(valid), Ok(BuildPorts));
    assert_eq!(
        decide(Observation {
            explicit_profile: false,
            ..valid
        }),
        Err(StorageError::Unsupported)
    );
    assert_eq!(
        decide(Observation {
            requested_write: true,
            ..valid
        }),
        Err(StorageError::InvalidLease)
    );
}
```

## Acceptance

**ZIP-STORAGE-LIB-T01.** Compile the facade without a remote service or implicit file creation.

Compile a downstream consumer using the backend trait without a concrete adapter. Launch in an empty read-only working directory and assert zero attempted file creation.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.
