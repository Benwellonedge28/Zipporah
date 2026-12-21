# Worktree and branch ownership

**ZIP-REPOSITORY-WORKSPACE-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/workspace.rs`

## Required implementation behavior

Allocate a leased root with pinned base, authorized branch and protected workspace mapping. Check cleanliness and separate repositories during activation.

## Decision procedure

Claim the registered root and generation atomically. Reject the primary checkout, nested leases and unexpected tracked or untracked entries. Verify the authorized branch and base after activation before handing out a scoped root handle.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    Conflict,
    StaleRevision,
}
struct Facts {
    root_permitted: bool,
    lease_exclusive: bool,
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    expected_base: [u8; 32],
    observed_base: [u8; 32],
    clean: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.root_permitted {
        return Err(Stop::ScopeDenied);
    }
    if !x.lease_exclusive {
        return Err(Stop::Conflict);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if x.expected_base != x.observed_base {
        return Err(Stop::StaleRevision);
    }
    if !x.clean {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn repository_workspace() {
    let ok = Facts {
        root_permitted: true,
        lease_exclusive: true,
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        expected_base: [1; 32],
        observed_base: [1; 32],
        clean: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            root_permitted: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            lease_exclusive: false,
            ..ok
        }),
        Err(Stop::Conflict)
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
    assert_eq!(check(&Facts { clean: false, ..ok }), Err(Stop::Conflict));
}
```

## Acceptance

**ZIP-REPOSITORY-WORKSPACE-T01.** Parallel assignments cannot overwrite each other's checkout or primary worktree.
