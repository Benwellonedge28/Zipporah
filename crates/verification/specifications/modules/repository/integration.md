# Observed repository effect verification

**ZIP-VERIFICATION-REPOSITORY-INTEGRATION-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/repository/integration.rs`

## Required implementation behavior

Read exact remote identity, refs, PR/check state and operation evidence. Unknown or stale provider data cannot certify publication.

## Decision procedure

Compare reviewed head with provider observation and reconcile publication receipt. Exclude older runs before comparing mandatory checks.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    OutcomeUnknown,
    EvidenceMissing,
}
struct Facts {
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    expected_head: [u8; 32],
    observed_head: [u8; 32],
    operation_resolved: bool,
    checks_present: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_repository != x.observed_repository {
        return Err(Stop::EvidenceStale);
    }
    if x.expected_head != x.observed_head {
        return Err(Stop::EvidenceStale);
    }
    if !x.operation_resolved {
        return Err(Stop::OutcomeUnknown);
    }
    if !x.checks_present {
        return Err(Stop::EvidenceMissing);
    }
    Ok(())
}

#[test]
fn verification_repository_integration() {
    let ok = Facts {
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        expected_head: [1; 32],
        observed_head: [1; 32],
        operation_resolved: true,
        checks_present: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_repository: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            observed_head: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            operation_resolved: false,
            ..ok
        }),
        Err(Stop::OutcomeUnknown)
    );
    assert_eq!(
        check(&Facts {
            checks_present: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-REPOSITORY-INTEGRATION-T01.** Passing checks for previous head fail current integration gate.
