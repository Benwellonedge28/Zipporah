# Memory service composition

**ZIP-MEMORY-MEMORY-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/memory.rs`

## Required implementation behavior

Validate current scope, select eligible layer and finite retention, stage observed records through store. No implicit durable persistence.

## Decision contract

Implement `fn record(&mut self, scope: &Scope, source: &Observation, durable: bool) -> Result<Record, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate the live actor and exact layer. Default to volatile assignment storage. Require explicit persistence grant and approved expiry before reserving a durable write.

## Acceptance

**ZIP-MEMORY-MEMORY-T01.** Default assignment memory is lost on restart unless persistence was approved.

Record A without persistence then recreate the service. Expect no A and zero durable writes. Request persistence without permission and expect ScopeDenied.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_record() {
    let saved = |durable: bool, allowed: bool| durable && allowed;
    assert!(!saved(false, true) && !saved(true, false));
}
```
