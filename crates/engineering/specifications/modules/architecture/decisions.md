# Versioned architectural decision record

**ZIP-ENGINEERING-ARCHITECTURE-DECISIONS-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/architecture/decisions.rs`

## Required implementation behavior

Capture issue, reviewed alternatives, decision, authority, impact and superseded revisions. Preserve old decision provenance.

## Decision procedure

Link the signed disposition to the issue and selected alternative. Compare the current decision digest before appending a successor. Preserve the original decision and both rationales on conflict.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Conflict,
    Incomplete,
}
struct Facts {
    authority: bool,
    expected_predecessor: [u8; 32],
    observed_predecessor: [u8; 32],
    alternatives: bool,
    impact: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.authority {
        return Err(Stop::Denied);
    }
    if x.expected_predecessor != x.observed_predecessor {
        return Err(Stop::Conflict);
    }
    if !x.alternatives {
        return Err(Stop::Incomplete);
    }
    if !x.impact {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_architecture_decisions() {
    let ok = Facts {
        authority: true,
        expected_predecessor: [1; 32],
        observed_predecessor: [1; 32],
        alternatives: true,
        impact: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            authority: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_predecessor: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            alternatives: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            impact: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-ARCHITECTURE-DECISIONS-T01.** Draft decision cannot silently override current governing choice.
