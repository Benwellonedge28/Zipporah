# Local inference adapter

**ZIP-PROVIDERS-INFERENCE-LOCAL-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/inference/local.rs`

## Required implementation behavior

Use qualified in-process or explicitly approved local transport, enforce verified weights, context and capacity; no internet dependence.

## Decision and ownership

Allow only embedded or approved local IPC targets. Require zero external resolver and socket calls.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    InvokeLocal,
    Denied,
    Mismatch,
    Budget,
}
pub(crate) fn execute(
    local_transport: bool,
    verified_pair: bool,
    context_ok: bool,
    lease_live: bool,
) -> Decision {
    if !local_transport {
        return Decision::Denied;
    }
    if !verified_pair {
        return Decision::Mismatch;
    }
    if !context_ok || !lease_live {
        return Decision::Budget;
    }
    Decision::InvokeLocal
}
#[test]
fn check_execute() {
    assert_eq!(execute(true, true, true, true), Decision::InvokeLocal);
    assert_eq!(execute(false, true, true, true), Decision::Denied);
}
```

## Acceptance

**ZIP-PROVIDERS-INFERENCE-LOCAL-T01.** Offline run emits no network requests.
