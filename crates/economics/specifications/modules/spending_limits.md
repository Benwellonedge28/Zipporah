# Last-moment spending guard

**ZIP-ECONOMICS-SPENDING-LIMITS-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/spending_limits.rs`

## Required implementation behavior

Apply exact grant and configured ceiling, finite estimate and current reservation before dispatch. Deny zero and unknown limits for paid effects.

## Local decision v1

Recompute remaining dispatch allowance in minor units from current policy and grant after excluding other reservations. Check against the existing hold. A lowered limit blocks dispatch and requires reauthorization.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `limit`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Denied,
}
use Reject::*;

pub(crate) fn limit(ceiling: Option<u64>, grant: u64, held: u64, need: u64) -> Result<(), Reject> {
    match ceiling {
        Some(c) if c > 0 && grant > 0 && need <= c.min(grant).min(held) => Ok(()),
        _ => Err(Denied),
    }
}
#[test]
fn example() {
    assert_eq!(limit(Some(4), 9, 8, 5), Err(Denied));
    assert_eq!(limit(Some(0), 9, 8, 0), Err(Denied));
    assert_eq!(limit(None, 9, 8, 1), Err(Denied));
    assert_eq!(limit(Some(5), 9, 8, 5), Ok(()));
}
```

## Acceptance

**ZIP-ECONOMICS-SPENDING-LIMITS-T01.** Budget lowered after plan blocks next spend.
