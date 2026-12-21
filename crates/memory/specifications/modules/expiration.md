# Retention expiry projection

**ZIP-MEMORY-EXPIRATION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/expiration.rs`

## Required implementation behavior

Use approved time/retention state, hide expired records before retrieval, schedule bounded cleanup while preserving required evidence.

## Decision contract

Implement `fn visible(&mut self, record: &Record, now_ms: u64) -> Result<bool, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require trusted time. Hide at or beyond retention deadline and on any tombstone. Queue bounded cleanup separately while honoring legal hold on physical destruction.

## Acceptance

**ZIP-MEMORY-EXPIRATION-T01.** Expired record cannot be returned during delayed deletion.

At expiry 100 admit time 99 and hide at 100 and 101 despite stalled cleanup.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_visible() {
    let visible = |now| now < 100;
    assert!(visible(99) && !visible(100) && !visible(101));
}
```
