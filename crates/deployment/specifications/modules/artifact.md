# Immutable deployable artifact

**ZIP-DEPLOYMENT-ARTIFACT-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/artifact.rs`

## Required implementation behavior

Pin package digest, build provenance, supported platform and signed manifest. Verify contents before passing to staging.

## Local decision v1

Resolve the platform and provenance from the authenticated manifest. Compare its artifact digest against the digest streamed from the exact staged object. Names and version strings cannot replace this check.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `pin`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Untrusted,
}
use Reject::*;

pub(crate) fn pin(
    expected: [u8; 32],
    observed: [u8; 32],
    qualified: bool,
) -> Result<[u8; 32], Reject> {
    if !qualified || expected != observed {
        Err(Untrusted)
    } else {
        Ok(observed)
    }
}
#[test]
fn example() {
    assert_eq!(pin([1; 32], [2; 32], true), Err(Untrusted));
    assert_eq!(pin([1; 32], [1; 32], true), Ok([1; 32]));
}
```

## Acceptance

**ZIP-DEPLOYMENT-ARTIFACT-T01.** Substituted artifact fails even if name/version unchanged.
