# Scoped trace propagation

**ZIP-OBSERVABILITY-TRACING-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/tracing.rs`

## Required implementation behavior

Bind correlation/parent IDs to admitted task, validate incoming context, and use bounded span metadata without sensitive content.

## Local decision v1

Accept a parent only from verified local task context. On mismatch discard external lineage and assign a new local correlation.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `attach`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn attach(tenant: u64, parent_tenant: u64, task: u64, parent_task: u64) -> bool {
    tenant == parent_tenant && task == parent_task
}
#[test]
fn example() {
    assert_eq!(attach(1, 1, 2, 2), true);
    assert_eq!(attach(1, 3, 2, 2), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-TRACING-T01.** Cross-tenant identifiers cannot overtake local trace authority.
