# Immutable entity identity

**ZIP-KNOWLEDGE-ENTITY-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/entity.rs`

## Required implementation behavior

Bind entity ID, workspace, domain kind, schema/version and pinned source evidence. Conflicting identity requires explicit new revision.

## Decision contract

Implement `fn identify(&mut self, domain: Domain, kind: Key, source: Key, local_id: Key) -> Result<Key, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Canonicalize the workspace, domain, type, source and stable local key with explicit framing. Compare complete tuples on key collision. Display names never define identity.

## Acceptance

**ZIP-KNOWLEDGE-ENTITY-T01.** Same display name across domains remains distinct.

Name a package and file both core in workspace W. Expect different identities. Replay the file tuple and expect its original key.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_identify() {
    let key = |domain| (domain, "core");
    assert_ne!(key("package"), key("file"));
}
```
