# Bounded structured local logs

**ZIP-OBSERVABILITY-LOGGING-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/logging.rs`

## Required implementation behavior

Use typed stable fields, configurable size/time retention and redact before queue/persist. Record dropped counts safely.

## Local decision v1

Serialize only a registered event code in this minimal sink. Never copy provider text. Reject oversized records before queue insertion.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `record`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn record(code: u16, _raw: &str, cap: usize) -> Option<[u8; 2]> {
    (cap >= 2).then(|| code.to_be_bytes())
}
#[test]
fn example() {
    assert_eq!(record(3, "PRIVATE", 2), Some([0, 3]));
    assert_eq!(record(3, "PRIVATE", 1), None);
}
```

## Acceptance

**ZIP-OBSERVABILITY-LOGGING-T01.** Canary secret and unbounded payload absent from output.
