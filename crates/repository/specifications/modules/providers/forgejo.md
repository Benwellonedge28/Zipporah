# Forgejo provider mapping

**ZIP-REPOSITORY-PROVIDERS-FORGEJO-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/providers/forgejo.rs`

## Required implementation behavior

Bind configured origin and stable repo identity. Negotiate deployed version capabilities and redact upstream errors; no inference from compatible route names.

## Decision procedure

Match the configured instance and discovered version to a reviewed capability profile. Use the declared operation mapping only. Return a sanitized unsupported result for an unqualified deployment, even when route names resemble a known instance.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    UnsupportedCapability,
}
struct Facts {
    origin_allowed: bool,
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    expected_server_profile: [u8; 32],
    observed_server_profile: [u8; 32],
    feature_proven: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.origin_allowed {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if x.expected_server_profile != x.observed_server_profile {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.feature_proven {
        return Err(Stop::UnsupportedCapability);
    }
    Ok(())
}

#[test]
fn repository_providers_forgejo() {
    let ok = Facts {
        origin_allowed: true,
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        expected_server_profile: [1; 32],
        observed_server_profile: [1; 32],
        feature_proven: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            origin_allowed: false,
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
            observed_server_profile: [2; 32],
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            feature_proven: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PROVIDERS-FORGEJO-T01.** Different server version with no qualified feature gives unsupported outcome.
