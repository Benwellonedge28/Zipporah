# Evidence-bound episode records

**ZIP-MEMORY-LAYERS-EPISODIC-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/episodic.rs`

## Required implementation behavior

Record verified events or explicitly labeled recollections for scoped executions, retain source/ordering references.

## Decision contract

Implement `fn event(&mut self, execution: Key, sequence: u64, witness: Option<Key>) -> Result<Observation, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Use execution and sequence as a unique event key. Require a verified event receipt for observed status. Preserve recollections separately and reject conflicting sequence reuse.

## Acceptance

**ZIP-MEMORY-LAYERS-EPISODIC-T01.** An unverified claim does not become a confirmed past event.

Submit event 4 without receipt. Expect recollection. Replaying it never changes status to observed.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_event() {
    let observed = |receipt: Option<u64>| receipt.is_some();
    assert!(!observed(None));
}
```
