# End-to-end candidate evidence links

**ZIP-ENGINEERING-TRACEABILITY-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/traceability.rs`

## Required implementation behavior

Bind approved requirement IDs, staged diff paths and actual verification reports to one exact candidate. Preserve unresolved and stale links.

## Decision procedure

Join both endpoints of every staged delta to approved requirements and those IDs to current report digests. Report orphan files and obligations separately. Preserve an older passing report only as history.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Incomplete,
}
struct Facts {
    expected_tree: [u8; 32],
    observed_tree: [u8; 32],
    expected_plan: [u8; 32],
    observed_plan: [u8; 32],
    paths_covered: bool,
    reports_current: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_tree != x.observed_tree {
        return Err(Stop::Stale);
    }
    if x.expected_plan != x.observed_plan {
        return Err(Stop::Stale);
    }
    if !x.paths_covered {
        return Err(Stop::Incomplete);
    }
    if !x.reports_current {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_traceability() {
    let ok = Facts {
        expected_tree: [1; 32],
        observed_tree: [1; 32],
        expected_plan: [1; 32],
        observed_plan: [1; 32],
        paths_covered: true,
        reports_current: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_tree: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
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
            paths_covered: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            reports_current: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-TRACEABILITY-T01.** Old candidate evidence cannot certify current change.
