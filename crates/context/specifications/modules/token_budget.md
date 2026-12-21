# Token accounting

**ZIP-CONTEXT-TOKEN-BUDGET-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/token_budget.rs`

## Required implementation behavior

Track required, optional and output reservations using checked additions and scoped lease. Account for template overhead and cite final tokenizer identity.

## Decision contract

Implement `fn charge(&mut self, used: Tokens, delta: Tokens, reserve: Tokens, window: Tokens) -> Result<Tokens, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Use checked input addition followed by checked reservation addition. Include template and separators in the final tokenizer pass. Return new input usage only when total fits.

## Acceptance

**ZIP-CONTEXT-TOKEN-BUDGET-T01.** A template changing token count cannot exceed admitted budget.

Use 6 input, 2 overhead and 2 reserved against 10. Accept 8 input. Raise overhead to 3 and require Capacity.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_charge() {
    let fits = |n: u64| {
        6u64.checked_add(n)
            .and_then(|m| m.checked_add(2))
            .is_some_and(|v| v <= 10)
    };
    assert!(fits(2) && !fits(3));
}
```
