# Scoped organization graph

**ZIP-KNOWLEDGE-DOMAINS-ORGANIZATIONAL-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/domains/organizational.rs`

## Required implementation behavior

Represent organizations, workspaces and attributed roles from verified service data. Graph records do not grant authority.

## Decision contract

Implement `fn membership(&mut self, actor: Key, workspace: Key, observation: &Evidence) -> Result<Fact, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate origin and service epoch for the exact actor and workspace. Record an attributed observation only. Keep graph results out of the authorization decision.

## Acceptance

**ZIP-KNOWLEDGE-DOMAINS-ORGANIZATIONAL-T01.** Organization graph lookup cannot authorize workspace access.

Read a recorded owner role after live revocation. The role remains historical and the subsequent workspace read is denied.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_membership() {
    let allow = |_role: &str, live: bool| live;
    assert!(!allow("owner", false));
}
```
