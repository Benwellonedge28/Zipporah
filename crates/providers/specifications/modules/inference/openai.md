# OpenAI adapter boundary

**ZIP-PROVIDERS-INFERENCE-OPENAI-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/inference/openai.rs`

## Required implementation behavior

Qualify documented operation, model and schema against pinned adapter version. Require exact endpoint, credential and disclosure authorization; preserve usage/finish evidence.

## Decision and ownership

Check endpoint, credential and disclosure before send. Match usage to request before releasing spend.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Settle,
    Denied,
    Unsupported,
    Partial,
    Reconcile,
}
pub(crate) fn settle(
    approved: bool,
    operation_pinned: bool,
    terminal: bool,
    usage_present: bool,
) -> Decision {
    if !approved {
        return Decision::Denied;
    }
    if !operation_pinned {
        return Decision::Unsupported;
    }
    if !terminal {
        return Decision::Partial;
    }
    if !usage_present {
        return Decision::Reconcile;
    }
    Decision::Settle
}
#[test]
fn check_settle() {
    assert_eq!(settle(true, true, true, true), Decision::Settle);
    assert_eq!(settle(true, true, true, false), Decision::Reconcile);
}
```

## Acceptance

**ZIP-PROVIDERS-INFERENCE-OPENAI-T01.** Missing usage remains unresolved, not zero or complete.
