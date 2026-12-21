# Budget-aware context reduction

**ZIP-CONTEXT-COMPRESSION-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/compression.rs`

## Required implementation behavior

Compress only eligible optional material, preserving source IDs and trust. Measure transformed window and treat transformations as unverified summaries.

## Decision contract

Implement `fn compress(&mut self, item: &Item, replacement: &Item, limit: Tokens) -> Result<Item, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Reject a required source. Preserve source, span, scope and evidence chain while replacing text reference and digest. Require an unverified derived label and exact token measurement.

## Acceptance

**ZIP-CONTEXT-COMPRESSION-T01.** Required policy is never compressed, and oversize transform fails.

Submit mandatory P then optional A with replacement costing 9 against 8. Expect Invalid then Capacity with both originals intact.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_compress() {
    let can = |required: bool, size| !required && size <= 8;
    assert!(!can(true, 2) && !can(false, 9));
}
```
