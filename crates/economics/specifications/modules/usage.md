# Observed usage record

**ZIP-ECONOMICS-USAGE-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/usage.rs`

## Required implementation behavior

Bind provider/effect, units, source, revision and observed/estimated/unknown status. Confirm actual usage from qualified receipt.

## Local decision v1

Authenticate provider source and unit revision before accepting an effect count. A missing or foreign observation remains unknown. Preserve any estimate in its own field.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `measure`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn measure(
    expected: u64,
    effect: u64,
    qualified: bool,
    units: Option<u64>,
) -> Option<u64> {
    if qualified && expected == effect {
        units
    } else {
        None
    }
}
#[test]
fn example() {
    assert_eq!(measure(3, 3, true, None), None);
    assert_eq!(measure(3, 4, true, Some(0)), None);
    assert_eq!(measure(3, 3, true, Some(0)), Some(0));
}
```

## Acceptance

**ZIP-ECONOMICS-USAGE-T01.** Missing provider count does not become observed zero.
