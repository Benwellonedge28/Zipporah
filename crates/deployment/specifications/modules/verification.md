# Release artifact qualification

**ZIP-DEPLOYMENT-VERIFICATION-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/verification.rs`

## Required implementation behavior

Match signatures, digest, build provenance, policy and required evidence to exact candidate. Missing or blocked checks deny promotion.

## Local decision v1

Recompute the manifest digest over the exact candidate and bind its signature to the authorized release domain. Join every required evidence ID in policy order. Missing, unqualified or stale evidence yields a false entry.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `qualify`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Incomplete,
    Integrity,
}
use Reject::*;

pub(crate) fn qualify(
    reviewed: [u8; 32],
    actual: [u8; 32],
    signature: bool,
    checks: &[bool],
) -> Result<(), Reject> {
    if reviewed != actual || !signature {
        return Err(Integrity);
    }
    if checks.is_empty() || checks.contains(&false) {
        return Err(Incomplete);
    }
    Ok(())
}
#[test]
fn example() {
    assert_eq!(qualify([1; 32], [2; 32], true, &[true]), Err(Integrity));
    assert_eq!(qualify([1; 32], [1; 32], true, &[false]), Err(Incomplete));
    assert_eq!(qualify([1; 32], [1; 32], true, &[true]), Ok(()));
}
```

## Acceptance

**ZIP-DEPLOYMENT-VERIFICATION-T01.** Artifact altered after review fails.
