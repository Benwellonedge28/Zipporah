# Qualified container rollout

**ZIP-DEPLOYMENT-PROVIDERS-CONTAINER-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/providers/container.rs`

## Required implementation behavior

Verify image digest, qualified runtime, namespace and bounded policy before stage. Inspect actual provider receipt and reconcile retargeting.

## Local decision v1

The runtime check includes namespace isolation, limits and tenant policy. Resolve the image by digest at admission and compare again with the provider receipt. Treat a different running digest as unresolved and freeze rollout.

Apply the [component boundary and evidence rules](../../../DESIGN.md#local-decision-boundary) before invoking `image`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Unqualified,
}
use Reject::*;

pub(crate) fn image(
    pinned: Option<[u8; 32]>,
    resolved: [u8; 32],
    runtime_ok: bool,
) -> Result<[u8; 32], Reject> {
    if !runtime_ok || pinned != Some(resolved) {
        Err(Unqualified)
    } else {
        Ok(resolved)
    }
}
#[test]
fn example() {
    assert_eq!(image(None, [4; 32], true), Err(Unqualified));
    assert_eq!(image(Some([4; 32]), [5; 32], true), Err(Unqualified));
    assert_eq!(image(Some([4; 32]), [4; 32], true), Ok([4; 32]));
}
```

## Acceptance

**ZIP-DEPLOYMENT-PROVIDERS-CONTAINER-T01.** Mutable image tag alone cannot authorize deployment.
