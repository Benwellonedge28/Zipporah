# Budgeted state exploration

**ZIP-VERIFICATION-FORMAL-MODEL-CHECKING-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/formal/model_checking.rs`

## Required implementation behavior

Run deterministic exploration or qualified checker under resource/state budget. Distinguish valid proof, counterexample, exhaustion and unsupported.

## Decision procedure

For exhaustive success visit successors in stable key order and deduplicate exact states. Retain witnesses on violation. A live frontier cannot establish validity.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    BudgetExceeded,
    EvidenceMissing,
    FactUnverified,
}
struct Facts {
    expected_model: [u8; 32],
    observed_model: [u8; 32],
    bounds_admitted: bool,
    frontier_empty: bool,
    transitions_complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_model != x.observed_model {
        return Err(Stop::EvidenceStale);
    }
    if !x.bounds_admitted {
        return Err(Stop::BudgetExceeded);
    }
    if !x.frontier_empty {
        return Err(Stop::EvidenceMissing);
    }
    if !x.transitions_complete {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_formal_model_checking() {
    let ok = Facts {
        expected_model: [1; 32],
        observed_model: [1; 32],
        bounds_admitted: true,
        frontier_empty: true,
        transitions_complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_model: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            bounds_admitted: false,
            ..ok
        }),
        Err(Stop::BudgetExceeded)
    );
    assert_eq!(
        check(&Facts {
            frontier_empty: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            transitions_complete: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-FORMAL-MODEL-CHECKING-T01.** State bound reached is incomplete, never universal success.
