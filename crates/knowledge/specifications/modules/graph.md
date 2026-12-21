# Snapshot graph operations

**ZIP-KNOWLEDGE-GRAPH-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/graph.rs`

## Required implementation behavior

Stage revisioned node/edge mutations, check endpoints and provenance before activation, and expose immutable snapshot handles.

## Decision contract

Implement `fn stage(&mut self, base: &Snapshot, remove_sources: &[Key], additions: &[Edge]) -> Result<Snapshot, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Copy surviving contributions, remove unsupported derived edges transitively and validate replacements. Never expose staging until the complete immutable root is promoted.

## Acceptance

**ZIP-KNOWLEDGE-GRAPH-T01.** Crash before promotion leaves previous complete graph readable.

At generation 4 remove source X supporting A to B. Interrupt before switch and observe generation 4. Complete the switch and observe no A to B.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_stage() {
    let old = [("X", "A", "B")];
    let new: Vec<_> = old.iter().filter(|e| e.0 != "X").collect();
    assert!(new.is_empty());
    assert_eq!(old.len(), 1);
}
```
