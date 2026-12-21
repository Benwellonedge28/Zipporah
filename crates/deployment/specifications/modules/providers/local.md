# Local release adapter

**ZIP-DEPLOYMENT-PROVIDERS-LOCAL-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/providers/local.rs`

## Required implementation behavior

Stage in owned root, verify digest and atomically switch only under approved local revision. Preserve prior compatible artifact per policy.

## Local decision v1

Keep the active selector at its current generation while staging in a separate owned directory. Use the returned generation only in a checked atomic selector replacement after sync. On any error retain the prior selector and reconcile temporary files separately.

Apply the [component boundary and evidence rules](../../../DESIGN.md#local-decision-boundary) before invoking `switch`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Stale,
    Unready,
}
use Reject::*;

pub(crate) fn switch(
    current: u64,
    expected: u64,
    staged: Option<u64>,
    verified: bool,
) -> Result<u64, Reject> {
    if current != expected {
        return Err(Stale);
    }
    match staged {
        Some(id) if verified && id != current => Ok(id),
        _ => Err(Unready),
    }
}
#[test]
fn example() {
    assert_eq!(switch(2, 2, Some(3), false), Err(Unready));
    assert_eq!(switch(2, 2, None, true), Err(Unready));
    assert_eq!(switch(2, 2, Some(3), true), Ok(3));
}
```

## Acceptance

**ZIP-DEPLOYMENT-PROVIDERS-LOCAL-T01.** Failed staging never replaces active artifact.
