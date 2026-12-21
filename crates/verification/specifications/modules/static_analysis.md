# Bounded static checker adapter

**ZIP-VERIFICATION-STATIC-ANALYSIS-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/static_analysis.rs`

## Required implementation behavior

Run qualified checker on immutable snapshot without executing candidate changes. Normalize findings with tool version and source evidence.

## Decision procedure

Select a nonexecuting checker. Normalize diagnostics to source spans and compare scanned files with required inputs. Preserve partial findings on timeout.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    EvidenceStale,
    DeadlineExceeded,
    EvidenceMissing,
}
struct Facts {
    expected_tool: [u8; 32],
    observed_tool: [u8; 32],
    expected_tree: [u8; 32],
    observed_tree: [u8; 32],
    finished_in_time: bool,
    scan_complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_tool != x.observed_tool {
        return Err(Stop::EvidenceStale);
    }
    if x.expected_tree != x.observed_tree {
        return Err(Stop::EvidenceStale);
    }
    if !x.finished_in_time {
        return Err(Stop::DeadlineExceeded);
    }
    if !x.scan_complete {
        return Err(Stop::EvidenceMissing);
    }
    Ok(())
}

#[test]
fn verification_static_analysis() {
    let ok = Facts {
        expected_tool: [1; 32],
        observed_tool: [1; 32],
        expected_tree: [1; 32],
        observed_tree: [1; 32],
        finished_in_time: true,
        scan_complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_tool: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            observed_tree: [2; 32],
            ..ok
        }),
        Err(Stop::EvidenceStale)
    );
    assert_eq!(
        check(&Facts {
            finished_in_time: false,
            ..ok
        }),
        Err(Stop::DeadlineExceeded)
    );
    assert_eq!(
        check(&Facts {
            scan_complete: false,
            ..ok
        }),
        Err(Stop::EvidenceMissing)
    );
}
```

## Acceptance

**ZIP-VERIFICATION-STATIC-ANALYSIS-T01.** Partial scan or timed-out checker cannot pass mandatory gate.
