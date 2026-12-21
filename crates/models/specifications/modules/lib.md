# Model registry boundary

**ZIP-MODELS-LIB-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/lib.rs`

## Required implementation behavior

Expose model identity, manifests, admission and qualified adapter interfaces. Import does not load weights or use network.

## Decision and ownership

Link read-only identity and manifest projections separately from execution adapters. Obtain storage and resource ports from the composition root. A metadata consumer never starts a worker, maps a tensor or opens a connection.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    MetadataOnly,
    UnsupportedSchema,
    Unavailable,
    BindAdapter,
}
pub(crate) fn binding(
    schema_supported: bool,
    execution_requested: bool,
    adapter_available: bool,
) -> Decision {
    if !schema_supported {
        return Decision::UnsupportedSchema;
    }
    if execution_requested && !adapter_available {
        return Decision::Unavailable;
    }
    if execution_requested {
        return Decision::BindAdapter;
    }
    Decision::MetadataOnly
}
#[test]
fn check_binding() {
    assert_eq!(binding(true, false, false), Decision::MetadataOnly);
    assert_eq!(binding(true, true, false), Decision::Unavailable);
}
```

## Acceptance

**ZIP-MODELS-LIB-T01.** Registry-only consumer starts no inference process.
