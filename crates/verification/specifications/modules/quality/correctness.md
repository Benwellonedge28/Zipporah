# Behavior qualification

**ZIP-VERIFICATION-QUALITY-CORRECTNESS-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/quality/correctness.rs`

## Required implementation behavior

Map normative claims to executable or approved manual checks against immutable candidate, compare expected with actual and preserve evidence.

## Decision procedure

Resolve each claim to an executed case or qualified manual check. Compare observed results with expected values after verifying provenance. Mismatch is failing evidence.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    EvidenceMissing,
    FactUnverified,
}
struct Facts {
    expected_claim: [u8; 32],
    observed_claim: [u8; 32],
    expected_candidate: [u8; 32],
    observed_candidate: [u8; 32],
    observed: bool,
    source_verified: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_claim != x.observed_claim {
        return Err(Stop::EvidenceStale);
    }
    if x.expected_candidate != x.observed_candidate {
        return Err(Stop::EvidenceStale);
    }
    if !x.observed {
        return Err(Stop::EvidenceMissing);
    }
    if !x.source_verified {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_quality_correctness() {
    let ok = Facts {
        expected_claim: [1; 32],
        observed_claim: [1; 32],
        expected_candidate: [1; 32],
        observed_candidate: [1; 32],
        observed: true,
        source_verified: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_claim: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            observed_candidate: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            observed: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            source_verified: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-QUALITY-CORRECTNESS-T01.** Plausible generated prose cannot substitute for observed behavior.
