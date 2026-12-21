# Evidence-linked requirement extraction

**ZIP-ENGINEERING-REQUIREMENTS-EXTRACTION-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/requirements/extraction.rs`

## Required implementation behavior

Use approved inputs; record exact source spans, actors and unresolved interpretation. Label inferred requirements.

## Decision procedure

Resolve each source byte range and actor at the reviewed revision. Separate explicit obligations from inferred suggestions. Route an ambiguous obligation to human interpretation with the original span and no automatic approval.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Stale,
    Invalid,
    Incomplete,
    Blocked,
}
struct Facts {
    source_allowed: bool,
    expected_source: [u8; 32],
    observed_source: [u8; 32],
    span_valid: bool,
    actor_known: bool,
    wording_unambiguous: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.source_allowed {
        return Err(Stop::Denied);
    }
    if x.expected_source != x.observed_source {
        return Err(Stop::Stale);
    }
    if !x.span_valid {
        return Err(Stop::Invalid);
    }
    if !x.actor_known {
        return Err(Stop::Incomplete);
    }
    if !x.wording_unambiguous {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_requirements_extraction() {
    let ok = Facts {
        source_allowed: true,
        expected_source: [1; 32],
        observed_source: [1; 32],
        span_valid: true,
        actor_known: true,
        wording_unambiguous: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            source_allowed: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_source: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            span_valid: false,
            ..ok
        }),
        Err(Stop::Invalid)
    );
    assert_eq!(
        check(&Facts {
            actor_known: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            wording_unambiguous: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REQUIREMENTS-EXTRACTION-T01.** Ambiguous language yields review candidate, not assumed normative requirement.
