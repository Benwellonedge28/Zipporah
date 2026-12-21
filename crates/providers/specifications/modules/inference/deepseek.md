# DeepSeek adapter boundary

**ZIP-PROVIDERS-INFERENCE-DEEPSEEK-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/inference/deepseek.rs`

## Required implementation behavior

Bind explicit endpoint/model/schema and data/spend scope. Redact sensitive errored request values and retain upstream classification.

## Decision and ownership

Discard upstream request echoes and retain the native error class. Bind spend to one request identity.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    SendOnce,
    Denied,
    Mismatch,
    Budget,
}
pub(crate) fn send(
    endpoint_matches: bool,
    model_matches: bool,
    schema_matches: bool,
    disclosure_live: bool,
    spend_reserved: bool,
) -> Decision {
    if !endpoint_matches || !disclosure_live {
        return Decision::Denied;
    }
    if !model_matches || !schema_matches {
        return Decision::Mismatch;
    }
    if !spend_reserved {
        return Decision::Budget;
    }
    Decision::SendOnce
}
#[test]
fn check_send() {
    assert_eq!(send(false, true, true, true, true), Decision::Denied);
    assert_eq!(send(true, true, true, true, true), Decision::SendOnce);
}
```

## Acceptance

**ZIP-PROVIDERS-INFERENCE-DEEPSEEK-T01.** Denied endpoint sends no prompt.
