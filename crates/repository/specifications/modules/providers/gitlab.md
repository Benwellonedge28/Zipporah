# GitLab provider mapping

**ZIP-REPOSITORY-PROVIDERS-GITLAB-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/providers/gitlab.rs`

## Required implementation behavior

Resolve immutable project ID; map merge-request labels and state to common receipt while preserving provider IDs. Unadvertised capability denies. Separate branch push authorization.

## Decision procedure

Resolve the numeric project identity on the configured instance before processing a merge request. Retain both project and request identifiers when translating state. Path reuse by another project invalidates the binding and grants no branch operation.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    UnsupportedCapability,
    Conflict,
}
struct Facts {
    expected_project: [u8; 32],
    observed_project: [u8; 32],
    feature_supported: bool,
    expected_target: [u8; 32],
    observed_target: [u8; 32],
    expected_source: [u8; 32],
    observed_source: [u8; 32],
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_project != x.observed_project {
        return Err(Stop::StaleRevision);
    }
    if !x.feature_supported {
        return Err(Stop::UnsupportedCapability);
    }
    if x.expected_target != x.observed_target {
        return Err(Stop::Conflict);
    }
    if x.expected_source != x.observed_source {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn repository_providers_gitlab() {
    let ok = Facts {
        expected_project: [1; 32],
        observed_project: [1; 32],
        feature_supported: true,
        expected_target: [1; 32],
        observed_target: [1; 32],
        expected_source: [1; 32],
        observed_source: [1; 32],
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_project: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            feature_supported: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            observed_target: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            observed_source: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PROVIDERS-GITLAB-T01.** Same project path reused with different project ID blocks effect.
