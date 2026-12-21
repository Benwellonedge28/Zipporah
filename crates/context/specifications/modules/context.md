# Bound context bundle

**ZIP-CONTEXT-CONTEXT-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/context.rs`

## Required implementation behavior

Bind context to snapshot, assignment scope, selection policy, tokenizer and digest. Record required items, ranked optional items and omissions by reason.

## Decision contract

Implement `fn bind(&mut self, binding: &Binding, items: &[Item], omitted: &[Omission]) -> Result<Bundle, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Freeze canonical item order, omissions and provider binding. Check every source against the snapshot and recompute the bundle digest before release. On dispatch compare the fresh binding again.

## Acceptance

**ZIP-CONTEXT-CONTEXT-T01.** A bundle from another scope fails provider dispatch checks.

Build in workspace W then attempt release to V with identical content. Expect ScopeDenied and zero sends.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_bind() {
    let release = |bound, live| bound == live;
    assert!(!release("W", "V"));
}
```
