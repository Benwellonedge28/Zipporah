# Bounded scoped diagnostics

**ZIP-OBSERVABILITY-DIAGNOSTICS-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/diagnostics.rs`

## Required implementation behavior

Expose redacted actual status and qualified probes with finite output and deadlines. No automatic remote export.

## Local decision v1

Check the classification of each approved probe field before encoding. Omit private fields and mark a truncated bundle incomplete.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `include`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn include(private: bool, approved: bool, bytes: u64, cap: u64) -> bool {
    !private && approved && bytes <= cap
}
#[test]
fn example() {
    assert_eq!(include(false, true, 8, 8), true);
    assert_eq!(include(true, true, 8, 8), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-DIAGNOSTICS-T01.** Private payload omitted from default diagnostic bundle.
