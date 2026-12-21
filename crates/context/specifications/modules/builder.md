# Deterministic assembly pipeline

**ZIP-CONTEXT-BUILDER-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/builder.rs`

## Required implementation behavior

Reserve mandatory policy and instructions first, then evidence and ranked eligible snippets. Count tokens with exact tokenizer and reject oversized mandatory context.

## Decision contract

Implement `fn assemble(&mut self, items: &[Item], limit: Tokens) -> Result<Vec<Key>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate every required span before fetching optional data. Sort by class then descending relevance and ascending digest, source and byte range. Admit a candidate only if the fully rendered count still fits.

## Acceptance

**ZIP-CONTEXT-BUILDER-T01.** Equal tied inputs produce identical selection independent of retrieval order.

Feed required P costing 3 and tied optional B and A costing 2 each in both orders. With cap 5 and A's smaller digest return P,A both times.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_assemble() {
    let mut v = [(2, 2), (1, 2)];
    v.sort();
    assert_eq!(v[0].0, 1);
    assert_eq!(5 - 3, v[0].1);
}
```
