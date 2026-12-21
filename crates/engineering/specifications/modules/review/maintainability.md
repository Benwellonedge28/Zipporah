# Maintainability review

**ZIP-ENGINEERING-REVIEW-MAINTAINABILITY-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/review/maintainability.rs`

## Required implementation behavior

Evaluate explicit criteria including ownership, coupling, failure clarity and tests using actual reviewed content.

## Decision procedure

Inspect ownership and dependency direction per changed module. Follow each introduced failure to its caller and test. Keep unresolved cleanup findings visible even when style metrics improve.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Incomplete,
    Blocked,
}
struct Facts {
    expected_criteria: [u8; 32],
    observed_criteria: [u8; 32],
    owner_identified: bool,
    failure_paths: bool,
    coupling_reviewed: bool,
    tests_linked: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_criteria != x.observed_criteria {
        return Err(Stop::Stale);
    }
    if !x.owner_identified {
        return Err(Stop::Incomplete);
    }
    if !x.failure_paths {
        return Err(Stop::Incomplete);
    }
    if !x.coupling_reviewed {
        return Err(Stop::Blocked);
    }
    if !x.tests_linked {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_review_maintainability() {
    let ok = Facts {
        expected_criteria: [1; 32],
        observed_criteria: [1; 32],
        owner_identified: true,
        failure_paths: true,
        coupling_reviewed: true,
        tests_linked: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_criteria: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            owner_identified: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            failure_paths: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            coupling_reviewed: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
    assert_eq!(
        check(&Facts {
            tests_linked: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REVIEW-MAINTAINABILITY-T01.** Style score alone does not dismiss unresolved behavior.
