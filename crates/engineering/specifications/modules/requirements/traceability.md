# Requirement coverage links

**ZIP-ENGINEERING-REQUIREMENTS-TRACEABILITY-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/requirements/traceability.rs`

## Required implementation behavior

Map each normative requirement to exact design/file/fixture and evidence candidate; reject orphan or duplicate IDs.

## Decision procedure

Traverse from each normative ID to its design revision, exact planned path and test ID. Reject dangling endpoints and repeated identities. Preserve the unmatched IDs on either side for review.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Conflict,
    Incomplete,
}
struct Facts {
    expected_requirements: [u8; 32],
    observed_requirements: [u8; 32],
    links_unique: bool,
    design_link: bool,
    source_link: bool,
    fixture_link: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_requirements != x.observed_requirements {
        return Err(Stop::Stale);
    }
    if !x.links_unique {
        return Err(Stop::Conflict);
    }
    if !x.design_link {
        return Err(Stop::Incomplete);
    }
    if !x.source_link {
        return Err(Stop::Incomplete);
    }
    if !x.fixture_link {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_requirements_traceability() {
    let ok = Facts {
        expected_requirements: [1; 32],
        observed_requirements: [1; 32],
        links_unique: true,
        design_link: true,
        source_link: true,
        fixture_link: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_requirements: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            links_unique: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            design_link: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            source_link: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            fixture_link: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REQUIREMENTS-TRACEABILITY-T01.** Missing mandatory implementation link is a blocker.
