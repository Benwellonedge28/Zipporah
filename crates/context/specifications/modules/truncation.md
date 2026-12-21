# Explicit optional omission

**ZIP-CONTEXT-TRUNCATION-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/truncation.rs`

## Required implementation behavior

Drop lowest-ranked optional items in stable order, record reason counts and preserve mandatory items. Reject any mandatory overflow.

## Decision contract

Implement `fn reduce(&mut self, ordered: &[Item], limit: Tokens) -> Result<Vec<Key>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Remove the lowest-ranked optional tail and remeasure the full window at each step. Count each removal. If required content alone exceeds capacity return MandatoryContextTooLarge without partial policy.

## Acceptance

**ZIP-CONTEXT-TRUNCATION-T01.** Overfull mandatory bundle yields typed failure rather than clipping.

With required 8 and optional 2 against 7 remove the optional then reject. Against 8 retain all required bytes.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_reduce() {
    let keep = |cap| if cap < 8 { None } else { Some(8) };
    assert_eq!(keep(7), None);
    assert_eq!(keep(8), Some(8));
}
```
