# Reviewed layout restructuring

**ZIP-ENGINEERING-REFACTORING-RESTRUCTURING-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/refactoring/restructuring.rs`

## Required implementation behavior

Inventory moved paths, public API impact and cross-links. Require explicit move/deletion scope and revalidate old/new identities.

## Decision procedure

Construct a one-to-one source to destination map. Verify both parents and any deletion authority before staging. Rewrite references against the proposed layout and compare exposed names and visibility before allowing the move.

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
    move_allowed: bool,
    delete_allowed_if_needed: bool,
    expected_path_inventory: [u8; 32],
    observed_path_inventory: [u8; 32],
    links_checked: bool,
    public_api_preserved: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.move_allowed {
        return Err(Stop::Denied);
    }
    if !x.delete_allowed_if_needed {
        return Err(Stop::Denied);
    }
    if x.expected_path_inventory != x.observed_path_inventory {
        return Err(Stop::Stale);
    }
    if !x.links_checked {
        return Err(Stop::Incomplete);
    }
    if !x.public_api_preserved {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn engineering_refactoring_restructuring() {
    let ok = Facts {
        move_allowed: true,
        delete_allowed_if_needed: true,
        expected_path_inventory: [1; 32],
        observed_path_inventory: [1; 32],
        links_checked: true,
        public_api_preserved: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            move_allowed: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            delete_allowed_if_needed: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_path_inventory: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            links_checked: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            public_api_preserved: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REFACTORING-RESTRUCTURING-T01.** Move outside approved parent scope fails before staging.
