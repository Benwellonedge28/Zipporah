# Local and remote ref reconciliation

**ZIP-REPOSITORY-SYNCHRONIZATION-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/synchronization.rs`

## Required implementation behavior

Compare exact expected refs and reviewed ancestry. Fetch and report divergence; apply approved update only under current lease/scope. Never force by default.

## Decision procedure

Compare both tips under the reviewed lease. Classify equal, ahead, behind, divergent and unknown histories by ancestry. Only a separately approved fast-forward can advance a ref. Recheck both tips before update and preserve local work on movement.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    Conflict,
    VerificationMismatch,
}
struct Facts {
    scope_live: bool,
    expected_local: [u8; 32],
    observed_local: [u8; 32],
    expected_remote: [u8; 32],
    observed_remote: [u8; 32],
    ancestry_known: bool,
    fast_forward: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.scope_live {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_local != x.observed_local {
        return Err(Stop::Conflict);
    }
    if x.expected_remote != x.observed_remote {
        return Err(Stop::Conflict);
    }
    if !x.ancestry_known {
        return Err(Stop::VerificationMismatch);
    }
    if !x.fast_forward {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn repository_synchronization() {
    let ok = Facts {
        scope_live: true,
        expected_local: [1; 32],
        observed_local: [1; 32],
        expected_remote: [1; 32],
        observed_remote: [1; 32],
        ancestry_known: true,
        fast_forward: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            scope_live: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_local: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            observed_remote: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            ancestry_known: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            fast_forward: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-SYNCHRONIZATION-T01.** Concurrent remote head movement reports conflict and leaves reviewed local work intact.
