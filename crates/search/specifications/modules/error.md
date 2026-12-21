# Search failure taxonomy

**ZIP-SEARCH-ERROR-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/error.rs`

## Required implementation behavior

Classify invalid query, denied scope, stale cursor, unavailable index, incompatible embedding, quota and partial scan.

## Decision contract

Implement `fn diagnostic(&mut self, failure: Fault) -> Result<Code, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Mask hidden index identity and generation before classifying public errors. Distinguish expired cursor, incompatible embedding and partial scan for authorized callers.

## Acceptance

**ZIP-SEARCH-ERROR-T01.** Error conceals inaccessible index identities.

Probe two inaccessible indexes at different revisions. Expect identical Denied with no index key.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_diagnostic() {
    let mask = |_: u64| "Denied";
    assert_eq!(mask(1), mask(2));
}
```
