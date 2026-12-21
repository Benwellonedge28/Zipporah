# Repository verification service

**ZIP-VERIFICATION-REPOSITORY-MOD-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/repository/mod.rs`

## Required implementation behavior

Expose diff, scope, batch and integration checks for exact pinned repository. No operation writes a branch or PR.

## Decision procedure

Read immutable staged entries. Validate old and new paths before counting approved files. Return observations without constructing a writer.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    EvidenceStale,
    EvidenceMissing,
    FactUnverified,
    EvidenceConflict,
}
struct Facts {
    read_only: bool,
    expected_snapshot: [u8; 32],
    observed_snapshot: [u8; 32],
    diff_complete: bool,
    both_endpoints: bool,
    batch_exact: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.read_only {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_snapshot != x.observed_snapshot {
        return Err(Stop::EvidenceStale);
    }
    if !x.diff_complete {
        return Err(Stop::EvidenceMissing);
    }
    if !x.both_endpoints {
        return Err(Stop::FactUnverified);
    }
    if !x.batch_exact {
        return Err(Stop::EvidenceConflict);
    }
    Ok(())
}

#[test]
fn verification_repository_mod() {
    let ok = Facts {
        read_only: true,
        expected_snapshot: [1; 32],
        observed_snapshot: [1; 32],
        diff_complete: true,
        both_endpoints: true,
        batch_exact: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            read_only: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_snapshot: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            diff_complete: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            both_endpoints: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
    assert_eq!(
        check(&Facts {
            batch_exact: false,
            ..ok
        }),
        Err(Stop::EvidenceConflict)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-REPOSITORY-MOD-T01.** Checking a candidate produces evidence and no mutation.
