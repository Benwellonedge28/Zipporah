# Defensive security review

**ZIP-ENGINEERING-REVIEW-SECURITY-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/review/security.rs`

## Required implementation behavior

Check scope, trust boundary, secret isolation, dependency qualification and negative fixture evidence. Do not infer protection from role/name.

## Decision procedure

Map new trust crossings to permitted effects. Require a synthetic forbidden operation to be denied and its private sentinel absent from output. Record the qualification status of every changed dependency before recommending release.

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
    expected_threat_model: [u8; 32],
    observed_threat_model: [u8; 32],
    containment: bool,
    no_secret_exposure: bool,
    dependencies_qualified: bool,
    denial_observed: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_threat_model != x.observed_threat_model {
        return Err(Stop::Stale);
    }
    if !x.containment {
        return Err(Stop::Incomplete);
    }
    if !x.no_secret_exposure {
        return Err(Stop::VerificationFailed);
    }
    if !x.dependencies_qualified {
        return Err(Stop::Blocked);
    }
    if !x.denial_observed {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_review_security() {
    let ok = Facts {
        expected_threat_model: [1; 32],
        observed_threat_model: [1; 32],
        containment: true,
        no_secret_exposure: true,
        dependencies_qualified: true,
        denial_observed: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_threat_model: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            containment: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            no_secret_exposure: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            dependencies_qualified: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
    assert_eq!(
        check(&Facts {
            denial_observed: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REVIEW-SECURITY-T01.** Missing proof of containment blocks qualified publication.
