# Observed check evidence

**ZIP-REPOSITORY-PULL-REQUESTS-CHECKS-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/pull_requests/checks.rs`

## Required implementation behavior

Fetch checks for exact head and map pending/failed/success/skipped/missing distinctly. Record provider check identity and inspected date. Required missing check blocks.

## Decision procedure

Group observations by provider check ID and exact head. Separate missing, skipped, pending, cancelled and failed outcomes. Evaluate the latest authoritative attempt only under the approved rerun policy. Preserve earlier attempts for audit.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    VerificationMismatch,
}
struct Facts {
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    expected_head: [u8; 32],
    observed_head: [u8; 32],
    required_present: bool,
    completed: bool,
    successful: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if x.expected_head != x.observed_head {
        return Err(Stop::StaleRevision);
    }
    if !x.required_present {
        return Err(Stop::VerificationMismatch);
    }
    if !x.completed {
        return Err(Stop::VerificationMismatch);
    }
    if !x.successful {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_pull_requests_checks() {
    let ok = Facts {
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        expected_head: [1; 32],
        observed_head: [1; 32],
        required_present: true,
        completed: true,
        successful: true,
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
            observed_head: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            required_present: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            completed: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            successful: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PULL-REQUESTS-CHECKS-T01.** A successful older SHA never passes the current PR.
