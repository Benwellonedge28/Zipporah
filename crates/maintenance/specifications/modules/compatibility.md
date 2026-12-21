# Upgrade qualification

**ZIP-MAINTENANCE-COMPATIBILITY-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/compatibility.rs`

## Required implementation behavior

Check exact producer/consumer versions, schema transition and retained rollback path. Unknown compatibility blocks promotion.

## Local decision v1

Use an authenticated directed schema transition list for the exact producer and consumer. A reverse edge is insufficient. Independently qualify the retained restore path.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `upgrade`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn upgrade(current: u32, next: u32, allowed: &[(u32, u32)], rollback: bool) -> bool {
    rollback && allowed.contains(&(current, next))
}
#[test]
fn example() {
    assert_eq!(upgrade(1, 2, &[(2, 1)], true), false);
    assert_eq!(upgrade(1, 2, &[(1, 2)], false), false);
    assert_eq!(upgrade(1, 2, &[(1, 2)], true), true);
}
```

## Acceptance

**ZIP-MAINTENANCE-COMPATIBILITY-T01.** Incompatible persisted state prevents automated update.
