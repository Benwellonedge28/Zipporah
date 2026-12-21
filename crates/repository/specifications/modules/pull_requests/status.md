# Versioned PR status

**ZIP-REPOSITORY-PULL-REQUESTS-STATUS-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/pull_requests/status.rs`

## Required implementation behavior

Fetch through authorized provider and retain exact repo ID, PR ID, base/head, open/draft/merged and check state. Use current observation, not inferred success.

## Decision procedure

Bind the observation to the pull request ID and branch pair. Distinguish draft-open, ready-open, closed and merged using authoritative merged state. Reject inconsistent flags and retain capture time independently of check verdicts.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    Conflict,
    VerificationMismatch,
}
struct Facts {
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    expected_request: [u8; 32],
    observed_request: [u8; 32],
    expected_base: [u8; 32],
    observed_base: [u8; 32],
    expected_head: [u8; 32],
    observed_head: [u8; 32],
    flags_consistent: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if x.expected_request != x.observed_request {
        return Err(Stop::Conflict);
    }
    if x.expected_base != x.observed_base {
        return Err(Stop::StaleRevision);
    }
    if x.expected_head != x.observed_head {
        return Err(Stop::StaleRevision);
    }
    if !x.flags_consistent {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_pull_requests_status() {
    let ok = Facts {
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        expected_request: [1; 32],
        observed_request: [1; 32],
        expected_base: [1; 32],
        observed_base: [1; 32],
        expected_head: [1; 32],
        observed_head: [1; 32],
        flags_consistent: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_repository: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_request: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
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
            flags_consistent: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PULL-REQUESTS-STATUS-T01.** Draft is distinguishable from closed and merged; response mismatch rejected.
