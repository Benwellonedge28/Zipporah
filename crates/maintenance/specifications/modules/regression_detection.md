# Qualified regression comparison

**ZIP-MAINTENANCE-REGRESSION-DETECTION-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/regression_detection.rs`

## Required implementation behavior

Compare matched fixtures, revisions, environment and expected thresholds, preserve inconclusive observations.

## Local decision v1

Require matching fixture, environment and measurement method for the two revision samples. Compare the declared absolute tolerance. Unknown comparability or arithmetic overflow is inconclusive.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `regressed`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn regressed(
    same_profile: bool,
    baseline_ms: u64,
    observed_ms: u64,
    tolerance_ms: u64,
) -> Option<bool> {
    if !same_profile {
        return None;
    }
    Some(observed_ms > baseline_ms.checked_add(tolerance_ms)?)
}
#[test]
fn example() {
    assert_eq!(regressed(false, 4, 9, 1), None);
    assert_eq!(regressed(true, 4, 5, 1), Some(false));
    assert_eq!(regressed(true, 4, 6, 1), Some(true));
}
```

## Acceptance

**ZIP-MAINTENANCE-REGRESSION-DETECTION-T01.** Different runtime profile prevents direct regression verdict.
