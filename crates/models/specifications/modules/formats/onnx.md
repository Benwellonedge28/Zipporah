# Qualified ONNX graph import

**ZIP-MODELS-FORMATS-ONNX-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/formats/onnx.rs`

## Required implementation behavior

Parse bounded graph metadata under approved schema, validate shape and supported operations without executing graph. External assets require explicit scoped resolution.

## Decision and ownership

Walk metadata within graph-node and nesting limits. Resolve external references against approved root handles with no link escapes. Require a bounded concrete shape and verified asset digest for each tensor before admission. Execute no operators.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Inspect,
    UnsupportedFormat,
    UnknownCapacity,
    Denied,
}
pub(crate) fn graph(
    schema_ok: bool,
    ops_ok: bool,
    shape_known: bool,
    external: bool,
    within_root: bool,
) -> Decision {
    if !schema_ok || !ops_ok {
        return Decision::UnsupportedFormat;
    }
    if !shape_known {
        return Decision::UnknownCapacity;
    }
    if external && !within_root {
        return Decision::Denied;
    }
    Decision::Inspect
}
#[test]
fn check_graph() {
    assert_eq!(graph(true, true, true, false, false), Decision::Inspect);
    assert_eq!(graph(true, true, true, true, false), Decision::Denied);
}
```

## Acceptance

**ZIP-MODELS-FORMATS-ONNX-T01.** External reference outside admitted root cannot be loaded.
