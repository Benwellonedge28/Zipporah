# Context access and egress isolation

**ZIP-CONTEXT-ISOLATION-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/isolation.rs`

## Required implementation behavior

Keep project and assignment namespaces isolated. Apply secret filtering and separate remote disclosure permission at provider boundary.

## Decision contract

Implement `fn disclose(&mut self, item: &Item, remote: bool, grant: &Binding) -> Result<bool, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Match actor, workspace and assignment before inspecting bytes. Exclude secrets. For a remote target require a live grant for the exact destination and classification. Deny if any check is unavailable.

## Acceptance

**ZIP-CONTEXT-ISOLATION-T01.** Local context cannot be reused in an unapproved remote request.

Pass a locally authorized item to a remote target without egress approval. Expect ScopeDenied before rendering.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_disclose() {
    let allow = |remote: bool, grant: bool| !remote || grant;
    assert!(!allow(true, false));
}
```
