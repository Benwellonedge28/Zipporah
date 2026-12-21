# Reviewed dependency update candidate

**ZIP-MAINTENANCE-DEPENDENCY-UPDATES-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/dependency_updates.rs`

## Required implementation behavior

Pin current graph and proposed revision, verify provenance, policy and compatibility, and stage diff without merging.

## Local decision v1

Resolve the proposed dependency closure in deterministic package order. Include a verdict for each changed direct or transitive node, binding license, signature and compatibility. Return only eligibility to stage a reviewed diff.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `stage`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Stale,
    Untrusted,
}
use Reject::*;

pub(crate) fn stage(expected: u64, graph: u64, qualified: &[bool]) -> Result<(), Reject> {
    if expected != graph {
        return Err(Stale);
    }
    if qualified.is_empty() || qualified.contains(&false) {
        return Err(Untrusted);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(stage(2, 2, &[true, false]), Err(Untrusted));
    assert_eq!(stage(2, 3, &[true]), Err(Stale));
    assert_eq!(stage(2, 2, &[true]), Ok(()));
}
```

## Acceptance

**ZIP-MAINTENANCE-DEPENDENCY-UPDATES-T01.** Unqualified transitive change blocks proposed update.
