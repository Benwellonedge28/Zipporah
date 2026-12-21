# Bounded working memory

**ZIP-MEMORY-LAYERS-WORKING-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/working.rs`

## Required implementation behavior

Keep live task state under resource lease and assignment epoch only. Discard on completed/revoked task cleanup.

## Decision contract

Implement `fn admit_attempt(&mut self, assignment: Key, attempt: u64, lease: Key) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Bind scratch state to the current nonzero attempt and live resource lease. Fence access before cleanup on completion or cancellation.

## Acceptance

**ZIP-MEMORY-LAYERS-WORKING-T01.** Stale execution cannot read replacement attempt memory.

Replace attempt 2 by 3 with the same assignment. Expect ScopeDenied for 2 and an empty view for 3.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_admit_attempt() {
    let current = |attempt| attempt == 3;
    assert!(!current(2));
}
```
