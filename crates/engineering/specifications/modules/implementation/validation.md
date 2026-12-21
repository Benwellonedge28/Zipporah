# Implementation gate collection

**ZIP-ENGINEERING-IMPLEMENTATION-VALIDATION-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/implementation/validation.rs`

## Required implementation behavior

Gather structural checks, required tests and scope evidence; bind every observation to exact candidate and policy.

## Decision procedure

Compare each observed tree and policy with the frozen gate before aggregating current failures. Retain obsolete receipts as history. Recompute the tree at handoff and invalidate the verdict if another edit landed.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    VerificationFailed,
    Incomplete,
}
struct Facts {
    expected_candidate: [u8; 32],
    observed_candidate: [u8; 32],
    expected_policy: [u8; 32],
    observed_policy: [u8; 32],
    mandatory_failure: bool,
    complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_candidate != x.observed_candidate {
        return Err(Stop::Stale);
    }
    if x.expected_policy != x.observed_policy {
        return Err(Stop::Stale);
    }
    if x.mandatory_failure {
        return Err(Stop::VerificationFailed);
    }
    if !x.complete {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_implementation_validation() {
    let ok = Facts {
        expected_candidate: [1; 32],
        observed_candidate: [1; 32],
        expected_policy: [1; 32],
        observed_policy: [1; 32],
        mandatory_failure: false,
        complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_candidate: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            observed_policy: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            mandatory_failure: true,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            complete: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-IMPLEMENTATION-VALIDATION-T01.** Changing candidate after test invalidates the old gate.
