# Backend selection boundary

**ZIP-STORAGE-BACKENDS-MOD-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/backends/mod.rs`

## Required implementation behavior

Map approved backend IDs to adapters only after capability validation. Keep backend-specific storage types outside public domain DTOs and differentiate unsupported from unavailable.

## Decision and failure order

Resolve backend identity before opening a path. A missing feature or capability is Unsupported. Failure to open an otherwise qualified device is Io. A damaged selector is RecoveryRequired. No error path may silently switch engines.

## Decision contract

Use the exact configured backend and schema range as lookup key. Check compiled feature and capability evidence before opening any device. Preserve the selector for offline repair on failure.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    registered: bool,
    feature: bool,
    qualified: bool,
    selector_valid: bool,
    available: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Io,
    RecoveryRequired,
    Unsupported,
}
#[derive(Debug, Eq, PartialEq)]
struct OpenSelected;
fn decide(
    Observation {
        registered,
        feature,
        qualified,
        selector_valid,
        available,
    }: Observation,
) -> Result<OpenSelected, StorageError> {
    if !registered || !feature || !qualified {
        return Err(StorageError::Unsupported);
    }
    if !selector_valid {
        return Err(StorageError::RecoveryRequired);
    }
    if !available {
        return Err(StorageError::Io);
    }
    Ok(OpenSelected)
}
#[test]
fn decisions() {
    let valid = Observation {
        registered: true,
        feature: true,
        qualified: true,
        selector_valid: true,
        available: true,
    };
    assert_eq!(decide(valid), Ok(OpenSelected));
    assert_eq!(
        decide(Observation {
            registered: false,
            ..valid
        }),
        Err(StorageError::Unsupported)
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
            available: false,
            ..valid
        }),
        Err(StorageError::Io)
    );
}
```

## Acceptance

**ZIP-STORAGE-BACKENDS-MOD-T01.** New or unknown backend ID cannot silently activate memory storage.

Use an unknown ID, disabled feature, unreadable device and invalid selector. Record which adapter was opened and assert no fallback writer.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.
