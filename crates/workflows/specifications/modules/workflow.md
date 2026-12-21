# Workflow lifecycle root

**ZIP-WORKFLOWS-WORKFLOW-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/workflow.rs`

## Required implementation behavior

Pin immutable versioned definition and current execution, validate before activation, and store distinct planned/executing/verified outcomes.

## Decision contract

Use projection tags 0 planned, 1 executing, 2 verified for the successful path only. A new draft gets its own revision. Never update an older execution to point at it. Suspend advancement for failures, pending effects and recovery until execution supplies settled evidence.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    validated: bool,
    pinned_rev: u64,
    execution_rev: u64,
    from_state: u64,
    to_state: u64,
    evidence_complete: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    Conflict,
    InvalidArtifact,
    InvalidDefinition,
    StaleCheckpoint,
}
#[derive(Debug, Eq, PartialEq)]
struct RecordTransition;
fn decide(
    Observation {
        validated,
        pinned_rev,
        execution_rev,
        from_state,
        to_state,
        evidence_complete,
    }: Observation,
) -> Result<RecordTransition, WorkflowError> {
    if !validated {
        return Err(WorkflowError::InvalidDefinition);
    }
    if pinned_rev != execution_rev {
        return Err(WorkflowError::StaleCheckpoint);
    }
    if !matches!((from_state, to_state), (0, 1) | (1, 2)) {
        return Err(WorkflowError::Conflict);
    }
    if to_state == 2 && !evidence_complete {
        return Err(WorkflowError::InvalidArtifact);
    }
    Ok(RecordTransition)
}
#[test]
fn decisions() {
    let valid = Observation {
        validated: true,
        pinned_rev: 5,
        execution_rev: 5,
        from_state: 1,
        to_state: 2,
        evidence_complete: true,
    };
    assert_eq!(decide(valid), Ok(RecordTransition));
    assert_eq!(
        decide(Observation {
            validated: false,
            ..valid
        }),
        Err(WorkflowError::InvalidDefinition)
    );
    assert_eq!(
        decide(Observation {
            execution_rev: 6,
            ..valid
        }),
        Err(WorkflowError::StaleCheckpoint)
    );
    assert_eq!(
        decide(Observation {
            from_state: 0,
            ..valid
        }),
        Err(WorkflowError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            evidence_complete: false,
            ..valid
        }),
        Err(WorkflowError::InvalidArtifact)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-WORKFLOW-T01.** Updating draft keeps prior reviewed execution unchanged.
