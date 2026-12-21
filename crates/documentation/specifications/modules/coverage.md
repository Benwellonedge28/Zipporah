# Requirement and file coverage

**ZIP-DOCUMENTATION-COVERAGE-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/coverage.rs`

## Required implementation behavior

Measure validated mappings against exact planned universe; preserve recorded gaps, excluded paths and maturity levels. Coverage count is not D5 approval.

## Decision contract

Build one row per distinct planned source before joining mappings. Keep unresolved declarations in the universe and flag unmatched extras separately. Report verified over planned, with exclusions and missing fixtures itemized. A complete count conveys no approval.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    planned: u64,
    mapped: u64,
    verified: u64,
    unknown: u64,
    missing_fixture: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    EvidenceUnverified,
    InvalidPlan,
}
#[derive(Debug, Eq, PartialEq)]
struct RecordCoverage;
fn decide(
    Observation {
        planned,
        mapped,
        verified,
        unknown,
        missing_fixture,
    }: Observation,
) -> Result<RecordCoverage, DocumentationError> {
    if planned == 0 || mapped != planned || unknown != 0 {
        return Err(DocumentationError::InvalidPlan);
    }
    if verified != mapped || missing_fixture != 0 {
        return Err(DocumentationError::EvidenceUnverified);
    }
    Ok(RecordCoverage)
}
#[test]
fn decisions() {
    let valid = Observation {
        planned: 5,
        mapped: 5,
        verified: 5,
        unknown: 0,
        missing_fixture: 0,
    };
    assert_eq!(decide(valid), Ok(RecordCoverage));
    assert_eq!(
        decide(Observation {
            unknown: 1,
            ..valid
        }),
        Err(DocumentationError::InvalidPlan)
    );
    assert_eq!(
        decide(Observation {
            missing_fixture: 1,
            ..valid
        }),
        Err(DocumentationError::EvidenceUnverified)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-COVERAGE-T01.** Unknown declared modules and absent fixture refs remain visible in denominator.
