# Resource cost boundary

**ZIP-ECONOMICS-LIB-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/lib.rs`

## Required implementation behavior

Expose estimates, budget admission and observed accounting. No money transfer or settlement API.

## Local decision v1

The local facade accepts an already qualified integral unit price. It has no ledger writer or payment transport. Delegate block rates to estimation and handle overflow before dispatch.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `estimate`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn estimate(units: u64, minor_each: u64) -> Option<u64> {
    units.checked_mul(minor_each)
}
#[test]
fn example() {
    assert_eq!(estimate(4, 2), Some(8));
    assert_eq!(estimate(u64::MAX, 2), None);
}
```

## Acceptance

**ZIP-ECONOMICS-LIB-T01.** Facade imports and local estimates cannot move funds.
