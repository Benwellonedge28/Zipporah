# PR effect boundary

**ZIP-REPOSITORY-PULL-REQUESTS-MOD-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/pull_requests/mod.rs`

## Required implementation behavior

Expose creation, review, checks, status and reconciliation separately. Scope restrictions and publication approval are prerequisites, not defaults.

## Decision procedure

Route inspection through a read-only handle. For a mutation require live effect authority and a sealed request before resolving a writer. Pass the original operation identity into reconciliation and never upgrade a read to a write.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    UnsupportedCapability,
}
struct Facts {
    operation_scoped: bool,
    expected_request: [u8; 32],
    observed_request: [u8; 32],
    feature_supported: bool,
    approval_if_writing: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.operation_scoped {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_request != x.observed_request {
        return Err(Stop::StaleRevision);
    }
    if !x.feature_supported {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.approval_if_writing {
        return Err(Stop::ScopeDenied);
    }
    Ok(())
}

#[test]
fn repository_pull_requests_mod() {
    let ok = Facts {
        operation_scoped: true,
        expected_request: [1; 32],
        observed_request: [1; 32],
        feature_supported: true,
        approval_if_writing: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            operation_scoped: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_request: [2; 32],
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
            approval_if_writing: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PULL-REQUESTS-MOD-T01.** Inspection does not produce write side effects.
