# Typed step effect contract

**ZIP-WORKFLOWS-STEP-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/step.rs`

## Required implementation behavior

Pin exact adapter capability, input digest, scope, lease need and error handling; seal output after observed result and reconciliation.

## Decision contract

Join attempt, plan, capability version, input digest and observed receipt under one execution ID. A changed input invalidates reuse. Keep an unresolved attempt pending and do not enqueue successors. Recheck the lease before the journal accepts the verified output.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    capability_current: bool,
    lease_current: bool,
    input_matches: bool,
    reconciled: bool,
    verified: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    Denied,
    InvalidArtifact,
    OutcomeUnknown,
    StaleCheckpoint,
    UnsupportedCapability,
}
#[derive(Debug, Eq, PartialEq)]
struct SealOutput;
fn decide(
    Observation {
        capability_current,
        lease_current,
        input_matches,
        reconciled,
        verified,
    }: Observation,
) -> Result<SealOutput, WorkflowError> {
    if !capability_current {
        return Err(WorkflowError::UnsupportedCapability);
    }
    if !lease_current {
        return Err(WorkflowError::Denied);
    }
    if !input_matches {
        return Err(WorkflowError::StaleCheckpoint);
    }
    if !reconciled {
        return Err(WorkflowError::OutcomeUnknown);
    }
    if !verified {
        return Err(WorkflowError::InvalidArtifact);
    }
    Ok(SealOutput)
}
#[test]
fn decisions() {
    let valid = Observation {
        capability_current: true,
        lease_current: true,
        input_matches: true,
        reconciled: true,
        verified: true,
    };
    assert_eq!(decide(valid), Ok(SealOutput));
    assert_eq!(
        decide(Observation {
            capability_current: false,
            ..valid
        }),
        Err(WorkflowError::UnsupportedCapability)
    );
    assert_eq!(
        decide(Observation {
            lease_current: false,
            ..valid
        }),
        Err(WorkflowError::Denied)
    );
    assert_eq!(
        decide(Observation {
            input_matches: false,
            ..valid
        }),
        Err(WorkflowError::StaleCheckpoint)
    );
    assert_eq!(
        decide(Observation {
            reconciled: false,
            ..valid
        }),
        Err(WorkflowError::OutcomeUnknown)
    );
    assert_eq!(
        decide(Observation {
            verified: false,
            ..valid
        }),
        Err(WorkflowError::InvalidArtifact)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-STEP-T01.** Step with changed input cannot use previous receipt.
