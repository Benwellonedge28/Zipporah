# Graph record validation

**ZIP-KNOWLEDGE-SCHEMA-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/schema.rs`

## Required implementation behavior

Validate schema version, kind, IDs, edge cardinality and required evidence before materializing graph. Reject unknown mandatory fields.

## Decision contract

Implement `fn decode(&mut self, version: u16, bytes: &[u8]) -> Result<Snapshot, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Parse a bounded versioned graph into private scratch. Reject duplicate keys, unknown mandatory fields, impossible cardinality and incomplete evidence before returning any node.

## Acceptance

**ZIP-KNOWLEDGE-SCHEMA-T01.** Malformed relationship cannot create a partial node.

Place an unknown mandatory field on the final edge. Require Invalid and zero visible nodes.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_decode() {
    let stage = |mandatory_unknown: bool| (!mandatory_unknown).then_some(1);
    assert_eq!(stage(true), None);
}
```
