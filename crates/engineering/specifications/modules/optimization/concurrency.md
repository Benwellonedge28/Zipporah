# Concurrency optimization checks

**ZIP-ENGINEERING-OPTIMIZATION-CONCURRENCY-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/optimization/concurrency.rs`

## Required implementation behavior

Define invariants, synchronization and ownership, then test race, cancellation and resource pressure against candidate.

## Decision procedure

Replay the same interleaving with cancellation just before and just after submission. Group receipts by operation key and pair each acquired lease with settlement. A duplicate effect or live orphan invalidates throughput results.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    VerificationFailed,
}
struct Facts {
    expected_schedule: [u8; 32],
    observed_schedule: [u8; 32],
    unique_effects: bool,
    cleanup_balanced: bool,
    invariants_hold: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_schedule != x.observed_schedule {
        return Err(Stop::Stale);
    }
    if !x.unique_effects {
        return Err(Stop::VerificationFailed);
    }
    if !x.cleanup_balanced {
        return Err(Stop::VerificationFailed);
    }
    if !x.invariants_hold {
        return Err(Stop::VerificationFailed);
    }
    Ok(())
}

#[test]
fn engineering_optimization_concurrency() {
    let ok = Facts {
        expected_schedule: [1; 32],
        observed_schedule: [1; 32],
        unique_effects: true,
        cleanup_balanced: true,
        invariants_hold: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_schedule: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            unique_effects: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            cleanup_balanced: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            invariants_hold: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-OPTIMIZATION-CONCURRENCY-T01.** Throughput gain cannot mask duplicate effects or lost cleanup.
