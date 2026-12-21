# Durable pending operation log

**ZIP-STORAGE-RECOVERY-JOURNAL-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/recovery/journal.rs`

## Required implementation behavior

Persist intent ID, target revision, staged artifact refs and phase before externally visible transition. Enforce allowed phase edges and monotonic sequence. Unknown outcomes stay pending.

## Decision and failure order

Persist intent before submission and fence each append on prior sequence and operation identity. Advance from prepared to submitted to resolved. A pre-submission abort requires proof of no submission. Unknown stays submitted. Exact duplicate append is idempotent. Reject changed input under an existing identity.

## Decision contract

Check exact duplicate bytes at the requested sequence first and return the stored receipt without appending. For a new append use phase 0 prepared, 1 submitted, 2 resolved and 3 aborted. Proof means an authoritative outcome for resolution or proof of no submission for abort. Keep submitted entries pending until resolved.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    same_id: bool,
    same_payload: bool,
    prior_seq: u64,
    next_seq: u64,
    prior_phase: u64,
    next_phase: u64,
    proven: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Conflict,
    InvalidRequest,
    UnknownCommit,
}
#[derive(Debug, Eq, PartialEq)]
struct AppendTransition;
fn decide(
    Observation {
        same_id,
        same_payload,
        prior_seq,
        next_seq,
        prior_phase,
        next_phase,
        proven,
    }: Observation,
) -> Result<AppendTransition, StorageError> {
    if !same_id || !same_payload {
        return Err(StorageError::Conflict);
    }
    if prior_seq.checked_add(1) != Some(next_seq) {
        return Err(StorageError::Conflict);
    }
    if !matches!((prior_phase, next_phase), (0, 1) | (1, 2) | (0, 3)) {
        return Err(StorageError::InvalidRequest);
    }
    if next_phase == 2 && !proven {
        return Err(StorageError::UnknownCommit);
    }
    if next_phase == 3 && !proven {
        return Err(StorageError::InvalidRequest);
    }
    Ok(AppendTransition)
}
#[test]
fn decisions() {
    let valid = Observation {
        same_id: true,
        same_payload: true,
        prior_seq: 6,
        next_seq: 7,
        prior_phase: 1,
        next_phase: 2,
        proven: true,
    };
    assert_eq!(decide(valid), Ok(AppendTransition));
    assert_eq!(
        decide(Observation {
            same_payload: false,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            next_seq: 9,
            ..valid
        }),
        Err(StorageError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            prior_phase: 0,
            ..valid
        }),
        Err(StorageError::InvalidRequest)
    );
    assert_eq!(
        decide(Observation {
            proven: false,
            ..valid
        }),
        Err(StorageError::UnknownCommit)
    );
    assert_eq!(
        decide(Observation {
            prior_phase: 0,
            next_phase: 3,
            proven: false,
            ..valid
        }),
        Err(StorageError::InvalidRequest)
    );
}
```

## Acceptance

**ZIP-STORAGE-RECOVERY-JOURNAL-T01.** Crash after intent record preserves enough identity to distinguish commit from missing effect.

Crash between durable submission intent and provider response. Reopen twice, reconcile once and reject a changed digest. Verify no second effect or sequence gap.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_005_replay` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
