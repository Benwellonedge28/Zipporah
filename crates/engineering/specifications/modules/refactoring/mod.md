# Refactoring boundary

**ZIP-ENGINEERING-REFACTORING-MOD-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/refactoring/mod.rs`

## Required implementation behavior

Represent proposed transformations and equivalence obligations before applying scoped edits. No live repository write by suggestion alone.

## Decision procedure

Separate signature, path and behavior changes into review obligations. Join the proposed transformation to a complete equivalence report. Only then hand the proposal to scoped patching for a fresh preimage check.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Stale,
    Incomplete,
    Blocked,
}
struct Facts {
    write_scope: bool,
    expected_proposal: [u8; 32],
    observed_proposal: [u8; 32],
    obligations_defined: bool,
    equivalence_observed: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.write_scope {
        return Err(Stop::Denied);
    }
    if x.expected_proposal != x.observed_proposal {
        return Err(Stop::Stale);
    }
    if !x.obligations_defined {
        return Err(Stop::Incomplete);
    }
    if !x.equivalence_observed {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_refactoring_mod() {
    let ok = Facts {
        write_scope: true,
        expected_proposal: [1; 32],
        observed_proposal: [1; 32],
        obligations_defined: true,
        equivalence_observed: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            write_scope: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_proposal: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            obligations_defined: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            equivalence_observed: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REFACTORING-MOD-T01.** Unverified proposal never advances as applied refactor.
