# Requirement consistency and testability

**ZIP-ENGINEERING-REQUIREMENTS-VALIDATION-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/requirements/validation.rs`

## Required implementation behavior

Validate IDs, version, scope and objective checks, flag unmet input or conflicting obligations. Preserve independent review status.

## Decision procedure

Group obligations by scope and measured quantity. Convert compatible units with checked arithmetic and intersect allowed ranges. A minimum above the maximum creates a conflict referencing both owners.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Unsupported,
    Conflict,
    Incomplete,
}
struct Facts {
    expected_scope: [u8; 32],
    observed_scope: [u8; 32],
    version_supported: bool,
    interval_nonempty: bool,
    acceptance_defined: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_scope != x.observed_scope {
        return Err(Stop::Stale);
    }
    if !x.version_supported {
        return Err(Stop::Unsupported);
    }
    if !x.interval_nonempty {
        return Err(Stop::Conflict);
    }
    if !x.acceptance_defined {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_requirements_validation() {
    let ok = Facts {
        expected_scope: [1; 32],
        observed_scope: [1; 32],
        version_supported: true,
        interval_nonempty: true,
        acceptance_defined: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_scope: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            version_supported: false,
            ..ok
        }),
        Err(Stop::Unsupported)
    );
    assert_eq!(
        check(&Facts {
            interval_nonempty: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            acceptance_defined: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REQUIREMENTS-VALIDATION-T01.** Contradictory limits remain blocked.
