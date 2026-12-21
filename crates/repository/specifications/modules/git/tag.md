# Scoped tag management

**ZIP-REPOSITORY-GIT-TAG-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/tag.rs`

## Required implementation behavior

Require tagged repo identity, exact object ID and owner-approved tag namespace. Creating or replacing a release tag is separate from branch write. Verify requested name/object after effect.

## Decision procedure

Validate the tag namespace and intended object. Require create-if-absent and refuse silent replacement. Resolve the final tag object and peeled target separately. A release signature check remains a distinct obligation.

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
    tag_grant: bool,
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    name_available: bool,
    expected_peeled_object: [u8; 32],
    observed_peeled_object: [u8; 32],
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.tag_grant {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if !x.name_available {
        return Err(Stop::Conflict);
    }
    if x.expected_peeled_object != x.observed_peeled_object {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_git_tag() {
    let ok = Facts {
        tag_grant: true,
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        name_available: true,
        expected_peeled_object: [1; 32],
        observed_peeled_object: [1; 32],
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            tag_grant: false,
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
            name_available: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            observed_peeled_object: [2; 32],
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-TAG-T01.** Existing tag pointing elsewhere is conflict, no automatic overwrite.
