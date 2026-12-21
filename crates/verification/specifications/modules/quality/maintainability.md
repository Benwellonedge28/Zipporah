# Reviewed maintainability evidence

**ZIP-VERIFICATION-QUALITY-MAINTAINABILITY-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/quality/maintainability.rs`

## Required implementation behavior

Check qualification criteria for ownership, dependency boundaries, error paths and test traceability. Heuristic signals need a human review.

## Decision procedure

Follow each changed dependency and failure path to its owner and tests. Require attributed review before interpreting heuristic scores.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    EvidenceMissing,
    FactUnverified,
}
struct Facts {
    expected_criteria: [u8; 32],
    observed_criteria: [u8; 32],
    owner_known: bool,
    paths_checked: bool,
    reviewer_qualified: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_criteria != x.observed_criteria {
        return Err(Stop::EvidenceStale);
    }
    if !x.owner_known {
        return Err(Stop::EvidenceMissing);
    }
    if !x.paths_checked {
        return Err(Stop::EvidenceMissing);
    }
    if !x.reviewer_qualified {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_quality_maintainability() {
    let ok = Facts {
        expected_criteria: [1; 32],
        observed_criteria: [1; 32],
        owner_known: true,
        paths_checked: true,
        reviewer_qualified: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_criteria: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            owner_known: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            paths_checked: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            reviewer_qualified: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-QUALITY-MAINTAINABILITY-T01.** Metric score alone cannot promote design maturity.
