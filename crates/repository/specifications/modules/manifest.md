# Snapshot manifest

**ZIP-REPOSITORY-MANIFEST-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/manifest.rs`

## Required implementation behavior

Record repository ID, commit ID, tree reference, instructions digest, tool/adapter capability and validation evidence. Keep object IDs typed by algorithm and do not reuse as grants.

## Decision procedure

Encode the stable repository, algorithm-tagged commit and tree, instruction bundle, qualified adapter and validation digests. Re-resolve the original commit before reuse. Reject mismatching instruction evidence even when file contents match.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    InstructionsIncomplete,
    UnsupportedCapability,
}
struct Facts {
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    expected_tree: [u8; 32],
    observed_tree: [u8; 32],
    expected_instructions: [u8; 32],
    observed_instructions: [u8; 32],
    expected_adapter: [u8; 32],
    observed_adapter: [u8; 32],
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if x.expected_tree != x.observed_tree {
        return Err(Stop::StaleRevision);
    }
    if x.expected_instructions != x.observed_instructions {
        return Err(Stop::InstructionsIncomplete);
    }
    if x.expected_adapter != x.observed_adapter {
        return Err(Stop::UnsupportedCapability);
    }
    Ok(())
}

#[test]
fn repository_manifest() {
    let ok = Facts {
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        expected_tree: [1; 32],
        observed_tree: [1; 32],
        expected_instructions: [1; 32],
        observed_instructions: [1; 32],
        expected_adapter: [1; 32],
        observed_adapter: [1; 32],
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_repository: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_tree: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_instructions: [2; 32],
            ..ok
        }),
        Err(Stop::InstructionsIncomplete)
    );
    assert_eq!(
        check(&Facts {
            observed_adapter: [2; 32],
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-MANIFEST-T01.** Manifest with different repo ID or instructions digest fails revalidation.
