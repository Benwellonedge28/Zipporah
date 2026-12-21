# Anthropic adapter boundary

**ZIP-PROVIDERS-INFERENCE-ANTHROPIC-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/inference/anthropic.rs`

## Required implementation behavior

Pin qualified message/stream shape and model identity. Validate admitted response, output limit and terminal status before success.

## Decision and ownership

Require ordered message blocks and an explicit terminal event. Retain incomplete text as provisional.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Finish,
    Invalid,
    Budget,
    Partial,
    Disconnected,
}
pub(crate) fn message_end(
    schema_matches: bool,
    within_limit: bool,
    terminal: bool,
    has_prefix: bool,
) -> Decision {
    if !schema_matches {
        return Decision::Invalid;
    }
    if !within_limit {
        return Decision::Budget;
    }
    if !terminal && has_prefix {
        return Decision::Partial;
    }
    if !terminal {
        return Decision::Disconnected;
    }
    Decision::Finish
}
#[test]
fn check_message_end() {
    assert_eq!(message_end(true, true, true, true), Decision::Finish);
    assert_eq!(message_end(true, true, false, true), Decision::Partial);
}
```

## Acceptance

**ZIP-PROVIDERS-INFERENCE-ANTHROPIC-T01.** Interrupted stream keeps retained prefix incomplete.
