# Memory authority isolation

**ZIP-MEMORY-SCOPE-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/scope.rs`

## Required implementation behavior

Match actor, workspace, assignment/repository and approved operation before access and sharing. Scope narrowing never broadens audience.

## Decision contract

Implement `fn authorize(&mut self, requested: &Scope, granted: &Scope, operation: Key) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Match actor, tenant and workspace exactly. Verify approved owner and operation and reject audience expansion before any lookup. Require separate approval for sharing.

## Acceptance

**ZIP-MEMORY-SCOPE-T01.** Cross-tenant lookup denies before ranking.

Attempt tenant B search using A's grant. Expect ScopeDenied and zero scorer calls.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_authorize() {
    let authorized = |grant, tenant| grant == tenant;
    assert!(!authorized("A", "B"));
}
```
