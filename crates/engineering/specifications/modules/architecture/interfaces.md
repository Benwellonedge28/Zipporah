# Typed API and compatibility

**ZIP-ENGINEERING-ARCHITECTURE-INTERFACES-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/architecture/interfaces.rs`

## Required implementation behavior

Pin interface version, complete Rust signatures, error semantics and permission/ownership contracts. Check against negotiated consumer/provider fixture.

## Decision procedure

Resolve the negotiated major before matching input ownership, result lifetime and error variants. Compile a consumer that keeps the result through its promised lifetime and require the shorter-borrow misuse fixture to fail.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Unsupported,
    Conflict,
    Blocked,
}
struct Facts {
    expected_major_schema: [u8; 32],
    observed_major_schema: [u8; 32],
    expected_borrow_contract: [u8; 32],
    observed_borrow_contract: [u8; 32],
    expected_failure_contract: [u8; 32],
    observed_failure_contract: [u8; 32],
    consumer_exercised: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_major_schema != x.observed_major_schema {
        return Err(Stop::Unsupported);
    }
    if x.expected_borrow_contract != x.observed_borrow_contract {
        return Err(Stop::Conflict);
    }
    if x.expected_failure_contract != x.observed_failure_contract {
        return Err(Stop::Conflict);
    }
    if !x.consumer_exercised {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_architecture_interfaces() {
    let ok = Facts {
        expected_major_schema: [1; 32],
        observed_major_schema: [1; 32],
        expected_borrow_contract: [1; 32],
        observed_borrow_contract: [1; 32],
        expected_failure_contract: [1; 32],
        observed_failure_contract: [1; 32],
        consumer_exercised: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_major_schema: [2; 32],
            ..ok
        }),
        Err(Stop::Unsupported)
    );
    assert_eq!(
        check(&Facts {
            observed_borrow_contract: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            observed_failure_contract: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            consumer_exercised: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-ARCHITECTURE-INTERFACES-T01.** Unsupported major or lifetime mismatch blocks contract qualification.
