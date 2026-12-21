# Required scope qualification

**ZIP-VERIFICATION-QUALITY-COMPLETENESS-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/quality/completeness.rs`

## Required implementation behavior

Compare declared inventory against independently observed boundary. Report absent, unsupported and unverified entries distinctly.

## Decision procedure

Compare observed and declared keys in sorted order. Keep absent, unsupported and unverified entries separate. A draft satisfies presence only.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    EvidenceMissing,
    RunnerUnavailable,
    FactUnverified,
}
struct Facts {
    expected_inventory: [u8; 32],
    observed_inventory: [u8; 32],
    present: bool,
    supported: bool,
    independently_observed: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_inventory != x.observed_inventory {
        return Err(Stop::EvidenceStale);
    }
    if !x.present {
        return Err(Stop::EvidenceMissing);
    }
    if !x.supported {
        return Err(Stop::RunnerUnavailable);
    }
    if !x.independently_observed {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_quality_completeness() {
    let ok = Facts {
        expected_inventory: [1; 32],
        observed_inventory: [1; 32],
        present: true,
        supported: true,
        independently_observed: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_inventory: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            present: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            supported: false,
            ..ok
        }),
        Err(Stop::RunnerUnavailable)
    );
    assert_eq!(
        check(&Facts {
            independently_observed: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-QUALITY-COMPLETENESS-T01.** Presence of a draft cannot be counted as implementation-ready completion.
