# Quality verdict composition

**ZIP-VERIFICATION-QUALITY-MOD-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/quality/mod.rs`

## Required implementation behavior

Evaluate correctness, completeness, consistency and maintainability by separate required/optional gates, preserving evidence and unresolved findings.

## Decision procedure

Reduce qualified mandatory observations first. Preserve optional findings separately. Return failed before checking gaps and block unresolved obligations.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    Failed,
    EvidenceMissing,
    EvidenceConflict,
}
struct Facts {
    expected_plan: [u8; 32],
    observed_plan: [u8; 32],
    mandatory_failure: bool,
    all_required: bool,
    unresolved: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_plan != x.observed_plan {
        return Err(Stop::EvidenceStale);
    }
    if x.mandatory_failure {
        return Err(Stop::Failed);
    }
    if !x.all_required {
        return Err(Stop::EvidenceMissing);
    }
    if x.unresolved {
        return Err(Stop::EvidenceConflict);
    }
    Ok(())
}

#[test]
fn verification_quality_mod() {
    let ok = Facts {
        expected_plan: [1; 32],
        observed_plan: [1; 32],
        mandatory_failure: false,
        all_required: true,
        unresolved: false,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_plan: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            mandatory_failure: true,
            ..ok
        }),
        Err(Stop::Failed)
    );
    assert_eq!(
        check(&Facts {
            all_required: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            unresolved: true,
            ..ok
        }),
        Err(Stop::EvidenceConflict)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-QUALITY-MOD-T01.** Optional quality finding does not conceal failed mandatory gate.
