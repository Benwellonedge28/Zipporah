# Durable or ephemeral storage

**ZIP-MEMORY-STORE-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/store.rs`

## Required implementation behavior

Choose by policy, apply quota, compare generation and atomically write object/ref/index/outbox. Confirm durable receipt only through qualified backend.

## Decision contract

Implement `fn commit(&mut self, record: &Record, expected: u64, request: Key) -> Result<u64, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Reserve scope quota before staging. Verify object durability then compare generation under the writer fence and publish reference, index intent, outbox and receipt together. Release provisional debit on abort.

## Acceptance

**ZIP-MEMORY-STORE-T01.** Failed object staging cannot leave active metadata.

Inject object write failure at generation 3. Expect Unavailable with generation 3 and no index entry or quota loss.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_commit() {
    let generation = |staged: bool| if staged { 4 } else { 3 };
    assert_eq!(generation(false), 3);
}
```
