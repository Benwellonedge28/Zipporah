# GitHub provider mapping

**ZIP-REPOSITORY-PROVIDERS-GITHUB-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/providers/github.rs`

## Required implementation behavior

Bind authenticated repository immutable ID; use typed API/client refs, conditional branch semantics where available, and exact PR/base/head/marker reconciliation. Scope token to adapter only.

## Decision procedure

After loss of a response, read the immutable repository and exact ref. For a pull request inspect all matching pages, compare base, head, draft flag and marker, then record one matching effect. Multiple plausible results remain unresolved and cannot trigger another write.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    Conflict,
    UnknownEffect,
}
struct Facts {
    scope_live: bool,
    expected_repository: [u8; 32],
    observed_repository: [u8; 32],
    expected_base: [u8; 32],
    observed_base: [u8; 32],
    expected_head: [u8; 32],
    observed_head: [u8; 32],
    unique_marker: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.scope_live {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_repository != x.observed_repository {
        return Err(Stop::StaleRevision);
    }
    if x.expected_base != x.observed_base {
        return Err(Stop::Conflict);
    }
    if x.expected_head != x.observed_head {
        return Err(Stop::Conflict);
    }
    if !x.unique_marker {
        return Err(Stop::UnknownEffect);
    }
    Ok(())
}

#[test]
fn repository_providers_github() {
    let ok = Facts {
        scope_live: true,
        expected_repository: [1; 32],
        observed_repository: [1; 32],
        expected_base: [1; 32],
        observed_base: [1; 32],
        expected_head: [1; 32],
        observed_head: [1; 32],
        unique_marker: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            scope_live: false,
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
            observed_base: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            observed_head: [2; 32],
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            unique_marker: false,
            ..ok
        }),
        Err(Stop::UnknownEffect)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PROVIDERS-GITHUB-T01.** Lost push or PR acknowledgement reconciles one expected checked result.
