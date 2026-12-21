# Ollama service adapter

**ZIP-INFERENCE-BACKENDS-OLLAMA-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/backends/ollama.rs`

## Required implementation behavior

Bind approved local service endpoint and exact model identity. Validate bounded request/stream, no implicit model pulls or remote routing.

## Decision and ownership

Resolve a local alias once through the injected transport and compare the immutable digest before invocation. Missing assets terminate locally. Reject pull requests and redirects and enforce the same bounds on streamed replies.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    UseExisting,
    Denied,
    Unavailable,
    Mismatch,
    ContextLimit,
}
pub(crate) fn local_binding(
    endpoint_approved: bool,
    reachable: bool,
    exact_digest: bool,
    within_limit: bool,
) -> Decision {
    if !endpoint_approved {
        return Decision::Denied;
    }
    if !reachable {
        return Decision::Unavailable;
    }
    if !exact_digest {
        return Decision::Mismatch;
    }
    if !within_limit {
        return Decision::ContextLimit;
    }
    Decision::UseExisting
}
#[test]
fn check_local_binding() {
    assert_eq!(local_binding(true, true, true, true), Decision::UseExisting);
    assert_eq!(local_binding(true, true, false, true), Decision::Mismatch);
    assert_eq!(
        local_binding(true, false, true, true),
        Decision::Unavailable
    );
}
```

## Acceptance

**ZIP-INFERENCE-BACKENDS-OLLAMA-T01.** An unavailable service or alias mismatch cannot initiate a download.
