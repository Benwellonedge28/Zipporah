# Qualified local alert rules

**ZIP-OBSERVABILITY-ALERTS-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/alerts.rs`

## Required implementation behavior

Evaluate versioned thresholds and time windows from trusted observations, then dedupe and route through approved notification scope.

## Local decision v1

Deduplicate by descriptor, rule revision and window before routing. Persist the notification key only with accepted delivery.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `notify`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn notify(
    value: u64,
    threshold: u64,
    seen: bool,
    external: bool,
    consent: bool,
) -> bool {
    value >= threshold && !seen && (!external || consent)
}
#[test]
fn example() {
    assert_eq!(notify(8, 8, false, false, false), true);
    assert_eq!(notify(9, 8, false, true, false), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-ALERTS-T01.** Alert cannot transmit externally under local-only profile.
