# Candidate content gaps

**ZIP-REPOSITORY-ANALYSIS-PLACEHOLDERS-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/analysis/placeholders.rs`

## Required implementation behavior

Use explicit heuristics for empty files, repeated boilerplate and markers. Preserve paths/source evidence and require context review. Do not silently replace candidates.

## Decision procedure

Match configured markers in the pinned text and retain exact byte offsets. Treat empty content as a separate observation. Require contextual review before confirming a finding, including a marker occurring only in a quoted example.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    VerificationMismatch,
}
struct Facts {
    expected_blob: [u8; 32],
    observed_blob: [u8; 32],
    marker_located: bool,
    contextual_review: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_blob != x.observed_blob {
        return Err(Stop::StaleRevision);
    }
    if !x.marker_located {
        return Err(Stop::VerificationMismatch);
    }
    if !x.contextual_review {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_analysis_placeholders() {
    let ok = Facts {
        expected_blob: [1; 32],
        observed_blob: [1; 32],
        marker_located: true,
        contextual_review: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_blob: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            marker_located: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            contextual_review: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-ANALYSIS-PLACEHOLDERS-T01.** False-positive fixture produces candidate status requiring review.
