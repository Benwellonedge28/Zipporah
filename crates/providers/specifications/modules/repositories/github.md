# GitHub provider boundary

**ZIP-PROVIDERS-REPOSITORIES-GITHUB-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/repositories/github.rs`

## Required implementation behavior

Pin immutable repo ID, expected ref and reviewed operation; inspect exact result and reconcile uncertain writes without blind retry.

## Decision and ownership

Query the pinned repository and expected base. Reuse a uniquely matched draft receipt without sending another create.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Recover,
    Mismatch,
    Reconcile,
    Conflict,
}
pub(crate) fn observe_pr(
    same_repo: bool,
    marker_matches: bool,
    head_matches: bool,
    matches: u64,
) -> Decision {
    if !same_repo {
        return Decision::Mismatch;
    }
    if matches == 0 {
        return Decision::Reconcile;
    }
    if matches != 1 || !marker_matches || !head_matches {
        return Decision::Conflict;
    }
    Decision::Recover
}
#[test]
fn check_observe_pr() {
    assert_eq!(observe_pr(true, true, true, 1), Decision::Recover);
    assert_eq!(observe_pr(true, true, false, 1), Decision::Conflict);
    assert_eq!(observe_pr(true, false, false, 0), Decision::Reconcile);
}
```

## Acceptance

**ZIP-PROVIDERS-REPOSITORIES-GITHUB-T01.** Lost PR creation reply resumes via matching exact marker/head.
