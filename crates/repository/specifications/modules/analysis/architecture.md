# Observed architecture claims

**ZIP-REPOSITORY-ANALYSIS-ARCHITECTURE-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/analysis/architecture.rs`

## Required implementation behavior

Bind component boundary and relationships to tangible manifest/source evidence and reviewed revision. Distinguish measured edges from inference.

## Decision procedure

Resolve the declaration span in the manifest blob and the matching import in source. Keep indirect or convention-based relationships in an inferred collection. An absent anchor prevents a verified edge from entering the graph.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    VerificationMismatch,
}
struct Facts {
    expected_snapshot: [u8; 32],
    observed_snapshot: [u8; 32],
    expected_manifest: [u8; 32],
    observed_manifest: [u8; 32],
    anchor_present: bool,
    observed_edge: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_snapshot != x.observed_snapshot {
        return Err(Stop::StaleRevision);
    }
    if x.expected_manifest != x.observed_manifest {
        return Err(Stop::VerificationMismatch);
    }
    if !x.anchor_present {
        return Err(Stop::VerificationMismatch);
    }
    if !x.observed_edge {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_analysis_architecture() {
    let ok = Facts {
        expected_snapshot: [1; 32],
        observed_snapshot: [1; 32],
        expected_manifest: [1; 32],
        observed_manifest: [1; 32],
        anchor_present: true,
        observed_edge: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_snapshot: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_manifest: [2; 32],
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            anchor_present: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            observed_edge: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-ANALYSIS-ARCHITECTURE-T01.** Missing source anchor cannot be presented as verified architecture fact.
