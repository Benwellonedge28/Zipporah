# Immutable context source records

**ZIP-CONTEXT-PROVENANCE-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/provenance.rs`

## Required implementation behavior

Record source revision, bytes/span, digest, trust, classification and selection status for each item. Reject stale or invalid spans before use.

## Decision contract

Implement `fn verify_span(&mut self, item: &Item, source: &[u8], revision: Key) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Match pinned revision first. Check half-open offsets against original bytes with checked conversions and verify the subrange digest before decoding text. Reject broken UTF-8 boundaries.

## Acceptance

**ZIP-CONTEXT-PROVENANCE-T01.** Link to changed revision cannot pass exact-content verification.

For abc at revision R select [1,3). Accept bc at R and return Stale at S despite identical bytes.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_verify_span() {
    let span = |rev| if rev == "R" { "abc".get(1..3) } else { None };
    assert_eq!(span("R"), Some("bc"));
    assert_eq!(span("S"), None);
}
```
