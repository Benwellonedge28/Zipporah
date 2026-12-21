# Opt-in exporter adapters

**ZIP-OBSERVABILITY-EXPORTERS-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/exporters.rs`

## Required implementation behavior

Validate destination, classification, consent and queue budget before emitting. Disable/reroute only under current policy and no implicit fallback.

## Local decision v1

Resolve destination and classification from policy without network access. Call the transport only on a positive verdict. The disabled fixture therefore permits zero packets.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `external`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn external(enabled: bool, consent: bool, approved: bool, slots: u32) -> bool {
    enabled && consent && approved && slots > 0
}
#[test]
fn example() {
    assert_eq!(external(true, true, true, 1), true);
    assert_eq!(external(false, true, true, 1), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-EXPORTERS-T01.** Disabled external exporter sends zero packets.
