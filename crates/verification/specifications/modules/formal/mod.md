# Qualified formal verification boundary

**ZIP-VERIFICATION-FORMAL-MOD-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/formal/mod.rs`

## Required implementation behavior

Route specification, invariant and proof requests through supported checking adapters. Unsupported proof format remains unavailable.

## Decision procedure

Select checker by format and goal. Resolve the artifact by digest and record actual checker receipt separately from prose assertions.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    RunnerUnavailable,
    EvidenceMissing,
    FactUnverified,
}
struct Facts {
    expected_goal: [u8; 32],
    observed_goal: [u8; 32],
    checker_available: bool,
    artifact_present: bool,
    checked: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_goal != x.observed_goal {
        return Err(Stop::EvidenceStale);
    }
    if !x.checker_available {
        return Err(Stop::RunnerUnavailable);
    }
    if !x.artifact_present {
        return Err(Stop::EvidenceMissing);
    }
    if !x.checked {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_formal_mod() {
    let ok = Facts {
        expected_goal: [1; 32],
        observed_goal: [1; 32],
        checker_available: true,
        artifact_present: true,
        checked: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_goal: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            checker_available: false,
            ..ok
        }),
        Err(Stop::RunnerUnavailable)
    );
    assert_eq!(
        check(&Facts {
            artifact_present: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            checked: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-FORMAL-MOD-T01.** No textual proof claim can become observed formal evidence.
