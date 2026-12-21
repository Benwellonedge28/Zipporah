# Privilege-specific merge

**ZIP-REPOSITORY-GIT-MERGE-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/merge.rs`

## Required implementation behavior

Require separate scope, approved source and exact target ref, verification gates and conflict policy. Verify resulting tree and commit. Unknown result enters reconciliation.

## Decision procedure

Check dedicated merge authority including the exact destination. Verify parents and reviewed merge tree before conditional submission. If the reply disappears, inspect the intended ref and commit parents using the recorded operation key before any retry.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    Conflict,
    VerificationMismatch,
    UnknownEffect,
}
struct Facts {
    merge_grant: bool,
    expected_source: [u8; 32],
    observed_source: [u8; 32],
    expected_target: [u8; 32],
    observed_target: [u8; 32],
    gates_current: bool,
    receipt_known: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.merge_grant {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_source != x.observed_source {
        return Err(Stop::StaleRevision);
    }
    if x.expected_target != x.observed_target {
        return Err(Stop::Conflict);
    }
    if !x.gates_current {
        return Err(Stop::VerificationMismatch);
    }
    if !x.receipt_known {
        return Err(Stop::UnknownEffect);
    }
    Ok(())
}

#[test]
fn repository_git_merge() {
    let ok = Facts {
        merge_grant: true,
        expected_source: [1; 32],
        observed_source: [1; 32],
        expected_target: [1; 32],
        observed_target: [1; 32],
        gates_current: true,
        receipt_known: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            merge_grant: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_source: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_target: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            gates_current: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            receipt_known: false,
            ..ok
        }),
        Err(Stop::UnknownEffect)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-MERGE-T01.** A generic branch write grant cannot merge into main.
