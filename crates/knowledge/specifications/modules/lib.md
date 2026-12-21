# Knowledge graph boundary

**ZIP-KNOWLEDGE-LIB-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/lib.rs`

## Required implementation behavior

Expose scoped graph, ingestion and read ports; inject persistence and scope validation. Linking makes no store changes.

## Decision contract

Implement `fn validate_snapshot(&mut self, snapshot: &Snapshot) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check snapshot shape, generation and root references without activating any provider. Require explicit attachment of the scoped reader or writer before external use.

## Acceptance

**ZIP-KNOWLEDGE-LIB-T01.** Facade can resolve types without loading graph.

Construct a valid snapshot header against a fail-on-open store. Expect zero calls and a valid shape result.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_validate_snapshot() {
    let valid = |generation: u64| generation > 0;
    assert!(valid(1));
}
```
