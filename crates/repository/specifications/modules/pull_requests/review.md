# Independent reviewed candidate

**ZIP-REPOSITORY-PULL-REQUESTS-REVIEW-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/pull_requests/review.rs`

## Required implementation behavior

Read exact base and head; capture reviewer and gate results bound to immutable PR head. Fresh head invalidates prior review evidence for changed content.

## Decision procedure

Resolve review events by provider identity and sequence. Apply dismissal and withdrawal events and exclude reviews bound to older heads. Re-read the current head before exporting the review evidence.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    VerificationMismatch,
}
struct Facts {
    reviewer_qualified: bool,
    expected_base: [u8; 32],
    observed_base: [u8; 32],
    expected_head: [u8; 32],
    observed_head: [u8; 32],
    approval_current: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.reviewer_qualified {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_base != x.observed_base {
        return Err(Stop::StaleRevision);
    }
    if x.expected_head != x.observed_head {
        return Err(Stop::StaleRevision);
    }
    if !x.approval_current {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_pull_requests_review() {
    let ok = Facts {
        reviewer_qualified: true,
        expected_base: [1; 32],
        observed_base: [1; 32],
        expected_head: [1; 32],
        observed_head: [1; 32],
        approval_current: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            reviewer_qualified: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_base: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_head: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            approval_current: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PULL-REQUESTS-REVIEW-T01.** Approval against previous head cannot authorize new candidate.
