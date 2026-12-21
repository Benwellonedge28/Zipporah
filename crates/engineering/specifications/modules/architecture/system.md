# System boundaries and data flows

**ZIP-ENGINEERING-ARCHITECTURE-SYSTEM-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/architecture/system.rs`

## Required implementation behavior

Define layers, trust boundaries, permitted edges and owned data. Bind statements to pinned specs and qualified sources.

## Decision procedure

Assign each persisted object to one writer. Resolve the source and destination layers for each call, then compare its trust crossing and declared direction with the approved edge set. Deny any unlisted outbound edge.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Conflict,
    Denied,
}
struct Facts {
    expected_layers: [u8; 32],
    observed_layers: [u8; 32],
    owners_unique: bool,
    boundary_declared: bool,
    edge_permitted: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_layers != x.observed_layers {
        return Err(Stop::Stale);
    }
    if !x.owners_unique {
        return Err(Stop::Conflict);
    }
    if !x.boundary_declared {
        return Err(Stop::Denied);
    }
    if !x.edge_permitted {
        return Err(Stop::Denied);
    }
    Ok(())
}

#[test]
fn engineering_architecture_system() {
    let ok = Facts {
        expected_layers: [1; 32],
        observed_layers: [1; 32],
        owners_unique: true,
        boundary_declared: true,
        edge_permitted: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_layers: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            owners_unique: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            boundary_declared: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            edge_permitted: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-ARCHITECTURE-SYSTEM-T01.** Undeclared cross-layer dependency blocks review.
