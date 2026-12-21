# Finite metrics series

**ZIP-OBSERVABILITY-METRICS-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/metrics.rs`

## Required implementation behavior

Use approved dimensions, configured cardinality and bounded queues. Separate actual measurement from estimate and drop excess with counters.

## Local decision v1

Normalize approved labels before key lookup. Reserve a series only on a new key under the same lock and count rejected samples.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `admit`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn admit(known: bool, series: u64, cap: u64, queue_free: bool) -> bool {
    queue_free && cap > 0 && (known || series < cap)
}
#[test]
fn example() {
    assert_eq!(admit(true, 3, 3, true), true);
    assert_eq!(admit(false, 3, 3, true), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-METRICS-T01.** High cardinality tags do not exceed configured series budget.
