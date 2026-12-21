# Independent review boundaries

**ZIP-ENGINEERING-REVIEW-MOD-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/review/mod.rs`

## Required implementation behavior

Dispatch correctness, maintainability, security and compatibility checks with review actor and candidate digest. Preserve individual findings.

## Decision procedure

Bind reviewer identity and origin to the sealed proposal. Reject an author posing as another role. Preserve correctness, compatibility, security and maintenance reports separately and require every designated review before handoff.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Stale,
    Blocked,
    Incomplete,
}
struct Facts {
    review_authorized: bool,
    independent: bool,
    expected_candidate: [u8; 32],
    observed_candidate: [u8; 32],
    blocking_finding: bool,
    required_reviews: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.review_authorized {
        return Err(Stop::Denied);
    }
    if !x.independent {
        return Err(Stop::Denied);
    }
    if x.expected_candidate != x.observed_candidate {
        return Err(Stop::Stale);
    }
    if x.blocking_finding {
        return Err(Stop::Blocked);
    }
    if !x.required_reviews {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_review_mod() {
    let ok = Facts {
        review_authorized: true,
        independent: true,
        expected_candidate: [1; 32],
        observed_candidate: [1; 32],
        blocking_finding: false,
        required_reviews: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            review_authorized: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            independent: false,
            ..ok
        }),
        Err(Stop::Denied)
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
            blocking_finding: true,
            ..ok
        }),
        Err(Stop::Blocked)
    );
    assert_eq!(
        check(&Facts {
            required_reviews: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REVIEW-MOD-T01.** Self-review cannot pass independent gate.
