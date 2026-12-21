# Immutable graph generations

**ZIP-KNOWLEDGE-VERSIONING-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/versioning.rs`

## Required implementation behavior

Bind generation identity to input revision and ontology; activate with compare-and-swap and retain prior verified generation within policy.

## Decision contract

Implement `fn advance(&mut self, active: u64, expected: u64, source: Key, ontology: Key) -> Result<u64, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Bind source and ontology to the new manifest. Compare expected generation under a writer fence and increment with checked arithmetic. Preserve the prior snapshot under retention.

## Acceptance

**ZIP-KNOWLEDGE-VERSIONING-T01.** Concurrent stale reindex cannot overwrite current graph.

Race two publishers expecting 6. First returns 7 and the other RevisionConflict. Neither may create generation 8 from stale input.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_advance() {
    let next = |active: u64| {
        if active == 6 {
            active.checked_add(1)
        } else {
            None
        }
    };
    assert_eq!(next(6), Some(7));
    assert_eq!(next(7), None);
}
```
