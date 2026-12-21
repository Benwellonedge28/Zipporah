# llama.cpp qualified adapter

**ZIP-INFERENCE-BACKENDS-LLAMA-CPP-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/backends/llama_cpp.rs`

## Required implementation behavior

Bind exact runtime/model format, context and device capabilities including any reviewed native boundary. Map actual cancellation and usage.

## Decision and ownership

Compare signed build digest and ABI against the reviewed worker descriptor. Delegate native calls to an approved isolated adapter. Require a terminal usage report and worker exit evidence before releasing capacity.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    BindWorker,
    Unavailable,
    ContextLimit,
    UnsupportedCancellation,
}
pub(crate) fn native_boundary(
    reviewed_build: bool,
    abi_matches: bool,
    context_tokens: u64,
    ceiling_tokens: u64,
    cancel_supported: bool,
) -> Decision {
    if !reviewed_build || !abi_matches {
        return Decision::Unavailable;
    }
    if context_tokens > ceiling_tokens {
        return Decision::ContextLimit;
    }
    if !cancel_supported {
        return Decision::UnsupportedCancellation;
    }
    Decision::BindWorker
}
#[test]
fn check_native_boundary() {
    assert_eq!(
        native_boundary(true, true, 64, 64, true),
        Decision::BindWorker
    );
    assert_eq!(
        native_boundary(false, true, 64, 64, true),
        Decision::Unavailable
    );
}
```

## Acceptance

**ZIP-INFERENCE-BACKENDS-LLAMA-CPP-T01.** Unknown native backend build blocks compatibility and admission.
