# Observed cost reporting

**ZIP-ECONOMICS-REPORTING-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/reporting.rs`

## Required implementation behavior

Show estimated, reserved, observed and unresolved amounts separately by exact scope and rate revision. No settlement or money transfer.

## Local decision v1

Read the pre-settlement hold and matching observation at one revision. Preserve all three amounts and a reconciliation flag. Do not sum estimates with actuals.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `snapshot`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn snapshot(
    estimate: u64,
    held: u64,
    observed: Option<u64>,
) -> (u64, u64, Option<u64>, bool) {
    (
        estimate,
        held,
        observed,
        observed.is_none() || observed.is_some_and(|v| v > held),
    )
}
#[test]
fn example() {
    assert_eq!(snapshot(5, 7, None), (5, 7, None, true));
    assert_eq!(snapshot(5, 7, Some(0)), (5, 7, Some(0), false));
    assert_eq!(snapshot(5, 7, Some(8)), (5, 7, Some(8), true));
}
```

## Acceptance

**ZIP-ECONOMICS-REPORTING-T01.** Ambiguous provider usage remains visibly unresolved.
