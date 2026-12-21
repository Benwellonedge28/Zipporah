# Typed bounded query

**ZIP-SEARCH-QUERY-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/query.rs`

## Required implementation behavior

Parse normalized query and scope, identify allowed filters/ranking and enforce resolved result and input budgets.

## Decision contract

Implement `fn parse(&mut self, text: &[u8], limit: u64, cursor: Option<Key>) -> Result<Query, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check byte bound before decoding and reject unknown required syntax. Bind normalized query and filters to effective result bound and cursor. Reject a zero requested limit.

## Acceptance

**ZIP-SEARCH-QUERY-T01.** Oversized input is rejected before evaluation.

With 8 input bytes allowed accept an 8-byte term. Reject 9 as Capacity before scanning any index.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_parse() {
    let valid = |s: &str| s.len() <= 8;
    assert!(valid("12345678") && !valid("123456789"));
}
```
