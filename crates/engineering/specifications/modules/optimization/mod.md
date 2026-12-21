# Optimization proposal routing

**ZIP-ENGINEERING-OPTIMIZATION-MOD-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/optimization/mod.rs`

## Required implementation behavior

Require measurable baseline, scope and acceptance target before staging an optimization. Preserve correctness checks.

## Decision procedure

Record metric unit, direction and threshold before running the experiment. Freeze the control and candidate inputs. Evaluate correctness before the threshold and expose an unmeasured proposal separately from a verified improvement.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Incomplete,
    Stale,
    VerificationFailed,
    Blocked,
}
struct Facts {
    baseline: bool,
    target_defined: bool,
    expected_workload: [u8; 32],
    observed_workload: [u8; 32],
    correctness: bool,
    gain_observed: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.baseline {
        return Err(Stop::Incomplete);
    }
    if !x.target_defined {
        return Err(Stop::Incomplete);
    }
    if x.expected_workload != x.observed_workload {
        return Err(Stop::Stale);
    }
    if !x.correctness {
        return Err(Stop::VerificationFailed);
    }
    if !x.gain_observed {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_optimization_mod() {
    let ok = Facts {
        baseline: true,
        target_defined: true,
        expected_workload: [1; 32],
        observed_workload: [1; 32],
        correctness: true,
        gain_observed: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            baseline: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            target_defined: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            observed_workload: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            correctness: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            gain_observed: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-OPTIMIZATION-MOD-T01.** Unsupported performance claim remains proposal.
