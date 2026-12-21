# Scoped telemetry cleanup

**ZIP-OBSERVABILITY-RETENTION-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/retention.rs`

## Required implementation behavior

Apply configured time/size rules and preserve required durable audit separately. Use bounded reaping with approved storage scope.

## Local decision v1

Scan oldest debug records first under a finite page budget. Recheck retention and pins under the deletion fence. Audit storage has its own lifecycle.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `reap`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn reap(audit: bool, expired: bool, over_bytes: bool, pinned: bool) -> bool {
    !audit && !pinned && (expired || over_bytes)
}
#[test]
fn example() {
    assert_eq!(reap(false, true, false, false), true);
    assert_eq!(reap(true, true, true, false), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-RETENTION-T01.** Deleting debug logs cannot delete audit evidence.
