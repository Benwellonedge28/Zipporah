# Verification boundary

**ZIP-VERIFICATION-LIB-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/lib.rs`

## Required implementation behavior

Expose plan, verification runner, evidence and verdict. Observed checks are injected through qualified interfaces. No outbound effect from a library import.

## Decision procedure

Link a local reader and injected runner without starting either. Resolve inputs before consuming a receipt. Exercise with zero outbound calls.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    RunnerUnavailable,
    EvidenceMissing,
    FactUnverified,
}
struct Facts {
    expected_plan: [u8; 32],
    observed_plan: [u8; 32],
    runner_available: bool,
    store_bound: bool,
    receipt_verified: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_plan != x.observed_plan {
        return Err(Stop::EvidenceStale);
    }
    if !x.runner_available {
        return Err(Stop::RunnerUnavailable);
    }
    if !x.store_bound {
        return Err(Stop::EvidenceMissing);
    }
    if !x.receipt_verified {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_lib() {
    let ok = Facts {
        expected_plan: [1; 32],
        observed_plan: [1; 32],
        runner_available: true,
        store_bound: true,
        receipt_verified: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_plan: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            runner_available: false,
            ..ok
        }),
        Err(Stop::RunnerUnavailable)
    );
    assert_eq!(
        check(&Facts {
            store_bound: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            receipt_verified: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-LIB-T01.** A mock runner and local evidence store suffice to evaluate a gate.
