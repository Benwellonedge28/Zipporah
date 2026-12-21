# Versioned index ownership

**ZIP-SEARCH-INDEX-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/index.rs`

## Required implementation behavior

Bind source generation, index schema, lexical/semantic capabilities and access scope. Publish only after verified staging.

## Decision contract

Implement `fn promote(&mut self, expected: u64, staged: &Manifest, request: Key) -> Result<u64, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check schema, analyzer, scope and every artifact digest before comparing active generation. Switch root and receipt atomically only if the generation still matches.

## Acceptance

**ZIP-SEARCH-INDEX-T01.** Failed promotion keeps prior complete generation.

Stage generation 4 with a missing shard under active 3. Require Incomplete and readable generation 3.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_promote() {
    let root = |missing: bool| if missing { 3 } else { 4 };
    assert_eq!(root(true), 3);
}
```
