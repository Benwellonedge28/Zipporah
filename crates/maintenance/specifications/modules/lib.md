# Scoped maintenance facade

**ZIP-MAINTENANCE-LIB-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/lib.rs`

## Required implementation behavior

Expose monitoring, proposal, backup and recovery ports. Linking starts no cleanup or updates.

## Local decision v1

The facade returns the pinned manifest revision without obtaining a mutable store or cleanup handle. The caller must separately acquire an approved job lease to use a mutation port.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `inspect`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn inspect(manifest_revision: u64) -> u64 {
    manifest_revision
}
#[test]
fn example() {
    assert_eq!(inspect(7), 7);
}
```

## Acceptance

**ZIP-MAINTENANCE-LIB-T01.** Import does not alter repository or storage.
