# Bitbucket provider mapping

**ZIP-REPOSITORY-PROVIDERS-BITBUCKET-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/providers/bitbucket.rs`

## Required implementation behavior

Use stable workspace/repository identity and qualified PR capability. Keep endpoint and token audience bound; unsupported check state remains unknown.

## Decision procedure

Resolve workspace and repository UUIDs together. Use audience-bound credentials and retain native pull request identity. Require a qualified status translation for each mandatory head check. Unknown responses remain unverified.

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
    audience_valid: bool,
    expected_workspace: [u8; 32],
    observed_workspace: [u8; 32],
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    checks_supported: bool,
    expected_head: [u8; 32],
    observed_head: [u8; 32],
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.audience_valid {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_workspace != x.observed_workspace {
        return Err(Stop::StaleRevision);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if !x.checks_supported {
        return Err(Stop::UnsupportedCapability);
    }
    if x.expected_head != x.observed_head {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_providers_bitbucket() {
    let ok = Facts {
        audience_valid: true,
        expected_workspace: [1; 32],
        observed_workspace: [1; 32],
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        checks_supported: true,
        expected_head: [1; 32],
        observed_head: [1; 32],
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            audience_valid: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_workspace: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_repository: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            checks_supported: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            observed_head: [2; 32],
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PROVIDERS-BITBUCKET-T01.** Unqualified checks cannot satisfy an acceptance gate.
