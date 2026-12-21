# Bounded cost estimate

**ZIP-ECONOMICS-ESTIMATION-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/estimation.rs`

## Required implementation behavior

Compute conservative finite maximum from checked quantities and approved rates. Label estimate and preserve assumptions and expiration.

## Local decision v1

Use a rate expressed in minor units per positive block of units. Round up the maximum bill once per independently billed line and checked-add the line totals. Requote on expiry.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `ceil_minor`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Overflow,
    Unknown,
}
use Reject::*;

pub(crate) fn ceil_minor(units: u64, rate: Option<u64>, per: u64) -> Result<u64, Reject> {
    let Some(r) = rate else { return Err(Unknown) };
    if per == 0 {
        return Err(Unknown);
    }
    u64::try_from((u128::from(units) * u128::from(r)).div_ceil(per.into()))
        .map_err(|_| Reject::Overflow)
}
#[test]
fn example() {
    assert_eq!(ceil_minor(3, Some(5), 2), Ok(8));
    assert_eq!(ceil_minor(1, None, 2), Err(Unknown));
    assert_eq!(ceil_minor(u64::MAX, Some(2), 1), Err(Overflow));
}
```

## Acceptance

**ZIP-ECONOMICS-ESTIMATION-T01.** Overflow or unknown rate denies paid admission.
