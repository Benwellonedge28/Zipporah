# Backend selection boundary

**ZIP-INFERENCE-BACKENDS-MOD-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/backends/mod.rs`

## Required implementation behavior

Choose qualified versioned backend under policy and scope. Local, external local service, remote and distributed targets remain distinct.

## Decision and ownership

Walk approved candidates in configured order, breaking ties by stable backend ID. Local means embedded. External services, workers and remote adapters each require their own route grant. Empty selection ends the request.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Select,
    Unavailable,
    Denied,
}
pub(crate) fn select_backend(
    configured: bool,
    qualified: bool,
    local: bool,
    route_granted: bool,
) -> Decision {
    if !configured || !qualified {
        return Decision::Unavailable;
    }
    if !local && !route_granted {
        return Decision::Denied;
    }
    Decision::Select
}
#[test]
fn check_select_backend() {
    assert_eq!(select_backend(true, true, true, false), Decision::Select);
    assert_eq!(
        select_backend(false, true, true, true),
        Decision::Unavailable
    );
    assert_eq!(select_backend(true, true, false, false), Decision::Denied);
}
```

## Acceptance

**ZIP-INFERENCE-BACKENDS-MOD-T01.** Unsupported backend cannot fall back to unapproved provider.
