# Analyzed-scope quality report

**ZIP-REPOSITORY-ANALYSIS-COVERAGE-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/analysis/coverage.rs`

## Required implementation behavior

Count observed paths versus eligible scope and explicitly exclude binary, missing or inaccessible entries. Report numerator, denominator and source revision.

## Decision procedure

Freeze the authorized inventory before counting. Count distinct observed eligible paths and eligible paths separately. Group excluded binary, missing and denied entries by reason. If traversal stops, retain the partial counts with no completeness assertion.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    Conflict,
    VerificationMismatch,
}
struct Facts {
    expected_scope: [u8; 32],
    observed_scope: [u8; 32],
    unique_entries: bool,
    exclusions_classified: bool,
    traversal_complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_scope != x.observed_scope {
        return Err(Stop::StaleRevision);
    }
    if !x.unique_entries {
        return Err(Stop::Conflict);
    }
    if !x.exclusions_classified {
        return Err(Stop::VerificationMismatch);
    }
    if !x.traversal_complete {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_analysis_coverage() {
    let ok = Facts {
        expected_scope: [1; 32],
        observed_scope: [1; 32],
        unique_entries: true,
        exclusions_classified: true,
        traversal_complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_scope: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            unique_entries: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            exclusions_classified: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            traversal_complete: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-ANALYSIS-COVERAGE-T01.** Partial scan never reports complete coverage.
