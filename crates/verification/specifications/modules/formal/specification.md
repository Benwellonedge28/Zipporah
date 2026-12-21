# Versioned formal input

**ZIP-VERIFICATION-FORMAL-SPECIFICATION-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/formal/specification.rs`

## Required implementation behavior

Bind model, assumptions, exact state semantics and proof goals to a qualified parser. Reject unsupported or unbounded obligations unless admitted under verified limits.

## Decision procedure

Resolve imports with cycle detection. Pin initial states and transition semantics before enumerating goals. Reject unsupported schemas.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    InvalidPlan,
    EvidenceStale,
    BudgetExceeded,
}
struct Facts {
    schema_supported: bool,
    expected_imports: [u8; 32],
    observed_imports: [u8; 32],
    semantics_defined: bool,
    goals_bounded: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.schema_supported {
        return Err(Stop::InvalidPlan);
    }
    if x.expected_imports != x.observed_imports {
        return Err(Stop::EvidenceStale);
    }
    if !x.semantics_defined {
        return Err(Stop::InvalidPlan);
    }
    if !x.goals_bounded {
        return Err(Stop::BudgetExceeded);
    }
    Ok(())
}

#[test]
fn verification_formal_specification() {
    let ok = Facts {
        schema_supported: true,
        expected_imports: [1; 32],
        observed_imports: [1; 32],
        semantics_defined: true,
        goals_bounded: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            schema_supported: false,
            ..ok
        }),
        Err(Stop::InvalidPlan)
    );
    assert_eq!(
        check(&Facts {
            observed_imports: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            semantics_defined: false,
            ..ok
        }),
        Err(Stop::InvalidPlan)
    );
    assert_eq!(
        check(&Facts {
            goals_bounded: false,
            ..ok
        }),
        Err(Stop::BudgetExceeded)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-FORMAL-SPECIFICATION-T01.** Unknown imported model schema does not silently weaken an obligation.
