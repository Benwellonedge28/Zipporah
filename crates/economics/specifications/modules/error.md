# Cost accounting outcomes

**ZIP-ECONOMICS-ERROR-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/error.rs`

## Required implementation behavior

Distinguish unknown rate, inactive currency, arithmetic, insufficient budget, duplicate receipt and unknown charge. Keep sensitive upstream data redacted.

## Local decision v1

Classify transport interruption after resolving the effect key. Only a qualified provider record can confirm zero cost. Omit upstream response bodies.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `charge`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Conflict,
    Pending,
    Unsent,
}
use Reject::*;

pub(crate) fn charge(dispatched: bool, confirmed: Option<u64>) -> Result<u64, Reject> {
    match (dispatched, confirmed) {
        (true, None) => Err(Pending),
        (true, Some(v)) => Ok(v),
        (false, None) => Err(Unsent),
        _ => Err(Conflict),
    }
}
#[test]
fn example() {
    assert_eq!(charge(true, None), Err(Pending));
    assert_eq!(charge(true, Some(0)), Ok(0));
    assert_eq!(charge(false, None), Err(Unsent));
    assert_eq!(charge(false, Some(1)), Err(Conflict));
}
```

## Acceptance

**ZIP-ECONOMICS-ERROR-T01.** Provider timeout cannot turn uncertain charge into zero.
