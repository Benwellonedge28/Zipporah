# Memory behavior evidence

**ZIP-ENGINEERING-OPTIMIZATION-MEMORY-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/optimization/memory.rs`

## Required implementation behavior

Measure designated workload and peak memory under same profile/reservations. Check failure paths and retained resource ownership.

## Decision procedure

Replay identical mandatory units with the same reservations. Compare maximum simultaneous charged bytes over the full lifetime including failure cleanup. Discard claimed savings if a unit was skipped or live buffers remain.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    VerificationFailed,
    Blocked,
}
struct Facts {
    expected_workload: [u8; 32],
    observed_workload: [u8; 32],
    expected_profile: [u8; 32],
    observed_profile: [u8; 32],
    work_complete: bool,
    leases_returned: bool,
    peak_improved: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_workload != x.observed_workload {
        return Err(Stop::Stale);
    }
    if x.expected_profile != x.observed_profile {
        return Err(Stop::Stale);
    }
    if !x.work_complete {
        return Err(Stop::VerificationFailed);
    }
    if !x.leases_returned {
        return Err(Stop::VerificationFailed);
    }
    if !x.peak_improved {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_optimization_memory() {
    let ok = Facts {
        expected_workload: [1; 32],
        observed_workload: [1; 32],
        expected_profile: [1; 32],
        observed_profile: [1; 32],
        work_complete: true,
        leases_returned: true,
        peak_improved: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_workload: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            observed_profile: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            work_complete: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            leases_returned: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            peak_improved: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-OPTIMIZATION-MEMORY-T01.** Lower memory after dropping mandatory work fails.
