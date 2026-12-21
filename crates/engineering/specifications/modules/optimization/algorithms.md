# Algorithmic change qualification

**ZIP-ENGINEERING-OPTIMIZATION-ALGORITHMS-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/optimization/algorithms.rs`

## Required implementation behavior

State complexity envelope, assumptions and expected equivalence, benchmark admitted cases and validate boundary inputs.

## Decision procedure

Pin input distribution and claimed complexity. Compare outputs at empty, singleton and maximum admitted sizes. Keep a minimal observed counterexample even if timing improves and restrict any gain to the checked domain.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    VerificationFailed,
    Incomplete,
    Blocked,
}
struct Facts {
    expected_input_domain: [u8; 32],
    observed_input_domain: [u8; 32],
    counterexample: bool,
    boundaries_checked: bool,
    cost_target: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_input_domain != x.observed_input_domain {
        return Err(Stop::Stale);
    }
    if x.counterexample {
        return Err(Stop::VerificationFailed);
    }
    if !x.boundaries_checked {
        return Err(Stop::Incomplete);
    }
    if !x.cost_target {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_optimization_algorithms() {
    let ok = Facts {
        expected_input_domain: [1; 32],
        observed_input_domain: [1; 32],
        counterexample: false,
        boundaries_checked: true,
        cost_target: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_input_domain: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            counterexample: true,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            boundaries_checked: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            cost_target: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-OPTIMIZATION-ALGORITHMS-T01.** Counterexample takes precedence over benchmark gain.
