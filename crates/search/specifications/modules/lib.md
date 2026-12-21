# Search service boundary

**ZIP-SEARCH-LIB-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/lib.rs`

## Required implementation behavior

Expose query, index, authorization-aware results and cursors without reading content until requested.

## Decision contract

Implement `fn validate_query(&mut self, query: &Query) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate only local request shape and version. Keep cursor resolution and authorization behind explicit invocation. Linking the facade cannot open an index.

## Acceptance

**ZIP-SEARCH-LIB-T01.** Facade fixture performs no index acquisition outside explicit call.

Validate a supported request against a panic-on-open provider. Require success with zero opens.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_validate_query() {
    let valid = |version| version == 1;
    assert!(valid(1));
}
```
