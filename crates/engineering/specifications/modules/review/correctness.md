# Observed correctness review

**ZIP-ENGINEERING-REVIEW-CORRECTNESS-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/review/correctness.rs`

## Required implementation behavior

Compare actual requirement evidence to exact artifact, mark unverified assumptions and use stable verdict.

## Decision procedure

Join required observations by exact artifact and requirement revision. Separate stale results from current failures. An absent report leaves an open obligation and cannot be filled by reviewer confidence.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    VerificationFailed,
    Incomplete,
}
struct Facts {
    expected_artifact: [u8; 32],
    observed_artifact: [u8; 32],
    expected_requirements: [u8; 32],
    observed_requirements: [u8; 32],
    observed_failure: bool,
    all_required: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_artifact != x.observed_artifact {
        return Err(Stop::Stale);
    }
    if x.expected_requirements != x.observed_requirements {
        return Err(Stop::Stale);
    }
    if x.observed_failure {
        return Err(Stop::VerificationFailed);
    }
    if !x.all_required {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_review_correctness() {
    let ok = Facts {
        expected_artifact: [1; 32],
        observed_artifact: [1; 32],
        expected_requirements: [1; 32],
        observed_requirements: [1; 32],
        observed_failure: false,
        all_required: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_artifact: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            observed_requirements: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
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
            all_required: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REVIEW-CORRECTNESS-T01.** Missing mandatory observation blocks success.
