# Explicit conflict state

**ZIP-REPOSITORY-GIT-CONFLICT-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/conflict.rs`

## Required implementation behavior

Return normalized path and base/ours/theirs object refs under access limits. Preserve conflict state and require reviewed resolution. Never silently choose a side.

## Decision procedure

Read unmerged index entries grouped by exact path and side. Preserve absent sides explicitly for deletes. Record the base, ours and theirs objects before requesting resolution. Cancellation retains the conflict list with the confirmed ref unchanged.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    VerificationMismatch,
    Conflict,
}
struct Facts {
    read_allowed: bool,
    expected_index: [u8; 32],
    observed_index: [u8; 32],
    stages_present: bool,
    explicit_resolution: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.read_allowed {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_index != x.observed_index {
        return Err(Stop::StaleRevision);
    }
    if !x.stages_present {
        return Err(Stop::VerificationMismatch);
    }
    if !x.explicit_resolution {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn repository_git_conflict() {
    let ok = Facts {
        read_allowed: true,
        expected_index: [1; 32],
        observed_index: [1; 32],
        stages_present: true,
        explicit_resolution: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            read_allowed: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_index: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            stages_present: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            explicit_resolution: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-CONFLICT-T01.** Cancel during conflict keeps original confirmed ref and reports unresolved files.
