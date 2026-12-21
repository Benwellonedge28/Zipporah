# Read-only health projection

**ZIP-OBSERVABILITY-HEALTH-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/health.rs`

## Required implementation behavior

Report readiness, liveness and unavailable critical dependencies from actual observations, including age/version and redacted reasons.

## Local decision v1

Collect one current result per critical dependency in stable order. Keep liveness distinct and report missing observations separately.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `ready`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn ready(fresh: bool, required: &[Option<bool>]) -> bool {
    fresh && !required.is_empty() && required.iter().all(|v| *v == Some(true))
}
#[test]
fn example() {
    assert_eq!(ready(true, &[Some(true)]), true);
    assert_eq!(ready(true, &[None]), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-HEALTH-T01.** Unverified backend availability does not become ready.
