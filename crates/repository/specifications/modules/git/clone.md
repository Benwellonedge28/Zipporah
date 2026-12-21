# Scoped clone

**ZIP-REPOSITORY-GIT-CLONE-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/clone.rs`

## Required implementation behavior

Validate remote identity, transport and destination before transfer. Preserve partial attempts in private staging and activate only clean verified clone. Do not initialize submodules automatically.

## Decision procedure

Negotiate transport before transfer and clone into private staging with submodules and hooks disabled. Compare the resulting repository, object graph and checkout. Activate with a no-replace boundary only after validation, otherwise quarantine the staging root.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    VerificationMismatch,
}
struct Facts {
    transport_allowed: bool,
    destination_owned: bool,
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    transfer_complete: bool,
    clean_tree: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.transport_allowed {
        return Err(Stop::ScopeDenied);
    }
    if !x.destination_owned {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if !x.transfer_complete {
        return Err(Stop::VerificationMismatch);
    }
    if !x.clean_tree {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_git_clone() {
    let ok = Facts {
        transport_allowed: true,
        destination_owned: true,
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        transfer_complete: true,
        clean_tree: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            transport_allowed: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            destination_owned: false,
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
            transfer_complete: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            clean_tree: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-CLONE-T01.** Failed clone leaves target clean and unapproved submodule URL is unused.
