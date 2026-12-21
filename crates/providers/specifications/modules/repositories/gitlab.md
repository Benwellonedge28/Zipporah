# GitLab provider boundary

**ZIP-PROVIDERS-REPOSITORIES-GITLAB-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/repositories/gitlab.rs`

## Required implementation behavior

Pin immutable project ID and qualified branch/MR capability; translate provider-specific status without fabricating equivalence.

## Decision and ownership

Compare resolved project ID to the reviewed target. Keep merge request status distinct from branch protection.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    Mismatch,
    Unsupported,
}
pub(crate) fn project(same_id: bool, branch_qualified: bool, mr_qualified: bool) -> Decision {
    if !same_id {
        return Decision::Mismatch;
    }
    if !branch_qualified || !mr_qualified {
        return Decision::Unsupported;
    }
    Decision::Prepare
}
#[test]
fn check_project() {
    assert_eq!(project(true, true, true), Decision::Prepare);
    assert_eq!(project(false, true, true), Decision::Mismatch);
}
```

## Acceptance

**ZIP-PROVIDERS-REPOSITORIES-GITLAB-T01.** Renamed or reused project path cannot substitute different project identity.
