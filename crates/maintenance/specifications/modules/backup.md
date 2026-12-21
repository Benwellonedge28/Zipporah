# Verified maintenance backup

**ZIP-MAINTENANCE-BACKUP-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/backup.rs`

## Required implementation behavior

Pin consistent snapshot and retention rules, stage bounded backup and verify restore manifest before dependent maintenance.

## Local decision v1

Read required digests from a consistent signed snapshot. Include only rehashed bytes from the isolated restore destination. Charge pairwise membership scans and require an actual successful restore probe before releasing dependencies.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `restorable`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn restorable(required: &[[u8; 32]], verified: &[[u8; 32]], restore_ok: bool) -> bool {
    restore_ok && !required.is_empty() && required.iter().all(|d| verified.contains(d))
}
#[test]
fn example() {
    assert_eq!(restorable(&[[1; 32], [2; 32]], &[[1; 32]], true), false);
    assert_eq!(restorable(&[[1; 32]], &[[1; 32]], false), false);
    assert_eq!(restorable(&[[1; 32]], &[[1; 32]], true), true);
}
```

## Acceptance

**ZIP-MAINTENANCE-BACKUP-T01.** Backup missing required object denies cleanup dependent on it.
