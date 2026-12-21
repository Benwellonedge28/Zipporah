# Qualified maintenance observations

**ZIP-MAINTENANCE-MONITORING-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/monitoring.rs`

## Required implementation behavior

Collect scoped resource, revision and lifecycle signals without mutation; distinguish stale and missing signals. Apply approved cadence and finite limits.

## Local decision v1

Compare monotonic readings only in a common clock epoch. Discard stale, missing and future samples. A fresh disk reading permits planning only and requires a new check at execution.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `fresh`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn fresh(sample_ms: Option<u64>, now_ms: u64, max_age_ms: u64) -> bool {
    sample_ms
        .and_then(|s| now_ms.checked_sub(s))
        .is_some_and(|age| age <= max_age_ms)
}
#[test]
fn example() {
    assert_eq!(fresh(Some(3), 7, 3), false);
    assert_eq!(fresh(None, 7, 3), false);
    assert_eq!(fresh(Some(4), 7, 3), true);
}
```

## Acceptance

**ZIP-MAINTENANCE-MONITORING-T01.** Stale disk report cannot authorize deletion.
