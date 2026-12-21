# Inference adapter negotiation

**ZIP-PROVIDERS-INFERENCE-MOD-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/inference/mod.rs`

## Required implementation behavior

Resolve exact adapter, model/tokenizer capability, data scope and budget before invocation. Preserve failure and partial output status.

## Decision and ownership

Intersect requested features with the adapter build and model pair. Bind dispatch to a disclosure receipt.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    Denied,
    Unsupported,
    Budget,
}
pub(crate) fn dispatch(
    version_known: bool,
    qualified_pair: bool,
    data_allowed: bool,
    budget_ok: bool,
) -> Decision {
    if !data_allowed {
        return Decision::Denied;
    }
    if !version_known || !qualified_pair {
        return Decision::Unsupported;
    }
    if !budget_ok {
        return Decision::Budget;
    }
    Decision::Prepare
}
#[test]
fn check_dispatch() {
    assert_eq!(dispatch(true, true, true, true), Decision::Prepare);
    assert_eq!(dispatch(false, true, true, true), Decision::Unsupported);
}
```

## Acceptance

**ZIP-PROVIDERS-INFERENCE-MOD-T01.** Unsupported provider version cannot dispatch.
