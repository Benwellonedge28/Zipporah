# Comparable runtime improvement

**ZIP-ENGINEERING-OPTIMIZATION-PERFORMANCE-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/optimization/performance.rs`

## Required implementation behavior

Compare before/after fixture, host and limits, and quantify uncertainty. Check no correctness regression.

## Decision procedure

Pair samples by seed and execution profile. Compute signed candidate minus control in the declared units and apply the predeclared uncertainty method. A confidence interval crossing the target leaves the claim unresolved.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Incomplete,
    VerificationFailed,
    Blocked,
}
struct Facts {
    expected_host_profile: [u8; 32],
    observed_host_profile: [u8; 32],
    expected_fixture: [u8; 32],
    observed_fixture: [u8; 32],
    paired_samples: bool,
    correctness: bool,
    interval_clears_target: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_host_profile != x.observed_host_profile {
        return Err(Stop::Stale);
    }
    if x.expected_fixture != x.observed_fixture {
        return Err(Stop::Stale);
    }
    if !x.paired_samples {
        return Err(Stop::Incomplete);
    }
    if !x.correctness {
        return Err(Stop::VerificationFailed);
    }
    if !x.interval_clears_target {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_optimization_performance() {
    let ok = Facts {
        expected_host_profile: [1; 32],
        observed_host_profile: [1; 32],
        expected_fixture: [1; 32],
        observed_fixture: [1; 32],
        paired_samples: true,
        correctness: true,
        interval_clears_target: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_host_profile: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            observed_fixture: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            paired_samples: false,
            ..ok
        }),
        Err(Stop::Incomplete)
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
            interval_clears_target: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-OPTIMIZATION-PERFORMANCE-T01.** Different host configuration does not qualify claimed improvement.
