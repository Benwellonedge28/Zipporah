# Scoped implementation staging

**ZIP-ENGINEERING-IMPLEMENTATION-MOD-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/implementation/mod.rs`

## Required implementation behavior

Expose generation, editing, patching, integration and validation; none bypasses review or authority on candidate paths.

## Decision procedure

Resolve the plan and lease before choosing editing or generation. Route both through the same patch and full-tree validation stages. A locally clean result returns a review candidate with no publication handle.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Stale,
    PatchConflict,
    Blocked,
}
struct Facts {
    lease_owned: bool,
    expected_plan: [u8; 32],
    observed_plan: [u8; 32],
    preimages_match: bool,
    diff_validated: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.lease_owned {
        return Err(Stop::Denied);
    }
    if x.expected_plan != x.observed_plan {
        return Err(Stop::Stale);
    }
    if !x.preimages_match {
        return Err(Stop::PatchConflict);
    }
    if !x.diff_validated {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_implementation_mod() {
    let ok = Facts {
        lease_owned: true,
        expected_plan: [1; 32],
        observed_plan: [1; 32],
        preimages_match: true,
        diff_validated: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            lease_owned: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_plan: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            preimages_match: false,
            ..ok
        }),
        Err(Stop::PatchConflict)
    );
    assert_eq!(
        check(&Facts {
            diff_validated: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-IMPLEMENTATION-MOD-T01.** No implicit merge or publication from local stage result.
