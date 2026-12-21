# Idempotent scoped staging

**ZIP-KNOWLEDGE-INGESTION-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/ingestion.rs`

## Required implementation behavior

Authorize source, normalize candidates, validate schema/provenance, dedupe by stable key and stage a bounded update.

## Decision contract

Implement `fn normalize(&mut self, source: Key, observations: &[Fact]) -> Result<Vec<Fact>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Authorize and validate all observations before staging. Sort by stable fact tuple and merge identical evidence references. Send incompatible observations to dispute handling.

## Acceptance

**ZIP-KNOWLEDGE-INGESTION-T01.** Repeated identical input cannot create duplicate edge.

Supply the same witnessed A to B twice. Require one staged edge and one evidence reference.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_normalize() {
    let mut facts = vec![("A", "B"), ("A", "B")];
    facts.dedup();
    assert_eq!(facts.len(), 1);
}
```
