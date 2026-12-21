# Verified deployment target

**ZIP-DEPLOYMENT-ENVIRONMENT-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/environment.rs`

## Required implementation behavior

Bind stable target/tenant identity, allowed scope, platform, health capabilities and current revision. Separate staging and production environments.

## Local decision v1

Resolve tenant ID, environment ID and production flag as one tuple. Verify platform and health capabilities first. Display aliases do not participate in equality. A revision conflict requires a fresh target snapshot.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `target`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Denied,
    Stale,
}
use Reject::*;

pub(crate) fn target(
    approved: (u64, u64, bool),
    actual: (u64, u64, bool),
    expected: u64,
    current: u64,
) -> Result<(), Reject> {
    if approved != actual {
        return Err(Denied);
    }
    if expected != current {
        return Err(Stale);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(target((2, 3, false), (2, 4, false), 1, 1), Err(Denied));
    assert_eq!(target((2, 3, false), (2, 3, false), 1, 2), Err(Stale));
    assert_eq!(target((2, 3, true), (2, 3, true), 2, 2), Ok(()));
}
```

## Acceptance

**ZIP-DEPLOYMENT-ENVIRONMENT-T01.** Matching display name cannot substitute another target.
