# Engineering result vocabulary

**ZIP-ENGINEERING-ERROR-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/error.rs`

## Required implementation behavior

Classify invalid requirement, inconsistent architecture, stale candidate, scoped denial, patch conflict and missing evidence.

## Decision procedure

Classify denials before exposing protected state. After validating the change request, distinguish an edit collision from a failed executed check. Preserve the full internal finding set, even when one public reason wins.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Invalid,
    Conflict,
    Stale,
    PatchConflict,
    VerificationFailed,
    Incomplete,
}
struct Facts {
    scope: bool,
    well_formed: bool,
    architecture: bool,
    expected_candidate: [u8; 32],
    observed_candidate: [u8; 32],
    preimage: bool,
    observed_failure: bool,
    proof_present: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.scope {
        return Err(Stop::Denied);
    }
    if !x.well_formed {
        return Err(Stop::Invalid);
    }
    if !x.architecture {
        return Err(Stop::Conflict);
    }
    if x.expected_candidate != x.observed_candidate {
        return Err(Stop::Stale);
    }
    if !x.preimage {
        return Err(Stop::PatchConflict);
    }
    if x.observed_failure {
        return Err(Stop::VerificationFailed);
    }
    if !x.proof_present {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_error() {
    let ok = Facts {
        scope: true,
        well_formed: true,
        architecture: true,
        expected_candidate: [1; 32],
        observed_candidate: [1; 32],
        preimage: true,
        observed_failure: false,
        proof_present: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(check(&Facts { scope: false, ..ok }), Err(Stop::Denied));
    assert_eq!(
        check(&Facts {
            well_formed: false,
            ..ok
        }),
        Err(Stop::Invalid)
    );
    assert_eq!(
        check(&Facts {
            architecture: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            observed_candidate: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            preimage: false,
            ..ok
        }),
        Err(Stop::PatchConflict)
    );
    assert_eq!(
        check(&Facts {
            observed_failure: true,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            proof_present: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-ERROR-T01.** A cleanly staged patch cannot be reported as verified when a check failed.
