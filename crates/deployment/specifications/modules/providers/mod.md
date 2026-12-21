# Deployment provider selection

**ZIP-DEPLOYMENT-PROVIDERS-MOD-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/providers/mod.rs`

## Required implementation behavior

Negotiate qualified stage/apply/status/rollback capabilities under explicit scope and version. No silent fallback target.

## Local decision v1

In the v1 local capability mask stage, apply, status and rollback occupy bits zero through three respectively. Intersect with authorized capabilities before negotiation. Expose only the requested subset and reject unmet requirements before opening a stage.

Apply the [component boundary and evidence rules](../../../DESIGN.md#local-decision-boundary) before invoking `negotiate`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Unsupported,
}
use Reject::*;

pub(crate) fn negotiate(version: u16, offered: u8, rollback: bool) -> Result<u8, Reject> {
    let need = if rollback { 15 } else { 7 };
    if version != 1 || offered & need != need {
        return Err(Unsupported);
    }
    Ok(need)
}
#[test]
fn example() {
    assert_eq!(negotiate(1, 7, true), Err(Unsupported));
    assert_eq!(negotiate(1, 15, true), Ok(15));
    assert_eq!(negotiate(2, 15, false), Err(Unsupported));
}
```

## Acceptance

**ZIP-DEPLOYMENT-PROVIDERS-MOD-T01.** Missing rollback capability blocks strategy that requires it.
