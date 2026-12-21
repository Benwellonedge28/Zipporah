# Proof evidence validation

**ZIP-VERIFICATION-FORMAL-PROOF-ADAPTER-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/formal/proof_adapter.rs`

## Required implementation behavior

Verify proof artifact with pinned checker/version, model digest and assumptions; separate theorem acceptance from system implementation evidence.

## Decision procedure

Compare theorem and assumptions before checking. Bind receipt to exact proof bytes and theorem. Restrict positive claims to the model.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    EvidenceConflict,
    FactUnverified,
}
struct Facts {
    expected_checker: [u8; 32],
    observed_checker: [u8; 32],
    expected_model: [u8; 32],
    observed_model: [u8; 32],
    expected_assumptions: [u8; 32],
    observed_assumptions: [u8; 32],
    proof_checked: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_checker != x.observed_checker {
        return Err(Stop::EvidenceStale);
    }
    if x.expected_model != x.observed_model {
        return Err(Stop::EvidenceStale);
    }
    if x.expected_assumptions != x.observed_assumptions {
        return Err(Stop::EvidenceConflict);
    }
    if !x.proof_checked {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_formal_proof_adapter() {
    let ok = Facts {
        expected_checker: [1; 32],
        observed_checker: [1; 32],
        expected_model: [1; 32],
        observed_model: [1; 32],
        expected_assumptions: [1; 32],
        observed_assumptions: [1; 32],
        proof_checked: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_checker: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            observed_model: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            observed_assumptions: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceConflict)
    );
    assert_eq!(
        check(&Facts {
            proof_checked: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-FORMAL-PROOF-ADAPTER-T01.** A valid proof for another model is rejected.
