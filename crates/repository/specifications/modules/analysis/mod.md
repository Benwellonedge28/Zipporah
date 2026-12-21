# Read-only repository analysis

**ZIP-REPOSITORY-ANALYSIS-MOD-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/analysis/mod.rs`

## Required implementation behavior

Use bounded pinned snapshot readers. Return diagnostics with source evidence and unsupported capability notes, never edits or commands.

## Decision procedure

Validate the snapshot and cursor before selecting a compatible reader. A missing decoder yields an unsupported diagnostic for the object. Return read observations only and exercise this route with a rejecting writer and zero command invocations.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    UnsupportedCapability,
    VerificationMismatch,
}
struct Facts {
    read_scope: bool,
    expected_snapshot: [u8; 32],
    observed_snapshot: [u8; 32],
    decoder: bool,
    cursor_complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.read_scope {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_snapshot != x.observed_snapshot {
        return Err(Stop::StaleRevision);
    }
    if !x.decoder {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.cursor_complete {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_analysis_mod() {
    let ok = Facts {
        read_scope: true,
        expected_snapshot: [1; 32],
        observed_snapshot: [1; 32],
        decoder: true,
        cursor_complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            read_scope: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_snapshot: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            decoder: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            cursor_complete: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-ANALYSIS-MOD-T01.** Unknown file classification creates no implementation changes.
