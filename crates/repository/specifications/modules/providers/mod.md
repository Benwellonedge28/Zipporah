# Repository provider port

**ZIP-REPOSITORY-PROVIDERS-MOD-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/providers/mod.rs`

## Required implementation behavior

Negotiate identity, read/fetch, branch, PR and checks capabilities separately. Normalize effect uncertainty and provider limits. Provider does not grant authority.

## Decision procedure

Resolve one provider from the registered origin and identity. Intersect requested features with its qualified profile and tighten local quotas to provider limits. A missing capability ends negotiation without fallback to another origin or credential.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    UnsupportedCapability,
    BudgetExceeded,
}
struct Facts {
    origin_allowed: bool,
    expected_provider: [u8; 32],
    observed_provider: [u8; 32],
    requested_feature: bool,
    limits_admitted: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.origin_allowed {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_provider != x.observed_provider {
        return Err(Stop::StaleRevision);
    }
    if !x.requested_feature {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.limits_admitted {
        return Err(Stop::BudgetExceeded);
    }
    Ok(())
}

#[test]
fn repository_providers_mod() {
    let ok = Facts {
        origin_allowed: true,
        expected_provider: [1; 32],
        observed_provider: [1; 32],
        requested_feature: true,
        limits_admitted: true,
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
            observed_provider: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            requested_feature: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            limits_admitted: false,
            ..ok
        }),
        Err(Stop::BudgetExceeded)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PROVIDERS-MOD-T01.** Missing feature remains unavailable instead of selecting a different provider.
