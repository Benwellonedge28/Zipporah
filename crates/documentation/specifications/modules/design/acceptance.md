# Objective pass/fail design gates

**ZIP-DOCUMENTATION-DESIGN-ACCEPTANCE-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/acceptance.rs`

## Required implementation behavior

Link each mandatory requirement to fixture and actual acceptance criteria. Keep proposed tests separate from executed results.

## Decision contract

Join each required ID to its exact fixture, command, expected outcome and observed revision. Count a required ID once after all its required cases pass. A proposed case contributes a mapping only. Preserve failures and unavailable cases in the report.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    mandatory: u64,
    mapped: u64,
    executed: u64,
    passed: u64,
    current: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    EvidenceUnverified,
    InvalidPlan,
    StaleCandidate,
}
#[derive(Debug, Eq, PartialEq)]
struct AttachObservedResults;
fn decide(
    Observation {
        mandatory,
        mapped,
        executed,
        passed,
        current,
    }: Observation,
) -> Result<AttachObservedResults, DocumentationError> {
    if mandatory == 0 || mandatory != mapped {
        return Err(DocumentationError::InvalidPlan);
    }
    if !current {
        return Err(DocumentationError::StaleCandidate);
    }
    if executed != mapped || passed != executed {
        return Err(DocumentationError::EvidenceUnverified);
    }
    Ok(AttachObservedResults)
}
#[test]
fn decisions() {
    let valid = Observation {
        mandatory: 4,
        mapped: 4,
        executed: 4,
        passed: 4,
        current: true,
    };
    assert_eq!(decide(valid), Ok(AttachObservedResults));
    assert_eq!(
        decide(Observation { mapped: 3, ..valid }),
        Err(DocumentationError::InvalidPlan)
    );
    assert_eq!(
        decide(Observation {
            current: false,
            ..valid
        }),
        Err(DocumentationError::StaleCandidate)
    );
    assert_eq!(
        decide(Observation {
            executed: 3,
            passed: 3,
            ..valid
        }),
        Err(DocumentationError::EvidenceUnverified)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-ACCEPTANCE-T01.** Missing mandatory test result is blocked, even if other gates pass.
