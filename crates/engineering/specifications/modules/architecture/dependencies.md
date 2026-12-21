# Machine-readable graph changes

**ZIP-ENGINEERING-ARCHITECTURE-DEPENDENCIES-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/architecture/dependencies.rs`

## Required implementation behavior

Normalize permitted dependency edges and run deterministic cycle and endpoint validation, including optional/target edges. Record source revision.

## Decision procedure

Form the union of supported target and optional edges. Deduplicate pairs, reject unknown endpoints and remove the smallest zero-indegree vertex repeatedly. Retained vertices after exhaustion block the graph, including a cycle completed only by a disabled feature.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Invalid,
    Conflict,
}
struct Facts {
    expected_inventory: [u8; 32],
    observed_inventory: [u8; 32],
    endpoints: bool,
    acyclic: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_inventory != x.observed_inventory {
        return Err(Stop::Stale);
    }
    if !x.endpoints {
        return Err(Stop::Invalid);
    }
    if !x.acyclic {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn engineering_architecture_dependencies() {
    let ok = Facts {
        expected_inventory: [1; 32],
        observed_inventory: [1; 32],
        endpoints: true,
        acyclic: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_inventory: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            endpoints: false,
            ..ok
        }),
        Err(Stop::Invalid)
    );
    assert_eq!(
        check(&Facts {
            acyclic: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-ARCHITECTURE-DEPENDENCIES-T01.** New optional edge that creates union cycle is rejected.
