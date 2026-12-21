# Observed sandboxed checks

**ZIP-VERIFICATION-DYNAMIC-ANALYSIS-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/dynamic_analysis.rs`

## Required implementation behavior

Run only approved executable fixtures in qualified sandbox with admitted resources and capture actual runtime observations. No automatic acceptance from exit code alone.

## Decision procedure

Bind sandbox and command before launch. Record termination separately from parser output. A successful exit without a report blocks.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    EvidenceStale,
    EvidenceMissing,
    FactUnverified,
}
struct Facts {
    sandbox: bool,
    expected_executable: [u8; 32],
    observed_executable: [u8; 32],
    report_present: bool,
    report_valid: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.sandbox {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_executable != x.observed_executable {
        return Err(Stop::EvidenceStale);
    }
    if !x.report_present {
        return Err(Stop::EvidenceMissing);
    }
    if !x.report_valid {
        return Err(Stop::FactUnverified);
    }
    Ok(())
}

#[test]
fn verification_dynamic_analysis() {
    let ok = Facts {
        sandbox: true,
        expected_executable: [1; 32],
        observed_executable: [1; 32],
        report_present: true,
        report_valid: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            sandbox: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_executable: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            report_present: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
    assert_eq!(
        check(&Facts {
            report_valid: false,
            ..ok
        }),
        Err(Stop::FactUnverified)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-DYNAMIC-ANALYSIS-T01.** A missing expected report blocks even with zero exit code.
