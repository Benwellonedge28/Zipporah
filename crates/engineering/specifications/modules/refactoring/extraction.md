# Behavior-preserving extraction

**ZIP-ENGINEERING-REFACTORING-EXTRACTION-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/refactoring/extraction.rs`

## Required implementation behavior

Identify selected statements and capture dependencies/control flow, preserve order/ownership, stage candidate with equivalence tests.

## Decision procedure

Bind selected statements to their original spans. Compute live inputs, outputs and all exits including early returns and loop breaks. Model each exit in the proposed call and compare destruction order before issuing an edit.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Incomplete,
    Conflict,
}
struct Facts {
    expected_selection: [u8; 32],
    observed_selection: [u8; 32],
    captures_known: bool,
    control_preserved: bool,
    drop_order_preserved: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_selection != x.observed_selection {
        return Err(Stop::Stale);
    }
    if !x.captures_known {
        return Err(Stop::Incomplete);
    }
    if !x.control_preserved {
        return Err(Stop::Conflict);
    }
    if !x.drop_order_preserved {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn engineering_refactoring_extraction() {
    let ok = Facts {
        expected_selection: [1; 32],
        observed_selection: [1; 32],
        captures_known: true,
        control_preserved: true,
        drop_order_preserved: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_selection: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            captures_known: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            control_preserved: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            drop_order_preserved: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REFACTORING-EXTRACTION-T01.** Non-local control escape cannot be silently dropped.
