# Qualified semantic store

**ZIP-MEMORY-LAYERS-SEMANTIC-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/semantic.rs`

## Required implementation behavior

Store concepts and content references by exact embedding version and scope, distinguishing inferred claims. Revalidate before retrieval.

## Decision contract

Implement `fn partition_vector(&mut self, scope: &Scope, model: Key, dimension: u32, concept: Key) -> Result<Key, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require a qualified nonzero dimension. Partition by exact scope, embedding digest including tokenizer and shape. Keep inferred associations labeled during retrieval.

## Acceptance

**ZIP-MEMORY-LAYERS-SEMANTIC-T01.** Incompatible embedding versions remain separate.

Embed X under versions 1 and 2 with equal dimensions. Require separate keys and no implicit cross-version match.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_partition_vector() {
    let schema = |version| (version, 2);
    assert_ne!(schema(1), schema(2));
}
```
