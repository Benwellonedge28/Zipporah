# Knowledge failure classes

**ZIP-KNOWLEDGE-ERROR-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/error.rs`

## Required implementation behavior

Distinguish invalid entity, unsupported relation, denied scope, stale revision, budget, conflict and incomplete provenance.

## Decision contract

Implement `fn diagnostic(&mut self, failure: Fault) -> Result<Code, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Map missing scope to a single public denial before testing endpoint existence. Distinguish invalid relation, stale revision, query bound and incomplete source only for authorized requests.

## Acceptance

**ZIP-KNOWLEDGE-ERROR-T01.** Denied lookup leaks neither degree nor private endpoint identity.

Compare a hidden endpoint with degree 2 against an absent one under denied scope. Require identical Denied values and no counts.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_diagnostic() {
    let denied = |_: usize| "Denied";
    assert_eq!(denied(0), denied(2));
}
```
