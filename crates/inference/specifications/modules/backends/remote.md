# Remote inference adapter

**ZIP-INFERENCE-BACKENDS-REMOTE-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/backends/remote.rs`

## Required implementation behavior

Revalidate endpoint/audience and prompt disclosure, charge spend before send and reconcile missing final response. No automatic retries with uncertain charge.

## Decision and ownership

Use a composition-supplied transport bound to audience, context digest and policy epoch. Recheck immediately before first byte. Retain charge and operation ID after an uncertain send until the provider confirms usage.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    SendOnce,
    Reconcile,
    Denied,
    Budget,
}
pub(crate) fn send_prompt(
    unresolved: bool,
    endpoint_matches: bool,
    disclosure_live: bool,
    cost_reserved: bool,
) -> Decision {
    if unresolved {
        return Decision::Reconcile;
    }
    if !endpoint_matches || !disclosure_live {
        return Decision::Denied;
    }
    if !cost_reserved {
        return Decision::Budget;
    }
    Decision::SendOnce
}
#[test]
fn check_send_prompt() {
    assert_eq!(send_prompt(false, true, true, true), Decision::SendOnce);
    assert_eq!(send_prompt(false, true, false, true), Decision::Denied);
    assert_eq!(send_prompt(true, true, true, true), Decision::Reconcile);
}
```

## Acceptance

**ZIP-INFERENCE-BACKENDS-REMOTE-T01.** Allowed model alone cannot authorize data transmission.
