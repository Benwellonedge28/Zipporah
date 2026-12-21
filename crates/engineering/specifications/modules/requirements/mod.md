# Requirements pipeline boundary

**ZIP-ENGINEERING-REQUIREMENTS-MOD-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/requirements/mod.rs`

## Required implementation behavior

Expose extraction, specification, traceability and validation with explicit proposal vs verified provenance.

## Decision procedure

Process extraction, specification and validation in that order. Keep proposals separate from signed normative revisions. Link approved records to trace evidence only after validating the approving actor.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Conflict,
    Blocked,
    Incomplete,
}
struct Facts {
    expected_source_bundle: [u8; 32],
    observed_source_bundle: [u8; 32],
    identifiers_unique: bool,
    normative_review: bool,
    trace_complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_source_bundle != x.observed_source_bundle {
        return Err(Stop::Stale);
    }
    if !x.identifiers_unique {
        return Err(Stop::Conflict);
    }
    if !x.normative_review {
        return Err(Stop::Blocked);
    }
    if !x.trace_complete {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_requirements_mod() {
    let ok = Facts {
        expected_source_bundle: [1; 32],
        observed_source_bundle: [1; 32],
        identifiers_unique: true,
        normative_review: true,
        trace_complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_source_bundle: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            identifiers_unique: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            normative_review: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
    assert_eq!(
        check(&Facts {
            trace_complete: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REQUIREMENTS-MOD-T01.** Extracted text cannot become approved requirement by dispatch alone.
