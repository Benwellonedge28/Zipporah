# Compute usage measurement

**ZIP-ECONOMICS-COMPUTE-USAGE-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/compute_usage.rs`

## Required implementation behavior

Record qualified device and duration/counter with explicit units and distinction between admission estimate and measured use.

## Local decision v1

Match device and meter generation before subtracting monotonic samples. A counter reset invalidates the interval. Retain the admission estimate independently.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `duration`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn duration(qualified: bool, start_ms: u64, end_ms: u64) -> Option<u64> {
    if !qualified {
        return None;
    }
    end_ms.checked_sub(start_ms)
}
#[test]
fn example() {
    assert_eq!(duration(false, 1, 5), None);
    assert_eq!(duration(true, 1, 5), Some(4));
    assert_eq!(duration(true, 5, 1), None);
}
```

## Acceptance

**ZIP-ECONOMICS-COMPUTE-USAGE-T01.** Unsupported hardware meter remains unknown.
