# Architecture contract boundary

**ZIP-ENGINEERING-ARCHITECTURE-MOD-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/architecture/mod.rs`

## Required implementation behavior

Route system/component/interface/graph decisions through pinned reviewable DTOs. No feature implements itself by diagram update.

## Decision procedure

Freeze component, system, edge and interface revisions in sorted ID order. Treat an absent review as draft. Route qualified bundles to design review only and verify adapter registration count stays zero.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Incomplete,
    Conflict,
}
struct Facts {
    expected_bundle: [u8; 32],
    observed_bundle: [u8; 32],
    reviewed: bool,
    graph_consistent: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_bundle != x.observed_bundle {
        return Err(Stop::Stale);
    }
    if !x.reviewed {
        return Err(Stop::Incomplete);
    }
    if !x.graph_consistent {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn engineering_architecture_mod() {
    let ok = Facts {
        expected_bundle: [1; 32],
        observed_bundle: [1; 32],
        reviewed: true,
        graph_consistent: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_bundle: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            reviewed: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            graph_consistent: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-ARCHITECTURE-MOD-T01.** Changing an architecture draft does not activate an adapter.
