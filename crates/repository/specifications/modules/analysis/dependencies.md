# Dependency observations

**ZIP-REPOSITORY-ANALYSIS-DEPENDENCIES-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/analysis/dependencies.rs`

## Required implementation behavior

Extract known manifest shapes with adapter and record source path/range. Flag conflicts or unresolved declarations, avoid interpreting arbitrary build logic.

## Decision procedure

Parse the pinned manifest with the selected data parser. Record package key, constraint and declaration span. Keep unsupported dynamic declarations unresolved without running build logic. Conflicting constraints retain both sources.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    UnsupportedCapability,
    VerificationMismatch,
    Conflict,
}
struct Facts {
    expected_manifest: [u8; 32],
    observed_manifest: [u8; 32],
    format_supported: bool,
    anchors_valid: bool,
    declarations_consistent: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_manifest != x.observed_manifest {
        return Err(Stop::StaleRevision);
    }
    if !x.format_supported {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.anchors_valid {
        return Err(Stop::VerificationMismatch);
    }
    if !x.declarations_consistent {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn repository_analysis_dependencies() {
    let ok = Facts {
        expected_manifest: [1; 32],
        observed_manifest: [1; 32],
        format_supported: true,
        anchors_valid: true,
        declarations_consistent: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_manifest: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            format_supported: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            anchors_valid: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            declarations_consistent: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-ANALYSIS-DEPENDENCIES-T01.** Unrecognized manifest yields partial observation, no fabricated dependencies.
