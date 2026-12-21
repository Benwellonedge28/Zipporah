# Gitea provider mapping

**ZIP-REPOSITORY-PROVIDERS-GITEA-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/providers/gitea.rs`

## Required implementation behavior

Bind repository identity and configured origin, negotiate current supported ref and PR protocols. Do not reuse credentials/config from another provider.

## Decision procedure

Bind scheme, host, port and deployment prefix to the credential handle. Reject origin drift before authentication. Negotiate ref updates and pull request features independently and stop on an unsupported operation.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    UnsupportedCapability,
}
struct Facts {
    expected_credential_origin: [u8; 32],
    observed_credential_origin: [u8; 32],
    audience_valid: bool,
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    protocol_supported: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_credential_origin != x.observed_credential_origin {
        return Err(Stop::ScopeDenied);
    }
    if !x.audience_valid {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if !x.protocol_supported {
        return Err(Stop::UnsupportedCapability);
    }
    Ok(())
}

#[test]
fn repository_providers_gitea() {
    let ok = Facts {
        expected_credential_origin: [1; 32],
        observed_credential_origin: [1; 32],
        audience_valid: true,
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        protocol_supported: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_credential_origin: [2; 32],
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            audience_valid: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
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
            protocol_supported: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PROVIDERS-GITEA-T01.** Changed origin cannot inherit Gitea credential capability.
