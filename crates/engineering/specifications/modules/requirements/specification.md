# Normative requirement encoding

**ZIP-ENGINEERING-REQUIREMENTS-SPECIFICATION-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/requirements/specification.rs`

## Required implementation behavior

Define stable ID, owner, scope, requirement and measurable evidence condition; validate version and unique identity.

## Decision procedure

Compare the proposed requirement key and predecessor against the active registry. Require an observable result, a pass rule and a named evidence producer before emitting the versioned record for approval.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Conflict,
    Stale,
    Incomplete,
}
struct Facts {
    owner_authorized: bool,
    id_unique: bool,
    expected_parent_revision: [u8; 32],
    observed_parent_revision: [u8; 32],
    measurable: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.owner_authorized {
        return Err(Stop::Denied);
    }
    if !x.id_unique {
        return Err(Stop::Conflict);
    }
    if x.expected_parent_revision != x.observed_parent_revision {
        return Err(Stop::Stale);
    }
    if !x.measurable {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_requirements_specification() {
    let ok = Facts {
        owner_authorized: true,
        id_unique: true,
        expected_parent_revision: [1; 32],
        observed_parent_revision: [1; 32],
        measurable: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            owner_authorized: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            id_unique: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            observed_parent_revision: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            measurable: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REQUIREMENTS-SPECIFICATION-T01.** Missing acceptance criteria prevents promotion.
