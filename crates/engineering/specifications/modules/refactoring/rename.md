# Scope-aware symbol rename

**ZIP-ENGINEERING-REFACTORING-RENAME-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/refactoring/rename.rs`

## Required implementation behavior

Resolve declaration and qualified references at pinned snapshot, validate collision and changed paths, then stage exact diff.

## Decision procedure

Resolve the declaration by symbol key. Collect all qualified uses before generating replacements, check shadowing in each destination scope and re-resolve the resulting bindings. A dynamic unresolved use blocks a whole-program claim.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Stale,
    Incomplete,
    Conflict,
}
struct Facts {
    paths_permitted: bool,
    expected_symbol: [u8; 32],
    observed_symbol: [u8; 32],
    references_complete: bool,
    collision_free: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.paths_permitted {
        return Err(Stop::Denied);
    }
    if x.expected_symbol != x.observed_symbol {
        return Err(Stop::Stale);
    }
    if !x.references_complete {
        return Err(Stop::Incomplete);
    }
    if !x.collision_free {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn engineering_refactoring_rename() {
    let ok = Facts {
        paths_permitted: true,
        expected_symbol: [1; 32],
        observed_symbol: [1; 32],
        references_complete: true,
        collision_free: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            paths_permitted: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_symbol: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            references_complete: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            collision_free: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REFACTORING-RENAME-T01.** Unresolved reference makes complete rename claim unavailable.
