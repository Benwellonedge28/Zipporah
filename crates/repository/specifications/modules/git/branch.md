# Conditional branch creation

**ZIP-REPOSITORY-GIT-BRANCH-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/branch.rs`

## Required implementation behavior

Require owned namespace, pinned base and absent target. Verify durable ref from exact remote/local repository after creation. Existing unexpected head conflicts.

## Decision procedure

Compare the intended repository and base before a create-if-absent operation. An existing name requires reconciliation against the original intent. Read back the branch in the same repository and retain the observation even on mismatch.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    Conflict,
    VerificationMismatch,
}
struct Facts {
    namespace_owned: bool,
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    expected_base: [u8; 32],
    observed_base: [u8; 32],
    target_absent: bool,
    created_head_matches: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.namespace_owned {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if x.expected_base != x.observed_base {
        return Err(Stop::StaleRevision);
    }
    if !x.target_absent {
        return Err(Stop::Conflict);
    }
    if !x.created_head_matches {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_git_branch() {
    let ok = Facts {
        namespace_owned: true,
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        expected_base: [1; 32],
        observed_base: [1; 32],
        target_absent: true,
        created_head_matches: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            namespace_owned: false,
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
            observed_base: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            target_absent: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            created_head_matches: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-BRANCH-T01.** Same branch name in another repository or prior head cannot be mistaken for success.
