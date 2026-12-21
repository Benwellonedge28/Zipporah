# Repository path and artifact classification

**ZIP-REPOSITORY-ANALYSIS-STRUCTURE-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/analysis/structure.rs`

## Required implementation behavior

Produce normalized directory/file tree under cursor and stable category labels. Preserve source modes/object digests and report incomplete traversal.

## Decision procedure

Walk tree entries by raw path bytes and retain each mode and object ID. Record links as entries without dereferencing them. Advance a tree-bound cursor only after a complete entry and keep unsupported modes in diagnostics.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    UnsupportedCapability,
    VerificationMismatch,
}
struct Facts {
    expected_tree: [u8; 32],
    observed_tree: [u8; 32],
    cursor_bound: bool,
    modes_known: bool,
    complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_tree != x.observed_tree {
        return Err(Stop::StaleRevision);
    }
    if !x.cursor_bound {
        return Err(Stop::StaleRevision);
    }
    if !x.modes_known {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.complete {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_analysis_structure() {
    let ok = Facts {
        expected_tree: [1; 32],
        observed_tree: [1; 32],
        cursor_bound: true,
        modes_known: true,
        complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_tree: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            cursor_bound: false,
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            modes_known: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            complete: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-ANALYSIS-STRUCTURE-T01.** Unsupported binary or symlink entry remains explicit.
