# Resolved context envelope

**ZIP-CONTEXT-WINDOW-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/window.rs`

## Required implementation behavior

Intersect advertised model window, reserved output, backend capacity and policy. Reject arithmetic overflow or no positive input allowance where required.

## Decision contract

Implement `fn allowance(&mut self, model: Tokens, backend: Tokens, policy: Tokens, reserved: Tokens) -> Result<Tokens, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Take the smallest positive bound and subtract output reserve exactly once. Reject underflow or zero allowance before materializing input.

## Acceptance

**ZIP-CONTEXT-WINDOW-T01.** Input at exact accepted bound passes and one extra token fails.

For 12,10,11 with reserve 2 return 8. Admit 8 input, reject 9 and reject reserve 10.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_allowance() {
    let available = 12u64.min(10).min(11).checked_sub(2);
    assert_eq!(available, Some(8));
}
```
