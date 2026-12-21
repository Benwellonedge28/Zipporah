# Invariant declaration

**ZIP-VERIFICATION-FORMAL-INVARIANTS-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/formal/invariants.rs`

## Required implementation behavior

Require stable ID, reachable-state predicate and scope. Counterexamples reference checked model digest, fixture and actual observed trace.

## Decision procedure

Replay initial state and labelled transitions. Compare final valuation with the pinned invariant. Preserve a reachable violation as failure.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    FactUnverified,
}
struct Facts {
    expected_predicate: [u8; 32],
    observed_predicate: [u8; 32],
    expected_model: [u8; 32],
    observed_model: [u8; 32],
    reachable: bool,
    trace_checked: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_predicate != x.observed_predicate {
        return Err(Stop::EvidenceStale);
    }
    if x.expected_model != x.observed_model {
        return Err(Stop::EvidenceStale);
    }
    if !x.reachable {
        return Err(Stop::FactUnverified);
    }
    if !x.trace_checked {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_formal_invariants() {
    let ok = Facts {
        expected_predicate: [1; 32],
        observed_predicate: [1; 32],
        expected_model: [1; 32],
        observed_model: [1; 32],
        reachable: true,
        trace_checked: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_predicate: [2; 32],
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
            reachable: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
    assert_eq!(
        check(&Facts {
            trace_checked: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-FORMAL-INVARIANTS-T01.** Proof over a different invariant revision cannot qualify current candidate.
