# Observed workflow status

**ZIP-WORKFLOWS-REPORTING-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/reporting.rs`

## Required implementation behavior

Project scoped plan, verified progress, unknown effects and evidence without rerunning tasks. Distinguish skipped, failed and approved success.

## Decision contract

Read one authorized snapshot. Join evidence by distinct required node ID, keeping optional skips outside the required set. Return separate failed, skipped and pending counters even when the verified label is withheld from an authorized reader. Never schedule a node to refresh a report.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    scoped: bool,
    required: u64,
    verified: u64,
    skipped_required: u64,
    failed: u64,
    unknown: u64,
    evidence: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    Denied,
    InvalidArtifact,
    OutcomeUnknown,
}
#[derive(Debug, Eq, PartialEq)]
struct DisplayVerified;
fn decide(
    Observation {
        scoped,
        required,
        verified,
        skipped_required,
        failed,
        unknown,
        evidence,
    }: Observation,
) -> Result<DisplayVerified, WorkflowError> {
    if !scoped {
        return Err(WorkflowError::Denied);
    }
    if unknown != 0 {
        return Err(WorkflowError::OutcomeUnknown);
    }
    if failed != 0
        || skipped_required != 0
        || required == 0
        || required != verified
        || evidence != verified
    {
        return Err(WorkflowError::InvalidArtifact);
    }
    Ok(DisplayVerified)
}
#[test]
fn decisions() {
    let valid = Observation {
        scoped: true,
        required: 4,
        verified: 4,
        skipped_required: 0,
        failed: 0,
        unknown: 0,
        evidence: 4,
    };
    assert_eq!(decide(valid), Ok(DisplayVerified));
    assert_eq!(
        decide(Observation {
            scoped: false,
            ..valid
        }),
        Err(WorkflowError::Denied)
    );
    assert_eq!(
        decide(Observation {
            unknown: 1,
            ..valid
        }),
        Err(WorkflowError::OutcomeUnknown)
    );
    assert_eq!(
        decide(Observation {
            evidence: 0,
            ..valid
        }),
        Err(WorkflowError::InvalidArtifact)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-REPORTING-T01.** Empty evidence cannot be displayed as complete.
