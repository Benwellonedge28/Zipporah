# Durable reservation reconciliation

**ZIP-ECONOMICS-ACCOUNTING-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/accounting.rs`

## Required implementation behavior

Reserve, record actual charge or unknown state, and release only proven unused capacity. Bind idempotency to exact provider effect and receipt.

## Local decision v1

Check receipt identity, digest and rate before comparing amounts. Return incremental debit and releasable balance in minor units for atomic posting. Keep the hold and evidence on any error.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `post`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Conflict,
    Excess,
    Pending,
}
use Reject::*;

pub(crate) fn post(
    held: u64,
    prior: Option<u64>,
    receipt: Option<u64>,
) -> Result<(u64, u64), Reject> {
    match (prior, receipt) {
        (_, None) => Err(Pending),
        (Some(a), Some(b)) if a != b => Err(Conflict),
        (Some(_), _) => Ok((0, 0)),
        (None, Some(n)) if n <= held => Ok((n, held - n)),
        _ => Err(Excess),
    }
}
#[test]
fn example() {
    assert_eq!(post(10, None, None), Err(Pending));
    assert_eq!(post(10, None, Some(7)), Ok((7, 3)));
    assert_eq!(post(10, Some(7), Some(7)), Ok((0, 0)));
    assert_eq!(post(10, Some(7), Some(8)), Err(Conflict));
    assert_eq!(post(10, None, Some(11)), Err(Excess));
}
```

## Acceptance

**ZIP-ECONOMICS-ACCOUNTING-T01.** Duplicate receipt cannot charge twice; missing receipt does not erase reservation.
