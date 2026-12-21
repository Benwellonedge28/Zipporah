# Stage boundary and evidence

**ZIP-WORKFLOWS-STAGE-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/stage.rs`

## Required implementation behavior

Bind stage ID, prerequisite set, required gates, allowed steps and artifacts. Advance stage only after mandatory checks verify exact outputs.

## Decision contract

Compute the intersection of passed checks with the unique required gate set for this stage and revision. An exited process supplies no implicit checks. Under the stage fence advance once with the exact artifact references, otherwise retain the existing stage.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    prerequisites_met: bool,
    allowed_steps: bool,
    mandatory: u64,
    passed: u64,
    exact_artifacts: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    Conflict,
    Denied,
    InvalidArtifact,
}
#[derive(Debug, Eq, PartialEq)]
struct AdvanceStage;
fn decide(
    Observation {
        prerequisites_met,
        allowed_steps,
        mandatory,
        passed,
        exact_artifacts,
    }: Observation,
) -> Result<AdvanceStage, WorkflowError> {
    if !allowed_steps {
        return Err(WorkflowError::Denied);
    }
    if !prerequisites_met || passed != mandatory {
        return Err(WorkflowError::Conflict);
    }
    if !exact_artifacts {
        return Err(WorkflowError::InvalidArtifact);
    }
    Ok(AdvanceStage)
}
#[test]
fn decisions() {
    let valid = Observation {
        prerequisites_met: true,
        allowed_steps: true,
        mandatory: 3,
        passed: 3,
        exact_artifacts: true,
    };
    assert_eq!(decide(valid), Ok(AdvanceStage));
    assert_eq!(
        decide(Observation {
            allowed_steps: false,
            ..valid
        }),
        Err(WorkflowError::Denied)
    );
    assert_eq!(
        decide(Observation { passed: 2, ..valid }),
        Err(WorkflowError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            exact_artifacts: false,
            ..valid
        }),
        Err(WorkflowError::InvalidArtifact)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-STAGE-T01.** One incomplete check holds stage after process exit.
