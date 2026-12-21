# Cross-artifact consistency gate

**ZIP-VERIFICATION-QUALITY-CONSISTENCY-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/quality/consistency.rs`

## Required implementation behavior

Compare authority, schema, revision and requirement across contract, artifact and evidence. Record concrete conflicting values and owners.

## Decision procedure

Convert quantities into canonical units with checked arithmetic and compare normalized bindings at the same policy revision. Preserve both owners on disagreement.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    EvidenceConflict,
}
struct Facts {
    expected_schema: [u8; 32],
    observed_schema: [u8; 32],
    expected_authority: [u8; 32],
    observed_authority: [u8; 32],
    expected_normalized_limit: [u8; 32],
    observed_normalized_limit: [u8; 32],
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_schema != x.observed_schema {
        return Err(Stop::EvidenceStale);
    }
    if x.expected_authority != x.observed_authority {
        return Err(Stop::EvidenceConflict);
    }
    if x.expected_normalized_limit != x.observed_normalized_limit {
        return Err(Stop::EvidenceConflict);
    }
    Ok(())
}

#[test]
fn verification_quality_consistency() {
    let ok = Facts {
        expected_schema: [1; 32],
        observed_schema: [1; 32],
        expected_authority: [1; 32],
        observed_authority: [1; 32],
        expected_normalized_limit: [1; 32],
        observed_normalized_limit: [1; 32],
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_schema: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            observed_authority: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceConflict)
    );
    assert_eq!(
        check(&Facts {
            observed_normalized_limit: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceConflict)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-QUALITY-CONSISTENCY-T01.** Conflicting normative budget values block review.
