# Scoped storage accounting

**ZIP-ECONOMICS-STORAGE-USAGE-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/storage_usage.rs`

## Required implementation behavior

Count measured bytes by approved workspace and representation, distinguish reserved and physically retained bytes. Verify release.

## Local decision v1

Resolve physical bytes by unique workspace object representation. Keep logical deletion and physical release separate. Only reclaim capacity after a current unpinned absence receipt.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `releasable`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn releasable(bytes: u64, pinned: bool, retained: bool, verified_absent: bool) -> u64 {
    if pinned || retained || !verified_absent {
        0
    } else {
        bytes
    }
}
#[test]
fn example() {
    assert_eq!(releasable(9, true, false, true), 0);
    assert_eq!(releasable(9, false, true, true), 0);
    assert_eq!(releasable(9, false, false, false), 0);
    assert_eq!(releasable(9, false, false, true), 9);
}
```

## Acceptance

**ZIP-ECONOMICS-STORAGE-USAGE-T01.** Pinned/retained artifact does not return spendable capacity early.
