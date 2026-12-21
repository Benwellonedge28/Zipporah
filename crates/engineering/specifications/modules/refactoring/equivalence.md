# Equivalence evidence

**ZIP-ENGINEERING-REFACTORING-EQUIVALENCE-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/refactoring/equivalence.rs`

## Required implementation behavior

Compare declared externally observable behavior under pinned fixtures and approved tolerances. Unknown behavior remains blocked.

## Decision procedure

Collect returns, error variants and ordered effects for each declared case. Compare exact values unless a reviewed numeric tolerance applies. Record the first differing case and never extrapolate beyond the covered domain.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    VerificationFailed,
    Incomplete,
}
struct Facts {
    expected_observables: [u8; 32],
    observed_observables: [u8; 32],
    expected_tolerance: [u8; 32],
    observed_tolerance: [u8; 32],
    mismatch: bool,
    coverage_complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_observables != x.observed_observables {
        return Err(Stop::Stale);
    }
    if x.expected_tolerance != x.observed_tolerance {
        return Err(Stop::Stale);
    }
    if x.mismatch {
        return Err(Stop::VerificationFailed);
    }
    if !x.coverage_complete {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_refactoring_equivalence() {
    let ok = Facts {
        expected_observables: [1; 32],
        observed_observables: [1; 32],
        expected_tolerance: [1; 32],
        observed_tolerance: [1; 32],
        mismatch: false,
        coverage_complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_observables: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            observed_tolerance: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            mismatch: true,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            coverage_complete: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REFACTORING-EQUIVALENCE-T01.** Passing small fixture cannot prove unrestricted equivalence.
