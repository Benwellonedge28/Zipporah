# Approved history rewrite

**ZIP-REPOSITORY-GIT-REBASE-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/rebase.rs`

## Required implementation behavior

Operate on owned worktree only with explicit grant of base/head and controlled conflict policy. Return new candidate for review; no default push follows.

## Decision procedure

Freeze the source chain in parent order. Replay into a disposable worktree under exclusive lease. Stop at the first conflict and preserve the original ref for recovery. A clean replay returns a candidate requiring fresh review before any remote action.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    Conflict,
}
struct Facts {
    private_ref: bool,
    rewrite_grant: bool,
    expected_old_head: [u8; 32],
    observed_old_head: [u8; 32],
    expected_new_base: [u8; 32],
    observed_new_base: [u8; 32],
    replay_clean: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.private_ref {
        return Err(Stop::ScopeDenied);
    }
    if !x.rewrite_grant {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_old_head != x.observed_old_head {
        return Err(Stop::StaleRevision);
    }
    if x.expected_new_base != x.observed_new_base {
        return Err(Stop::StaleRevision);
    }
    if !x.replay_clean {
        return Err(Stop::Conflict);
    }
    Ok(())
}

#[test]
fn repository_git_rebase() {
    let ok = Facts {
        private_ref: true,
        rewrite_grant: true,
        expected_old_head: [1; 32],
        observed_old_head: [1; 32],
        expected_new_base: [1; 32],
        observed_new_base: [1; 32],
        replay_clean: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            private_ref: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            rewrite_grant: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_old_head: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_new_base: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            replay_clean: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-REBASE-T01.** Rewrite of shared ref is denied, cancellation preserves original ref or recoverable lease.
