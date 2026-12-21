# Cross-artifact architecture checks

**ZIP-ENGINEERING-ARCHITECTURE-VALIDATION-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/architecture/validation.rs`

## Required implementation behavior

Compare design, dependency graph, contracts and actual metadata where available. Separate verified and unresolved claims.

## Decision procedure

Read locked workspace metadata in the approved environment. Project normal, build and optional edges separately and compare the normalized union. Missing metadata produces unresolved evidence, never an empty graph.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Incomplete,
    Conflict,
    Blocked,
}
struct Facts {
    expected_design: [u8; 32],
    observed_design: [u8; 32],
    metadata_present: bool,
    expected_actual_edges: [u8; 32],
    observed_actual_edges: [u8; 32],
    fixtures_current: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_design != x.observed_design {
        return Err(Stop::Stale);
    }
    if !x.metadata_present {
        return Err(Stop::Incomplete);
    }
    if x.expected_actual_edges != x.observed_actual_edges {
        return Err(Stop::Conflict);
    }
    if !x.fixtures_current {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_architecture_validation() {
    let ok = Facts {
        expected_design: [1; 32],
        observed_design: [1; 32],
        metadata_present: true,
        expected_actual_edges: [1; 32],
        observed_actual_edges: [1; 32],
        fixtures_current: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_design: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            metadata_present: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            observed_actual_edges: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            fixtures_current: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-ARCHITECTURE-VALIDATION-T01.** Missing metadata cannot be treated as established compatibility.
