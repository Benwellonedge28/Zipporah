# Bounded read-model projections

**ZIP-OBSERVABILITY-DASHBOARDS-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/dashboards.rs`

## Required implementation behavior

Query authorized redacted metrics, preserve stale/missing status and require pagination/cardinality checks. Dashboards are read-only by default.

## Local decision v1

Apply this display filter after paged scoped selection. Retain the original timestamp to distinguish stale from absent readings.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `read`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn read(value: Option<u64>, fresh: bool) -> Option<u64> {
    value.filter(|_| fresh)
}
#[test]
fn example() {
    assert_eq!(read(None, true), None);
    assert_eq!(read(Some(0), true), Some(0));
    assert_eq!(read(Some(2), false), None);
}
```

## Acceptance

**ZIP-OBSERVABILITY-DASHBOARDS-T01.** Missing observation appears unknown, not as zero.
