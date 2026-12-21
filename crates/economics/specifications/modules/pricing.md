# Versioned approved price rules

**ZIP-ECONOMICS-PRICING-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/pricing.rs`

## Required implementation behavior

Use approved rate, currency, unit, source/effective time and deterministic rounding. Unknown or stale price requires policy.

## Local decision v1

Read the trusted schedule by exact currency, unit and provider. Enforce inclusive start and exclusive expiry in authority-clock seconds. An amended price creates a new revision and requires renewed admission.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `rate`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Requote,
}
use Reject::*;

pub(crate) fn rate(
    pinned: u64,
    current: u64,
    now_s: u64,
    start_s: u64,
    expiry_s: u64,
) -> Result<u64, Reject> {
    if pinned != current || now_s < start_s || now_s >= expiry_s {
        Err(Requote)
    } else {
        Ok(current)
    }
}
#[test]
fn example() {
    assert_eq!(rate(2, 3, 5, 4, 9), Err(Requote));
    assert_eq!(rate(2, 2, 9, 4, 9), Err(Requote));
    assert_eq!(rate(2, 2, 4, 4, 9), Ok(2));
}
```

## Acceptance

**ZIP-ECONOMICS-PRICING-T01.** Changing rate qualifies as new estimate, not a silent charge adjustment.
