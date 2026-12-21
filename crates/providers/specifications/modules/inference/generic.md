# Explicit generic inference adapter

**ZIP-PROVIDERS-INFERENCE-GENERIC-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/inference/generic.rs`

## Required implementation behavior

Require approved versioned schema, destination and capabilities with fixture qualification. Never infer authorization from compatible request syntax.

## Decision and ownership

Match endpoint, protocol major and fixture digest to the conformance record before activation.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Bind,
    Unavailable,
    Invalid,
    Unsupported,
}
pub(crate) fn bind(
    schema_matches: bool,
    endpoint_qualified: bool,
    capability_ok: bool,
) -> Decision {
    if !endpoint_qualified {
        return Decision::Unavailable;
    }
    if !schema_matches {
        return Decision::Invalid;
    }
    if !capability_ok {
        return Decision::Unsupported;
    }
    Decision::Bind
}
#[test]
fn check_bind() {
    assert_eq!(bind(true, true, true), Decision::Bind);
    assert_eq!(bind(true, false, true), Decision::Unavailable);
}
```

## Acceptance

**ZIP-PROVIDERS-INFERENCE-GENERIC-T01.** Matching JSON shape without qualified endpoint remains unavailable.
