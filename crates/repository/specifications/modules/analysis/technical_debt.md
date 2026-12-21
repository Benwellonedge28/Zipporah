# Qualified findings

**ZIP-REPOSITORY-ANALYSIS-TECHNICAL-DEBT-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/analysis/technical_debt.rs`

## Required implementation behavior

Emit stable finding ID, classified risk, evidence refs and uncertainty. Findings are proposals; no automatic remediation or security claim.

## Decision procedure

Derive a stable finding key from rule version, object identity and span. Attach risk and evidence separately from confidence. Preserve heuristic matches as pending review and require confirmation before reporting verified debt.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    VerificationMismatch,
}
struct Facts {
    expected_rule: [u8; 32],
    observed_rule: [u8; 32],
    expected_source: [u8; 32],
    observed_source: [u8; 32],
    evidence_present: bool,
    confirmed: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_rule != x.observed_rule {
        return Err(Stop::StaleRevision);
    }
    if x.expected_source != x.observed_source {
        return Err(Stop::StaleRevision);
    }
    if !x.evidence_present {
        return Err(Stop::VerificationMismatch);
    }
    if !x.confirmed {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_analysis_technical_debt() {
    let ok = Facts {
        expected_rule: [1; 32],
        observed_rule: [1; 32],
        expected_source: [1; 32],
        observed_source: [1; 32],
        evidence_present: true,
        confirmed: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_rule: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_source: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            evidence_present: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            confirmed: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-ANALYSIS-TECHNICAL-DEBT-T01.** Heuristic-only candidate appears as unconfirmed, not as verified issue.
