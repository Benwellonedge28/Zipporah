# Engineering planning boundary

**ZIP-ENGINEERING-LIB-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/lib.rs`

## Required implementation behavior

Expose requirements, design, staged implementation, refactoring and review. Repository writes require scoped effect service.

## Decision procedure

Construct the read facade from injected references only. Require a separate writer binding when preparing an edit. Verify construction with no filesystem and no provider, then request a writer without a lease and observe denial before staging.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Incomplete,
    Stale,
    Denied,
}
struct Facts {
    ports_bound: bool,
    expected_plan: [u8; 32],
    observed_plan: [u8; 32],
    scoped_writer: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.ports_bound {
        return Err(Stop::Incomplete);
    }
    if x.expected_plan != x.observed_plan {
        return Err(Stop::Stale);
    }
    if !x.scoped_writer {
        return Err(Stop::Denied);
    }
    Ok(())
}

#[test]
fn engineering_lib() {
    let ok = Facts {
        ports_bound: true,
        expected_plan: [1; 32],
        observed_plan: [1; 32],
        scoped_writer: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            ports_bound: false,
            ..ok
        }),
        Err(Stop::Incomplete)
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
            scoped_writer: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-LIB-T01.** Import cannot change files or contact providers.
