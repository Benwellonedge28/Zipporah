# Pinned source-code query

**ZIP-SEARCH-CODE-SEARCH-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/code_search.rs`

## Required implementation behavior

Resolve symbols/text against qualified parser and immutable source, validate ranges and mark unresolved semantic matches.

## Decision contract

Implement `fn resolve(&mut self, document: &Document, span: Span, parser: Option<Key>) -> Result<Hit, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Verify source revision and byte bounds. Require qualified parser evidence at the same span before claiming a resolved symbol. Label literal matches as text.

## Acceptance

**ZIP-SEARCH-CODE-SEARCH-T01.** Text-only result never masquerades as resolved symbol.

Match a function name in a comment with no parser. Require text status and no symbol identity.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_resolve() {
    let resolved = |parser: Option<u64>| parser.is_some();
    assert!(!resolved(None));
}
```
