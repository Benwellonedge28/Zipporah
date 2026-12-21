# Offline local repository provider

**ZIP-REPOSITORY-PROVIDERS-LOCAL-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/providers/local.rs`

## Required implementation behavior

Use owned rooted worktree with immutable commit identity and structured Git operations. Remote PR/check capability is explicitly unavailable. No externally fetched info during local operation.

## Decision procedure

Resolve the registered local repository through its rooted handle, disable all external helpers and compare the exact staged tree and observed commit. Exercise with a failing DNS hook and no calls. Return unsupported for hosted checks and pull requests.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    VerificationMismatch,
}
struct Facts {
    root_owned: bool,
    egress_disabled: bool,
    expected_worktree: [u8; 32],
    observed_worktree: [u8; 32],
    expected_commit: [u8; 32],
    observed_commit: [u8; 32],
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.root_owned {
        return Err(Stop::ScopeDenied);
    }
    if !x.egress_disabled {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_worktree != x.observed_worktree {
        return Err(Stop::StaleRevision);
    }
    if x.expected_commit != x.observed_commit {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_providers_local() {
    let ok = Facts {
        root_owned: true,
        egress_disabled: true,
        expected_worktree: [1; 32],
        observed_worktree: [1; 32],
        expected_commit: [1; 32],
        observed_commit: [1; 32],
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            root_owned: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            egress_disabled: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_worktree: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_commit: [2; 32],
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-PROVIDERS-LOCAL-T01.** Offline deterministic fixture exercises inspect, staged diff and approved commit without DNS.
