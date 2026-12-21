# Telemetry failure outcomes

**ZIP-OBSERVABILITY-ERROR-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/error.rs`

## Required implementation behavior

Distinguish unavailable collector, queue full, invalid label, quota, redaction failure and export denial. Audit remains independent.

## Local decision v1

Consult the independent durable audit owner. Collector loss neither creates nor erases its confirmation. Record loss by fixed error category.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `audit_confirmed`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn audit_confirmed(event: u64, audit_receipt: Option<u64>) -> bool {
    audit_receipt == Some(event)
}
#[test]
fn example() {
    assert_eq!(audit_confirmed(4, Some(4)), true);
    assert_eq!(audit_confirmed(4, None), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-ERROR-T01.** Dropped telemetry does not report committed audit.
