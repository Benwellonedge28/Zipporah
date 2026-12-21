# Inference backend boundary

**ZIP-INFERENCE-LIB-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/lib.rs`

## Required implementation behavior

Expose engine, sessions, request/result and telemetry ports; adapter initialization is injected and authority-scoped.

## Decision and ownership

Expose immutable capability projections separately from the engine constructor. Register no adapter, thread or telemetry exporter while linking. Binding ports leaves execution subject to engine admission.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    MetadataOnly,
    Invalid,
    Unavailable,
    BindPorts,
}
pub(crate) fn link_metadata(
    schema_ok: bool,
    needs_execution: bool,
    adapter_injected: bool,
) -> Decision {
    if !schema_ok {
        return Decision::Invalid;
    }
    if needs_execution && !adapter_injected {
        return Decision::Unavailable;
    }
    if needs_execution {
        return Decision::BindPorts;
    }
    Decision::MetadataOnly
}
#[test]
fn check_link_metadata() {
    assert_eq!(link_metadata(true, false, false), Decision::MetadataOnly);
    assert_eq!(link_metadata(true, true, false), Decision::Unavailable);
}
```

## Acceptance

**ZIP-INFERENCE-LIB-T01.** Construct metadata reader without loading model or contacting service.
