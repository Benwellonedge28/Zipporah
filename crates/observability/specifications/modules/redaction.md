# Telemetry field protection

**ZIP-OBSERVABILITY-REDACTION-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/redaction.rs`

## Required implementation behavior

Allowlist stable data fields, omit secret-bearing/raw unknown values before queue/export, preserve safe correlation.

## Local decision v1

All sinks share this allowlist projection. Emit only the canonical event tag and attach separately generated safe correlation. Unknown labels and every supplied payload are discarded.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `sanitize`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn sanitize(field: &str, _payload: &str) -> Option<&'static str> {
    match field {
        "ready" => Some("ready"),
        _ => None,
    }
}
#[test]
fn example() {
    assert_eq!(sanitize("secret", "CANARY"), None);
    assert_eq!(sanitize("ready", "CANARY"), Some("ready"));
}
```

## Acceptance

**ZIP-OBSERVABILITY-REDACTION-T01.** Synthetic canary absent across logs, traces and exported metrics.
