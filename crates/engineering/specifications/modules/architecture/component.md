# Component contract requirements

**ZIP-ENGINEERING-ARCHITECTURE-COMPONENT-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/architecture/component.rs`

## Required implementation behavior

Declare responsibilities, file boundaries, dependencies, scope, types and validation, separating unresolved architectural choices.

## Decision procedure

Resolve the source owner first. For each public operation join its handler, borrow duration and cleanup owner to the same signature revision. Leave a component in proposal state on any absent row.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Incomplete,
    Blocked,
}
struct Facts {
    expected_contract: [u8; 32],
    observed_contract: [u8; 32],
    handler: bool,
    lifetime: bool,
    tested: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_contract != x.observed_contract {
        return Err(Stop::Stale);
    }
    if !x.handler {
        return Err(Stop::Incomplete);
    }
    if !x.lifetime {
        return Err(Stop::Incomplete);
    }
    if !x.tested {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_architecture_component() {
    let ok = Facts {
        expected_contract: [1; 32],
        observed_contract: [1; 32],
        handler: true,
        lifetime: true,
        tested: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_contract: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            handler: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            lifetime: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            tested: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-ARCHITECTURE-COMPONENT-T01.** Missing handler/lifetime decision remains draft.
