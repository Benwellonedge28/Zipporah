# Deterministic in-memory backend

**ZIP-STORAGE-BACKENDS-MEMORY-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/backends/memory.rs`

## Required implementation behavior

Maintain immutable generations and one writer; commit validates revision and swaps complete state. Advertise no disk durability and refuse production persistence capability.

## Decision and failure order

Capture an immutable generation under a short read guard. Validate and construct the entire successor under the single writer. Publish only after all checks succeed. Retain the previous view while readers hold it and charge retained generations to the admitted budget.

## Decision contract

Under the writer lock compare the captured revision with the current one. Charge old and new allocations together. Swap a single immutable root at current plus one, drop the lock, then release a generation only after its last reader exits.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    persistent: bool,
    snapshot: u64,
    current: u64,
    retained_bytes: u64,
    new_bytes: u64,
    ceiling: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Conflict,
    Overflow,
    Quota,
    Unsupported,
}
#[derive(Debug, Eq, PartialEq)]
struct SwapGeneration;
fn decide(
    Observation {
        persistent,
        snapshot,
        current,
        retained_bytes,
        new_bytes,
        ceiling,
    }: Observation,
) -> Result<SwapGeneration, StorageError> {
    if persistent {
        return Err(StorageError::Unsupported);
    }
    if snapshot != current {
        return Err(StorageError::Conflict);
    }
    if current == u64::MAX {
        return Err(StorageError::Overflow);
    }
    if retained_bytes
        .checked_add(new_bytes)
        .is_none_or(|n| n > ceiling)
    {
        return Err(StorageError::Quota);
    }
    Ok(SwapGeneration)
}
#[test]
fn decisions() {
    let valid = Observation {
        persistent: false,
        snapshot: 3,
        current: 3,
        retained_bytes: 8,
        new_bytes: 4,
        ceiling: 12,
    };
    assert_eq!(decide(valid), Ok(SwapGeneration));
    assert_eq!(
        decide(Observation {
            persistent: true,
            ..valid
        }),
        Err(StorageError::Unsupported)
    );
    assert_eq!(
        decide(Observation {
            current: 4,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            current: u64::MAX,
            snapshot: u64::MAX,
            ..valid
        }),
        Err(StorageError::Overflow)
    );
    assert_eq!(
        decide(Observation {
            new_bytes: 5,
            ..valid
        }),
        Err(StorageError::Quota)
    );
}
```

## Acceptance

**ZIP-STORAGE-BACKENDS-MEMORY-T01.** Snapshot stays stable concurrent with commit. Crash durability gate rejects this backend.

Hold a snapshot through a successful commit and a rejected stale write. Compare both generations and verify the failed write allocates no event sequence.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_006_snapshot` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
