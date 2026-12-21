# Bounded remote reference fetch

**ZIP-REPOSITORY-GIT-FETCH-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/fetch.rs`

## Required implementation behavior

Fetch explicit authorized refs and verify resulting object references under resource limit. No hidden tags/submodule or push effects.

## Decision procedure

Expand only explicitly approved refspecs. Disable implicit tags, submodule recursion and arbitrary helpers. Fetch into an isolated namespace and compare observed targets with the intended object IDs before advancing tracking state.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    BudgetExceeded,
}
struct Facts {
    refs_allowed: bool,
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    transfer_bounded: bool,
    expected_target: [u8; 32],
    observed_target: [u8; 32],
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.refs_allowed {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if !x.transfer_bounded {
        return Err(Stop::BudgetExceeded);
    }
    if x.expected_target != x.observed_target {
        return Err(Stop::StaleRevision);
    }
    Ok(())
}

#[test]
fn repository_git_fetch() {
    let ok = Facts {
        refs_allowed: true,
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        transfer_bounded: true,
        expected_target: [1; 32],
        observed_target: [1; 32],
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            refs_allowed: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_repository: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            transfer_bounded: false,
            ..ok
        }),
        Err(Stop::BudgetExceeded)
    );
    assert_eq!(
        check(&Facts {
            observed_target: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-FETCH-T01.** Unapproved ref fails before network and stale observed target is reported.
