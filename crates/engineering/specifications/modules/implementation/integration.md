# Candidate integration workflow

**ZIP-ENGINEERING-IMPLEMENTATION-INTEGRATION-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/implementation/integration.rs`

## Required implementation behavior

Build/verify on pinned staged candidate with scoped tests; preserve actual result and effect receipts. Publication is independently granted.

## Decision procedure

Freeze the staged tree before requesting compilation. Collect independent test reports and command receipts by ID. A successful build only permits further checks. Return the verified tree for separate effect approval, leaving publication counters zero.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    VerificationFailed,
    Incomplete,
}
struct Facts {
    expected_tested_tree: [u8; 32],
    observed_tested_tree: [u8; 32],
    compiled: bool,
    required_tests: bool,
    receipts_complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_tested_tree != x.observed_tested_tree {
        return Err(Stop::Stale);
    }
    if !x.compiled {
        return Err(Stop::VerificationFailed);
    }
    if !x.required_tests {
        return Err(Stop::VerificationFailed);
    }
    if !x.receipts_complete {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_implementation_integration() {
    let ok = Facts {
        expected_tested_tree: [1; 32],
        observed_tested_tree: [1; 32],
        compiled: true,
        required_tests: true,
        receipts_complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_tested_tree: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            compiled: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            required_tests: false,
            ..ok
        }),
        Err(Stop::VerificationFailed)
    );
    assert_eq!(
        check(&Facts {
            receipts_complete: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-IMPLEMENTATION-INTEGRATION-T01.** Passing compile is not sufficient to deploy or merge.
