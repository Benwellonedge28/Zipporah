# Pinned generation protection

**ZIP-STORAGE-RETENTION-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/retention.rs`

## Required implementation behavior

plan_prune(cutoff: Timestamp, view: ReferenceSnapshot) -> Result<PrunePlan, StorageError>. Filter retained/pinned/reachable objects first. Recheck generation and references before delete; partial deletion yields per-item cleanup receipt.

## Decision and failure order

Under the object gate recheck generation, grace, links, pins and retention holds. Mark deleting before unlinking. A later link must fail. Sync the directory before recording completion. On interruption retain the marker for reconciliation.

## Decision contract

Apply per candidate under the same fence that admits references. Compute age from the trusted cutoff and last release, skipping future releases. On conflict skip the candidate and refresh the plan. A durable deletion marker excludes later pins until recovery completes.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    planned: u64,
    current: u64,
    links: u64,
    pins: u64,
    held: bool,
    age_seconds: u64,
    grace_seconds: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Conflict,
}
#[derive(Debug, Eq, PartialEq)]
struct MarkDeleting;
fn decide(
    Observation {
        planned,
        current,
        links,
        pins,
        held,
        age_seconds,
        grace_seconds,
    }: Observation,
) -> Result<MarkDeleting, StorageError> {
    if planned != current {
        return Err(StorageError::Conflict);
    }
    if links != 0 || pins != 0 || held {
        return Err(StorageError::Conflict);
    }
    if age_seconds < grace_seconds {
        return Err(StorageError::Conflict);
    }
    Ok(MarkDeleting)
}
#[test]
fn decisions() {
    let valid = Observation {
        planned: 3,
        current: 3,
        links: 0,
        pins: 0,
        held: false,
        age_seconds: 60,
        grace_seconds: 60,
    };
    assert_eq!(decide(valid), Ok(MarkDeleting));
    assert_eq!(
        decide(Observation {
            current: 4,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
    assert_eq!(
        decide(Observation { pins: 1, ..valid }),
        Err(StorageError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            age_seconds: 59,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
}
```

## Acceptance

**ZIP-STORAGE-RETENTION-T01.** An object pinned after plan is not deleted; expired unreferenced object is collected only after configured grace.

Run both link-first and mark-first interleavings. Crash after unlink before directory sync. Verify recovery records completion only after durable absence.

The [offline model](../../../../contracts/acceptance/storage/model.rs) exercises `fix_003_collection` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
